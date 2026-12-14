import Foundation
import PlushCore
import simd

/// Where a recipe's face sits on its own head: surface points and normals in head space, right side.
/// `eye.w` is the bead radius; `brow.w` is 1 only when the recipe marks brows.
/// The mouth's normal leans toward the head's forward axis so it opens toward the viewer.
public struct PlushFaceAnchors: Equatable, Sendable {
  public var eye = SIMD4<Float>(0.21, 0.04, 0.40, 0.056)
  public var eyeNormal = SIMD4<Float>(0.46, 0.07, 0.88, 0)
  public var brow = SIMD4<Float>(0.19, 0.19, 0.39, 0)
  public var browNormal = SIMD4<Float>(0.42, 0.38, 0.82, 0)
  public var mouth = SIMD4<Float>(0, -0.35, 0.44, 0)
  public var mouthNormal = SIMD4<Float>(0, -0.62, 0.79, 0)

  /// The generic face a solver keeps when a cast misses the body.
  public init() {}

  public static let eyeRadius: Float = 0.056
  public static let defaultEyeDir = SIMD3<Float>(0.44, 0.07, 0.84)
  public static let defaultMouthDir = SIMD3<Float>(0, -0.62, 0.79)
  public static let browLift = SIMD3<Float>(-0.05, 0.30, 0)
  public static let mouthFacing: Float = 0.75
}

/// A baked signed-distance grid, x fastest then y then z, sampled trilinearly; outside reads as empty.
public struct PlushSDFGrid: Sendable {
  public let field: [Float]
  public let dims: SIMD3<Int>
  public let origin: SIMD3<Float>
  public let step: SIMD3<Float>

  /// A grid of `dims` samples starting at `origin`, `step` apart on each axis.
  public init(field: [Float], dims: SIMD3<Int>, origin: SIMD3<Float>, step: SIMD3<Float>) {
    self.field = field
    self.dims = dims
    self.origin = origin
    self.step = step
  }

  /// The trilinear distance at `p`; 1 outside the grid.
  public func value(at p: SIMD3<Float>) -> Float {
    let g = (p - origin) / step
    let hi = SIMD3<Float>(Float(dims.x - 1), Float(dims.y - 1), Float(dims.z - 1))
    if any(g .< SIMD3<Float>.zero) || any(g .> hi) { return 1 }
    let c = simd_min(g.rounded(.down), hi - 1)
    let f = g - c
    let i = SIMD3<Int>(Int(c.x), Int(c.y), Int(c.z))
    let x00 = mix(at(i, 0, 0, 0), at(i, 1, 0, 0), f.x)
    let x10 = mix(at(i, 0, 1, 0), at(i, 1, 1, 0), f.x)
    let x01 = mix(at(i, 0, 0, 1), at(i, 1, 0, 1), f.x)
    let x11 = mix(at(i, 0, 1, 1), at(i, 1, 1, 1), f.x)
    return mix(mix(x00, x10, f.y), mix(x01, x11, f.y), f.z)
  }

  /// The normalised gradient at `p`.
  public func normal(at p: SIMD3<Float>) -> SIMD3<Float> {
    let e = simd_reduce_min(step) * 0.75
    let g = SIMD3<Float>(
      value(at: p + SIMD3(e, 0, 0)) - value(at: p - SIMD3(e, 0, 0)),
      value(at: p + SIMD3(0, e, 0)) - value(at: p - SIMD3(0, e, 0)),
      value(at: p + SIMD3(0, 0, e)) - value(at: p - SIMD3(0, 0, e)))
    let len = simd_length(g)
    return len > 1e-6 ? g / len : SIMD3(0, 0, 1)
  }

  private func at(_ i: SIMD3<Int>, _ x: Int, _ y: Int, _ z: Int) -> Float {
    field[((i.z + z) * dims.y + i.y + y) * dims.x + i.x + x]
  }

  private func mix(_ a: Float, _ b: Float, _ t: Float) -> Float { a + (b - a) * t }
}

/// Finds a recipe's face anchors on its baked body.
public enum PlushFaceSolver {
  /// Casts each face direction from the head's centre to the baked surface (rest pose, head space).
  public static func solve(
    grid: PlushSDFGrid, head: Frame, marks: [String: Mark]
  ) -> PlushFaceAnchors {
    var out = PlushFaceAnchors()
    let eyeDir = direction(marks["eye"], fallback: PlushFaceAnchors.defaultEyeDir)
    let browDir = direction(
      marks["brow"], fallback: simd_normalize(eyeDir + PlushFaceAnchors.browLift))
    let mouthDir = direction(marks["mouth"], fallback: PlushFaceAnchors.defaultMouthDir)
    if let hit = cast(eyeDir, grid: grid, head: head) {
      out.eye = SIMD4(hit.point, PlushFaceAnchors.eyeRadius * (marks["eye"]?.scale ?? 1))
      out.eyeNormal = SIMD4(hit.normal, 0)
    }
    if let hit = cast(browDir, grid: grid, head: head) {
      out.brow = SIMD4(hit.point, marks["brow"] == nil ? 0 : 1)
      out.browNormal = SIMD4(hit.normal, 0)
    }
    if let hit = cast(SIMD3(0, mouthDir.y, mouthDir.z), grid: grid, head: head) {
      out.mouth = SIMD4(0, hit.point.y, hit.point.z, 0)
      let surface = SIMD3<Float>(0, hit.normal.y, hit.normal.z)
      let facing = surface + (SIMD3<Float>(0, 0, 1) - surface) * PlushFaceAnchors.mouthFacing
      out.mouthNormal = SIMD4(simd_normalize(facing), 0)
    }
    return out
  }

  private static func direction(_ mark: Mark?, fallback: SIMD3<Float>) -> SIMD3<Float> {
    guard let d = mark?.directions?.first else { return fallback }
    let v = SIMD3<Float>(abs(d.x), d.y, d.z)
    return simd_length(v) > 1e-6 ? simd_normalize(v) : fallback
  }

  private static func cast(
    _ dirLocal: SIMD3<Float>, grid: PlushSDFGrid, head: Frame
  ) -> (point: SIMD3<Float>, normal: SIMD3<Float>)? {
    let fwd = head.matrix
    let inv = head.inverse
    let o4 = fwd * SIMD4<Float>(0, 0, 0, 1)
    let o = SIMD3(o4.x, o4.y, o4.z)
    let d4 = fwd * SIMD4<Float>(dirLocal.x, dirLocal.y, dirLocal.z, 0)
    let d = simd_normalize(SIMD3(d4.x, d4.y, d4.z))
    guard grid.value(at: o) < 0 else { return nil }
    let stride: Float = 0.006
    var t: Float = stride
    while t < 1.2, grid.value(at: o + d * t) < 0 { t += stride }
    guard t < 1.2 else { return nil }
    var lo = t - stride
    var hi = t
    for _ in 0..<24 {
      let mid = (lo + hi) * 0.5
      if grid.value(at: o + d * mid) < 0 { lo = mid } else { hi = mid }
    }
    let pW = o + d * hi
    let nW = grid.normal(at: pW)
    let p4 = inv * SIMD4(pW, 1)
    let n4 = inv * SIMD4(nW, 0)
    return (SIMD3(p4.x, p4.y, p4.z), simd_normalize(SIMD3(n4.x, n4.y, n4.z)))
  }
}
