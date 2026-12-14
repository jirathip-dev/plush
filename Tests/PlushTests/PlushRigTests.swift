import PlushCore
import PlushRig
import XCTest
import simd

internal final class PlushRigTests: XCTestCase {
  private func restPose() -> Pose {
    var pose = standPose()
    pose.view = 0
    return pose
  }

  private func assertIdentity(_ m: simd_float4x4, _ what: String) {
    let d = m - matrix_identity_float4x4
    let worst =
      [d.columns.0, d.columns.1, d.columns.2, d.columns.3]
      .map { simd_reduce_max(simd_abs($0)) }.max() ?? 0
    XCTAssertLessThan(worst, 1e-5, what)
  }

  internal func testAtRestEveryBoneStaysWhereItWasBaked() throws {
    let plush = try Fixtures.plush()
    let palette = PlushSkinPalette(plush: plush)
    let rest = restPose()
    let deltas = palette.deltaMatrices(
      pose: rest, skeleton: plush.skeleton(pose: rest, look: Vec2(x: 0, y: 0)))
    XCTAssertEqual(deltas.count, PlushSkinPalette.boneCount)
    for (i, d) in deltas.enumerated() { assertIdentity(d, "bone \(i)") }
  }

  internal func testAWaveMovesTheArmAndLeavesTheHips() throws {
    let plush = try Fixtures.plush()
    let palette = PlushSkinPalette(plush: plush)
    var wave = try XCTUnwrap(Fixtures.poses()["wave"])
    wave.view = 0
    let deltas = palette.deltaMatrices(
      pose: wave, skeleton: plush.skeleton(pose: wave, look: Vec2(x: 0, y: 0)))
    assertIdentity(deltas[0], "hips")
    let arm = deltas[4] - matrix_identity_float4x4
    XCTAssertGreaterThan(simd_reduce_max(simd_abs(arm.columns.3)), 0.01, "the right arm moved")
  }

  internal func testPettingBlendsTowardThePetPose() throws {
    let plush = try Fixtures.plush()
    let poses = try Fixtures.poses()
    let pet = try XCTUnwrap(poses["wave"])
    var state = PlushRigState(pose: standPose())
    state.petPose = pet
    state.pet = 0.5
    let evaluation = PlushRigEvaluation(plush: plush, state: state, chalk: 0)
    XCTAssertEqual(evaluation.pose, blend(a: standPose(), b: pet, t: 0.5))
    XCTAssertEqual(evaluation.rig.count, 1024)
  }

  internal func testThePoseAndTheStateFillTheChannels() {
    var pose = standPose()
    pose.eyes = "happy"
    pose.tongue = true
    pose.chalky = true
    var state = PlushRigState(pose: pose)
    state.blink = 0.7
    state.gaze = SIMD2(0.2, -0.1)
    let c = state.channels(chalk: 0, pokeAt: SIMD3(0, 0.6, 0.4))
    XCTAssertEqual(c.floats["eye_kind"], 4)
    XCTAssertEqual(c.floats["mouth"], 1)
    XCTAssertEqual(c.floats["chalk_L"], 1)
    XCTAssertEqual(c.floats["blink"], 0.7)
    XCTAssertEqual(c.floats["head_scale"], 1)
    XCTAssertEqual(c.look, Vec2(x: 0.2, y: -0.1))
    XCTAssertEqual(c.pokeAt, Vec3(x: 0, y: 0.6, z: 0.4))
  }

  internal func testTheStatePlacesTheFigureTurnedAndSized() {
    var state = PlushRigState(pose: standPose())
    state.position = SIMD3(1, 0, 2)
    state.yaw = .pi / 2
    state.scale = 2
    let m = state.placement().world.matrix
    let p = m * SIMD4<Float>(0, 0, 1, 1)
    XCTAssertEqual(p.x, 3, accuracy: 1e-5)
    XCTAssertEqual(p.z, 2, accuracy: 1e-5)
  }

  internal func testASpokenVowelOpensTheMouth() {
    let face = PlushFaceState.forMood(.happy, pet: 0, poke: 0)
      .applyingViseme(Viseme(open: 0.6, round: 0.9, smile: 0))
    XCTAssertEqual(face.mouthOpen, 0.6, accuracy: 1e-6)
    XCTAssertGreaterThan(face.mouthRound, 0.8)
  }
}
