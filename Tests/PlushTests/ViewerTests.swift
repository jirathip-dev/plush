import Foundation
import PlushCore
import PlushViewer
import XCTest

@testable import PlushMetal

internal final class ViewerTests: XCTestCase {
  private var cast: URL!
  private let recipe = "figures/ball.plush.json"

  override internal func setUpWithError() throws {
    cast = FileManager.default.temporaryDirectory
      .appendingPathComponent("plush-viewer-\(UUID().uuidString)")
    try FileManager.default.createDirectory(
      at: cast.appendingPathComponent("figures"), withIntermediateDirectories: true)
    try git("init", "-q")
    let neutral = try Fixtures.text("neutral-plush.plush.json")
    try commit(neutral, "first")
    try git("tag", "v1")
    try commit(neutral.replacingOccurrences(of: "\"neutral-plush\"", with: "\"ball\""), "renamed")
    try commit(
      neutral.replacingOccurrences(of: "\"schema_version\": 3", with: "\"schema_version\": 99"),
      "too new")
    try FileManager.default.copyItem(
      at: Fixtures.folder.appendingPathComponent("neutral-poses.poses.json"),
      to: cast.appendingPathComponent("figures/ball.poses.json"))
    try git("add", ".")
    try git("commit", "-q", "-m", "poses")
  }

  override internal func tearDownWithError() throws {
    try FileManager.default.removeItem(at: cast)
  }

  private func commit(_ text: String, _ subject: String) throws {
    try text.write(to: cast.appendingPathComponent(recipe), atomically: true, encoding: .utf8)
    try git("add", recipe)
    try git("commit", "-q", "-m", subject)
  }

  private func git(_ args: String...) throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/git")
    process.arguments =
      ["-C", cast.path, "-c", "user.name=test", "-c", "user.email=test@example.invalid"] + args
    try process.run()
    process.waitUntilExit()
    XCTAssertEqual(process.terminationStatus, 0, args.joined(separator: " "))
  }

  @MainActor
  internal func testListsTheCharactersAndTheirVersionsNewestFirst() throws {
    let model = ViewerModel()
    model.open(cast)
    XCTAssertEqual(model.characters, [recipe])
    XCTAssertEqual(model.poseNames, try Fixtures.poses().keys.sorted())
    model.pick(character: recipe)
    XCTAssertEqual(model.versions.map(\.subject), ["too new", "renamed", "first"])
    XCTAssertEqual(model.versions.map(\.tags), [[], [], ["v1"]])
  }

  @MainActor
  internal func testSwitchingVersionsRedrawsTheSameStage() throws {
    let model = ViewerModel()
    model.open(cast)
    model.pick(character: recipe)
    model.pick(version: model.versions[2])
    XCTAssertNil(model.problem)
    let stage = try XCTUnwrap(model.stage)
    XCTAssertEqual(stage.plush.info().id, "neutral-plush")
    let renderer = PlushMetalRenderer(state: stage)
    renderer.stepRig(dt: 1.0 / 60.0, elapsed: 0)
    XCTAssertTrue(renderer.walker?.plush === stage.plush)

    model.pick(version: model.versions[1])
    XCTAssertNil(model.problem)
    XCTAssertTrue(model.stage === stage, "the same stage, not a new one")
    XCTAssertEqual(stage.plush.info().id, "ball")
    renderer.stepRig(dt: 1.0 / 60.0, elapsed: 1.0 / 60.0)
    XCTAssertTrue(renderer.walker?.plush === stage.plush, "the live renderer took the new version")
  }

  @MainActor
  internal func testAVersionThatDoesNotLoadShowsItsErrorAndTheNextOneDrawsAgain() throws {
    let model = ViewerModel()
    model.open(cast)
    model.pick(character: recipe)
    XCTAssertEqual(model.version, model.versions[0])
    let problem = try XCTUnwrap(model.problem)
    XCTAssertTrue(problem.contains("99"), problem)

    model.pick(version: model.versions[2])
    XCTAssertNil(model.problem)
    XCTAssertEqual(model.stage?.plush.info().id, "neutral-plush")
  }

  @MainActor
  internal func testPickingAPoseHoldsItInEveryMood() throws {
    let model = ViewerModel()
    model.open(cast)
    model.pick(character: recipe)
    model.pick(version: model.versions[1])
    let stage = try XCTUnwrap(model.stage)
    XCTAssertTrue(stage.isWandering)
    model.pose = "sit"
    XCTAssertFalse(stage.isWandering)
    XCTAssertEqual(stage.moodPoses[.sleepy], "sit")
    XCTAssertNotNil(stage.poses["sit"])
  }
}
