import Foundation
import PlushCore
import PlushRig
import XCTest
import simd

internal final class PlushFaceAnchorTests: XCTestCase {
  private let radius: Float = 0.46
  private let dims = SIMD3<Int>(48, 48, 48)
  private let origin = SIMD3<Float>(repeating: -0.8)
  private var step: SIMD3<Float> { SIMD3(repeating: 1.6 / Float(dims.x - 1)) }

  private func sphereField() -> [Float] {
    var field = [Float](repeating: 0, count: dims.x * dims.y * dims.z)
    for z in 0..<dims.z {
      for y in 0..<dims.y {
        for x in 0..<dims.x {
          let p = origin + SIMD3(Float(x), Float(y), Float(z)) * step
          field[(z * dims.y + y) * dims.x + x] = simd_length(p) - radius
        }
      }
    }
    return field
  }

  private let identity = Frame(
    rotation: Rotation(
      row0: Vec3(x: 1, y: 0, z: 0), row1: Vec3(x: 0, y: 1, z: 0), row2: Vec3(x: 0, y: 0, z: 1)),
    origin: Vec3(x: 0, y: 0, z: 0), s: 1)

  private func mark(_ d: SIMD3<Float>, scale: Float = 1) -> Mark {
    Mark(bone: "head", points: [], scale: scale, directions: [Vec3(d)], radii: nil)
  }

  private func solve(_ marks: [String: Mark]) -> PlushFaceAnchors {
    solve(field: sphereField(), marks: marks)
  }

  private func solve(field: [Float], marks: [String: Mark]) -> PlushFaceAnchors {
    let grid = PlushSDFGrid(field: field, dims: dims, origin: origin, step: step)
    return PlushFaceSolver.solve(grid: grid, head: identity, marks: marks)
  }

  internal func testEyeSitsOnTheSurfaceAlongTheRecipesEyeMark() {
    let a = solve(["eye": mark(SIMD3(-0.6, 0.1, 0.64))])
    let eye = SIMD3(a.eye.x, a.eye.y, a.eye.z)
    let want = simd_normalize(SIMD3<Float>(0.6, 0.1, 0.64))
    XCTAssertEqual(simd_length(eye), radius, accuracy: 0.004)
    XCTAssertGreaterThan(simd_dot(simd_normalize(eye), want), 0.9999)
    XCTAssertGreaterThan(simd_dot(SIMD3(a.eyeNormal.x, a.eyeNormal.y, a.eyeNormal.z), want), 0.995)
  }

  internal func testBrowSitsAboveTheEyeAndMouthOpensForward() {
    let a = solve(["eye": mark(SIMD3(0.6, 0.1, 0.64))])
    XCTAssertGreaterThan(a.brow.y, a.eye.y + 0.05)
    XCTAssertEqual(simd_length(SIMD3(a.brow.x, a.brow.y, a.brow.z)), radius, accuracy: 0.004)
    XCTAssertEqual(a.mouth.x, 0)
    XCTAssertLessThan(a.mouth.y, 0)
    XCTAssertEqual(simd_length(SIMD3(a.mouth.x, a.mouth.y, a.mouth.z)), radius, accuracy: 0.004)
    XCTAssertGreaterThan(a.mouthNormal.z, abs(a.mouthNormal.y))
  }

  internal func testExplicitMouthMarkWinsOverTheDefault() {
    let a = solve(["mouth": mark(SIMD3(0, -0.2, 0.98))])
    let want = simd_normalize(SIMD3<Float>(0, -0.2, 0.98)) * radius
    XCTAssertEqual(a.mouth.y, want.y, accuracy: 0.004)
    XCTAssertEqual(a.mouth.z, want.z, accuracy: 0.004)
  }

  internal func testEyeMarkScaleSizesTheBead() {
    let plain = solve(["eye": mark(SIMD3(0.6, 0.1, 0.64))])
    let small = solve(["eye": mark(SIMD3(0.6, 0.1, 0.64), scale: 0.8)])
    XCTAssertEqual(plain.eye.w, PlushFaceAnchors.eyeRadius)
    XCTAssertEqual(small.eye.w, PlushFaceAnchors.eyeRadius * 0.8, accuracy: 1e-6)
  }

  internal func testBrowsShowOnlyWhenTheRecipeMarksThem() {
    let bare = solve(["eye": mark(SIMD3(0.6, 0.1, 0.64))])
    let browed = solve(["brow": mark(SIMD3(0.5, 0.5, 0.7))])
    XCTAssertEqual(bare.brow.w, 0)
    XCTAssertEqual(browed.brow.w, 1)
  }

  internal func testHeadCentreOutsideTheBodyKeepsTheDefaults() {
    let field = [Float](repeating: 1, count: dims.x * dims.y * dims.z)
    XCTAssertEqual(solve(field: field, marks: [:]), PlushFaceAnchors())
  }
}
