import Foundation
import PlushCore
import XCTest
import simd

@testable import PlushMetal

private final class Raised: Ground, @unchecked Sendable {
  var asked = 0

  func at(x: Float, z: Float) -> GroundPoint {
    asked += 1
    return GroundPoint(height: 0.3, slope: Vec2(x: 0, y: 0))
  }
}

@MainActor
internal final class StageWalkTests: XCTestCase {
  private func stage(wandering: Bool) throws -> PlushStageState {
    let props = try ["studio", "neutral-block"].map { try Fixtures.prop("\($0).prop.json") }
    let yard = try scene(json: Fixtures.text("neutral-yard.scene.json"))
    let state = try PlushStageState(
      plush: try Fixtures.plush(), scene: yard, props: props, isWandering: wandering)
    state.poses = try Fixtures.poses()
    return state
  }

  private func run(_ renderer: PlushMetalRenderer, seconds: Float) {
    let dt: Float = 1.0 / 60.0
    for i in 0..<Int(seconds / dt) { renderer.stepRig(dt: dt, elapsed: Float(i) * dt) }
  }

  internal func testAnIdleStageWalksToTheScenesOtherWalkSpot() throws {
    let state = try stage(wandering: true)
    let renderer = PlushMetalRenderer(state: state)
    run(renderer, seconds: 5)
    let spot = state.scene.waypoints[1].posXz.simd
    XCTAssertEqual(
      state.walkTargetXZ, spot, "the second walk spot is picked once the first wait ends")
    run(renderer, seconds: 6)
    XCTAssertNil(state.walkTargetXZ, "the walker arrived")
    XCTAssertLessThan(simd_distance(state.plushPosXZ, spot), 0.03)
  }

  internal func testATapOnTheFloorWalksTheFigureOnTheStagesGround() throws {
    let state = try stage(wandering: false)
    let ground = Raised()
    state.ground = ground
    let renderer = PlushMetalRenderer(state: state)
    state.walkToFloor(normalizedX: 0.4, normalizedY: -0.4)
    let spot = try XCTUnwrap(state.walkTargetXZ)
    run(renderer, seconds: 0.5)
    let walking = renderer.makeRigState(elapsed: 0.5, squash: 0)
    XCTAssertGreaterThan(simd_length(state.plushPosXZ), 0.01, "the figure set off")
    XCTAssertNotEqual(walking.pose.legL, walking.pose.legR, "the walker swings the legs")
    var steps = 0
    while state.walkTargetXZ != nil && steps < 600 {
      run(renderer, seconds: 1.0 / 60.0)
      steps += 1
    }
    XCTAssertNil(state.walkTargetXZ, "the walker arrived")
    XCTAssertLessThan(simd_distance(state.plushPosXZ, spot), 0.03)
    let rig = renderer.makeRigState(elapsed: 9, squash: 0)
    XCTAssertEqual(rig.position.y, 0.3, accuracy: 0.05, "the figure stands on the stage's ground")
    XCTAssertGreaterThan(ground.asked, 0)
  }
}
