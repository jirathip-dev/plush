import Foundation
import ImageIO
import PlushCore
import XCTest

internal final class CLITests: XCTestCase {
  private var folder: URL!

  override internal func setUpWithError() throws {
    folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("plush-cli-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  }

  override internal func tearDownWithError() throws {
    try FileManager.default.removeItem(at: folder)
  }

  private func run(_ tool: String, _ args: [String]) throws -> (status: Int32, said: String) {
    let process = Process()
    process.executableURL = Bundle(for: Self.self).bundleURL.deletingLastPathComponent()
      .appendingPathComponent(tool)
    process.arguments = args
    let pipe = Pipe()
    process.standardOutput = pipe
    process.standardError = pipe
    try process.run()
    let said = String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
    process.waitUntilExit()
    return (process.terminationStatus, said)
  }

  private func fixture(_ name: String) -> String {
    Fixtures.folder.appendingPathComponent(name).path
  }

  internal func testPlushCompileWritesTheDressedBodyAsWgslOrMetal() throws {
    let want = try Fixtures.dressed().shader()
    for (target, text) in [("wgsl", want.wgsl), ("metal", want.msl)] {
      let out = folder.appendingPathComponent("body.\(target)").path
      let (status, said) = try run(
        "plush-compile",
        [
          "--plush", fixture("neutral-plush.plush.json"), "--outfit",
          fixture("neutral-outfit.outfit.json"), "--target", target, "--out", out,
        ])
      XCTAssertEqual(status, 0, said)
      XCTAssertEqual(try String(contentsOfFile: out, encoding: .utf8), text, target)
    }
  }

  internal func testPlushCompileRefusesAnUnknownTarget() throws {
    let out = folder.appendingPathComponent("body.glsl").path
    let (status, said) = try run(
      "plush-compile",
      ["--plush", fixture("neutral-plush.plush.json"), "--target", "glsl", "--out", out])
    XCTAssertNotEqual(status, 0)
    XCTAssertTrue(said.contains("--target wgsl|metal"), said)
    XCTAssertFalse(FileManager.default.fileExists(atPath: out))
  }

  internal func testPlushSnapshotDrawsAPlushInAScene() throws {
    let (status, said) = try run(
      "plush-snapshot",
      [
        folder.path, "--plush", fixture("neutral-plush.plush.json"), "--scene",
        fixture("neutral-yard.scene.json"), "--props",
        fixture("studio.prop.json") + "," + fixture("neutral-block.prop.json"), "--size", "90x110",
        "--poses", fixture("neutral-poses.poses.json"), "--pose", "sit", "--mood", "sleepy",
      ])
    XCTAssertEqual(status, 0, said)
    let png = folder.appendingPathComponent("neutral-plush-neutral-yard.png")
    let source = try XCTUnwrap(CGImageSourceCreateWithURL(png as CFURL, nil), said)
    let image = try XCTUnwrap(CGImageSourceCreateImageAtIndex(source, 0, nil))
    XCTAssertEqual([image.width, image.height], [90, 110])
  }

  internal func testPlushSnapshotRefusesASceneWhosePropIsNotGiven() throws {
    let (status, said) = try run(
      "plush-snapshot",
      [
        folder.path, "--plush", fixture("neutral-plush.plush.json"), "--scene",
        fixture("neutral-yard.scene.json"), "--props", fixture("studio.prop.json"),
      ])
    XCTAssertNotEqual(status, 0)
    XCTAssertTrue(said.contains("neutral-block"), said)
    let drawn = try FileManager.default.contentsOfDirectory(atPath: folder.path)
    XCTAssertEqual(drawn, [])
  }
}
