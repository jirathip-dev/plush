import Foundation
import Metal
import simd

internal struct PlushFaceVertex {
  internal var pos: SIMD4<Float>
  internal var normal: SIMD4<Float>
  internal var uv: SIMD4<Float>
}

internal struct PlushFaceMesh {
  internal let vertexBuffer: MTLBuffer
  internal let indexBuffer: MTLBuffer
  internal let eyesAndBrowsIndexCount: Int
  internal let mouthIndexOffset: Int
  internal let mouthIndexCount: Int
}

internal enum PlushFaceGeometry {
  internal static func build(device: MTLDevice) throws -> PlushFaceMesh {
    var verts: [PlushFaceVertex] = []
    var indices: [UInt32] = []

    appendSphere(part: 0, side: -1, stacks: 18, slices: 22, into: &verts, indices: &indices)
    appendSphere(part: 1, side: 1, stacks: 18, slices: 22, into: &verts, indices: &indices)
    appendLidCap(part: 2, side: -1, upper: true, into: &verts, indices: &indices)
    appendLidCap(part: 3, side: 1, upper: true, into: &verts, indices: &indices)
    appendLidCap(part: 4, side: -1, upper: false, into: &verts, indices: &indices)
    appendLidCap(part: 5, side: 1, upper: false, into: &verts, indices: &indices)
    appendBrow(part: 6, side: -1, into: &verts, indices: &indices)
    appendBrow(part: 7, side: 1, into: &verts, indices: &indices)
    let eyesCount = indices.count
    appendMouthDome(part: 8, into: &verts, indices: &indices)
    appendTongue(part: 9, into: &verts, indices: &indices)
    let mouthCount = indices.count - eyesCount

    guard
      let vb = device.makeBuffer(
        bytes: verts, length: verts.count * MemoryLayout<PlushFaceVertex>.stride,
        options: .storageModeShared),
      let ib = device.makeBuffer(
        bytes: indices, length: indices.count * MemoryLayout<UInt32>.stride,
        options: .storageModeShared)
    else {
      throw NSError(domain: "PlushFaceGeometry", code: 1)
    }
    return PlushFaceMesh(
      vertexBuffer: vb, indexBuffer: ib, eyesAndBrowsIndexCount: eyesCount,
      mouthIndexOffset: eyesCount * MemoryLayout<UInt32>.stride, mouthIndexCount: mouthCount)
  }

  private static func appendSphere(
    part: Float, side: Float, stacks: Int, slices: Int,
    into verts: inout [PlushFaceVertex], indices: inout [UInt32]
  ) {
    let base = UInt32(verts.count)
    for i in 0...stacks {
      let v = Float(i) / Float(stacks)
      let phi = v * Float.pi
      for j in 0...slices {
        let u = Float(j) / Float(slices)
        let theta = u * Float.pi * 2
        let x = sin(phi) * sin(theta)
        let y = cos(phi)
        let z = sin(phi) * cos(theta)
        let n = SIMD3<Float>(x, y, z)
        verts.append(
          PlushFaceVertex(pos: SIMD4(n, part), normal: SIMD4(n, side), uv: SIMD4(u, v, 0, 0)))
      }
    }
    emitGridIndices(base: base, rows: stacks, cols: slices, flip: false, into: &indices)
  }

  private static func appendLidCap(
    part: Float, side: Float, upper: Bool,
    into verts: inout [PlushFaceVertex], indices: inout [UInt32]
  ) {
    let stacks = 10
    let slices = 20
    let base = UInt32(verts.count)
    for i in 0...stacks {
      let v = Float(i) / Float(stacks)
      let lat = upper ? (Float.pi * 0.5 * (1.0 - v)) : (-Float.pi * 0.5 * (1.0 - v))
      let cy = sin(lat)
      let r = cos(lat)
      for j in 0...slices {
        let u = Float(j) / Float(slices)
        let lon = (u - 0.5) * Float.pi * 1.35
        let n = SIMD3<Float>(r * sin(lon), cy, r * cos(lon))
        verts.append(
          PlushFaceVertex(pos: SIMD4(n, part), normal: SIMD4(n, side), uv: SIMD4(u, v, 0, 0)))
      }
    }
    emitGridIndices(base: base, rows: stacks, cols: slices, flip: !upper, into: &indices)
  }

  private static func appendBrow(
    part: Float, side: Float, into verts: inout [PlushFaceVertex], indices: inout [UInt32]
  ) {
    appendStretchedSphere(part: part, side: side, into: &verts, indices: &indices) { unit in
      let arch = -0.22 * unit.x * unit.x
      let p = SIMD3<Float>(unit.x * 0.088, unit.y * 0.024 + arch * 0.045, unit.z * 0.024)
      return (p, simd_normalize(unit / SIMD3<Float>(0.088, 0.024, 0.024)))
    }
  }

  private static func appendStretchedSphere(
    part: Float, side: Float, into verts: inout [PlushFaceVertex], indices: inout [UInt32],
    place: (SIMD3<Float>) -> (SIMD3<Float>, SIMD3<Float>)
  ) {
    let stacks = 10
    let slices = 16
    let base = UInt32(verts.count)
    for i in 0...stacks {
      let v = Float(i) / Float(stacks)
      let phi = v * Float.pi
      for j in 0...slices {
        let u = Float(j) / Float(slices)
        let theta = u * Float.pi * 2
        let unit = SIMD3<Float>(sin(phi) * cos(theta), cos(phi), sin(phi) * sin(theta))
        let (p, n) = place(unit)
        verts.append(
          PlushFaceVertex(pos: SIMD4(p, part), normal: SIMD4(n, side), uv: SIMD4(u, v, 0, 0)))
      }
    }
    emitGridIndices(base: base, rows: stacks, cols: slices, flip: false, into: &indices)
  }

  private static func appendMouthDome(
    part: Float, into verts: inout [PlushFaceVertex], indices: inout [UInt32]
  ) {
    let stacks = 12
    let slices = 18
    let base = UInt32(verts.count)
    for i in 0...stacks {
      let v = Float(i) / Float(stacks)
      let phi = v * Float.pi * 0.5
      let r = sin(phi)
      let z = -cos(phi)
      for j in 0...slices {
        let u = Float(j) / Float(slices)
        let theta = u * Float.pi * 2
        let p = SIMD3<Float>(r * cos(theta), r * sin(theta), z)
        let n = simd_normalize(-p)
        verts.append(
          PlushFaceVertex(pos: SIMD4(p, part), normal: SIMD4(n, 0), uv: SIMD4(u, v, 0, 0)))
      }
    }
    emitGridIndices(base: base, rows: stacks, cols: slices, flip: true, into: &indices)
  }

  private static func appendTongue(
    part: Float, into verts: inout [PlushFaceVertex], indices: inout [UInt32]
  ) {
    appendStretchedSphere(part: part, side: 0, into: &verts, indices: &indices) { unit in
      let p = SIMD3<Float>(unit.x * 0.68, unit.y * 0.28 - 0.52, unit.z * 0.58 - 0.36)
      return (p, simd_normalize(unit / SIMD3<Float>(0.68, 0.28, 0.58)))
    }
  }
  private static func emitGridIndices(
    base: UInt32, rows: Int, cols: Int, flip: Bool, into indices: inout [UInt32]
  ) {
    let stride = UInt32(cols + 1)
    for i in 0..<rows {
      for j in 0..<cols {
        let a = base + UInt32(i) * stride + UInt32(j)
        let b = a + 1
        let c = a + stride
        let d = c + 1
        if flip {
          indices.append(contentsOf: [a, b, c, b, d, c])
        } else {
          indices.append(contentsOf: [a, c, b, b, c, d])
        }
      }
    }
  }
}
