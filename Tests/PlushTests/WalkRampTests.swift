import Foundation
import PlushCore
import XCTest

private final class Ramp: Ground {
  func at(x: Float, z: Float) -> GroundPoint {
    GroundPoint(height: 0.05 * x + 0.12 * z, slope: Vec2(x: 0.05, y: 0.12))
  }
}

private struct WalkFixture: Decodable {
  let tolerance: Float
  let dt: Float
  let towards: [Float]
  let steps: Int
  let every: Int
  let walks: [String: [Recorded]]

  struct Recorded: Decodable {
    let step: Int
    let origin: [Float]
    let rotation: [[Float]]
    let ears: Float
    let speed: Float
    let arrived: Bool
  }
}

internal final class WalkRampTests: XCTestCase {
  private func floats(_ p: Pose) -> [Float] {
    [
      p.view, p.y, p.lean, p.roll, p.splay, p.head.x, p.head.y, p.head.z,
      p.armL.x, p.armL.y, p.armR.x, p.armR.y, p.legL.x, p.legL.y, p.legR.x, p.legR.y,
      p.ankleL, p.ankleR, p.tail, p.elbowL, p.elbowR, p.kneeL, p.kneeR, p.squash,
    ]
  }

  private func recordedPoses() throws -> [Pose] {
    let file = Fixtures.folder.appendingPathComponent("walk-conformance-v1.json")
    let raw = try Data(contentsOf: file)
    let tree = try XCTUnwrap(JSONSerialization.jsonObject(with: raw) as? [String: Any])
    let walks = try XCTUnwrap(tree["walks"] as? [String: Any])
    let ramp = try XCTUnwrap(walks["ramp"] as? [[String: Any]])
    var library: [String: Any] = [:]
    for (i, entry) in ramp.enumerated() { library[String(i)] = entry["pose"] }
    let json = try String(
      decoding: JSONSerialization.data(withJSONObject: library), as: UTF8.self)
    let poses = try poseLibrary(json: json)
    return try (0..<ramp.count).map { try XCTUnwrap(poses[String($0)]) }
  }

  internal func testASwiftRampGivesTheStancesTheRustRampGives() throws {
    let fixture = try Fixtures.decode(WalkFixture.self, "walk-conformance-v1.json")
    let want = try XCTUnwrap(fixture.walks["ramp"])
    let poses = try recordedPoses()
    let walker = Walker(plush: try Fixtures.plush(), at: Vec2(x: 0, y: 0), heading: 0)
    let spot = Vec2(x: fixture.towards[0], y: fixture.towards[1])
    let ramp = Ramp()
    let tol = fixture.tolerance
    var checked = 0
    for step in 1...fixture.steps {
      let stance = walker.step(
        dt: fixture.dt, towards: spot, pose: standPose(), feet: .placed, ground: ramp)
      guard step % fixture.every == 0 else { continue }
      let w = want[checked]
      XCTAssertEqual(w.step, step)
      let world = stance.place.world
      let origin = [world.origin.x, world.origin.y, world.origin.z]
      let r = world.rotation
      let rows = [r.row0, r.row1, r.row2].map { [$0.x, $0.y, $0.z] }
      for (g, e) in zip(origin + rows.flatMap { $0 }, w.origin + w.rotation.flatMap { $0 }) {
        XCTAssertEqual(g, e, accuracy: tol, "step \(step): place")
      }
      for (g, e) in zip(floats(stance.pose), floats(poses[checked])) {
        XCTAssertEqual(g, e, accuracy: tol, "step \(step): pose")
      }
      XCTAssertEqual(stance.ears, w.ears, accuracy: tol, "step \(step): ears")
      XCTAssertEqual(stance.speed, w.speed, accuracy: tol, "step \(step): speed")
      XCTAssertEqual(stance.arrived, w.arrived, "step \(step): arrived")
      checked += 1
    }
    XCTAssertEqual(checked, want.count)
  }
}
