import Foundation
import ImageIO
import PlushCore
import PlushMetal
import XCTest

private struct Picture {
  let width: Int
  let height: Int
  let rgba: [UInt8]

  func at(_ x: Int, _ y: Int) -> SIMD3<Int> {
    let i = (y * width + x) * 4
    return SIMD3(Int(rgba[i]), Int(rgba[i + 1]), Int(rgba[i + 2]))
  }

  func count(where differs: (SIMD3<Int>, Int, Int) -> Bool) -> Int {
    var n = 0
    for y in 0..<height {
      for x in 0..<width where differs(at(x, y), x, y) { n += 1 }
    }
    return n
  }

  func changed(from other: Picture, by least: Int = 24) -> Int {
    count { c, x, y in
      let d = c &- other.at(x, y)
      return abs(d.x) + abs(d.y) + abs(d.z) > least
    }
  }
}

internal final class StageSnapshotTests: XCTestCase {
  private let props = Result {
    try ["studio", "neutral-block"].map { try Fixtures.prop("\($0).prop.json") }
  }

  private func yard() throws -> Scene {
    try scene(json: Fixtures.text("neutral-yard.scene.json"))
  }

  private func draw(_ scene: Scene) throws -> Picture {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("plush-stage-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let request = PlushSnapshotRequest(
      filename: "shot.png", plush: try Fixtures.plush(), scene: scene, props: try props.get(),
      width: 80, height: 100, timeOfDay: 0)
    let url = try XCTUnwrap(try PlushSnapshotter.render([request], to: folder).first)
    let source = try XCTUnwrap(CGImageSourceCreateWithURL(url as CFURL, nil))
    let image = try XCTUnwrap(CGImageSourceCreateImageAtIndex(source, 0, nil))
    let (w, h) = (image.width, image.height)
    var rgba = [UInt8](repeating: 0, count: w * h * 4)
    let drawn = rgba.withUnsafeMutableBytes { raw -> Bool in
      guard
        let ctx = CGContext(
          data: raw.baseAddress, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
          space: CGColorSpaceCreateDeviceRGB(),
          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
      else { return false }
      ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
      return true
    }
    XCTAssertTrue(drawn)
    XCTAssertEqual([w, h], [80, 100])
    return Picture(width: w, height: h, rgba: rgba)
  }

  private func figure(_ p: Picture) -> Int {
    p.count { c, _, y in
      let d = c &- p.at(2, y)
      return abs(d.x) + abs(d.y) + abs(d.z) > 60
    }
  }

  internal func testTheSkyAndTheLensAreTheScenesOwn() throws {
    var bare = try yard()
    bare.props = []
    let blue = try draw(bare)
    XCTAssertGreaterThan(blue.at(2, 2).z, blue.at(2, 2).x, "the file's day sky is blue")
    let area = figure(blue)
    XCTAssertGreaterThan(area, 80 * 100 / 30, "the figure covers part of the frame")
    XCTAssertLessThan(area, 80 * 100 / 2, "the sky shows round it")

    var red = bare
    let warm = SkyColours(
      horizon: Vec3(x: 0.9, y: 0.1, z: 0.05), zenith: Vec3(x: 0.8, y: 0.1, z: 0.05))
    red.sky.day = warm
    let reddened = try draw(red)
    XCTAssertGreaterThan(
      reddened.at(2, 2).x, reddened.at(2, 2).z, "a red sky in the file is drawn red")

    var long = bare
    long.camera.focalLength *= 1.6
    XCTAssertGreaterThan(figure(try draw(long)), area * 2, "a longer lens draws the figure larger")
  }

  internal func testThePropsAndTheLightsAreDrawnFromTheScene() throws {
    let scene = try yard()
    let full = try draw(scene)
    var bare = scene
    bare.props = []
    XCTAssertGreaterThan(full.changed(from: try draw(bare)), 80 * 100 / 4, "the studio is drawn")

    var studio = scene
    studio.props.removeAll { $0.prop == "neutral-block" }
    XCTAssertGreaterThan(full.changed(from: try draw(studio)), 30, "the two blocks are drawn")

    var dark = scene
    dark.lighting.dayKey = Vec3(x: 0, y: 0, z: 0)
    let unlit = try draw(dark)
    let darker = unlit.count { c, x, y in
      let o = full.at(x, y)
      return c.x + c.y + c.z + 30 < o.x + o.y + o.z
    }
    XCTAssertGreaterThan(darker, 80 * 100 / 4, "the file's key light lights the props")
  }

  internal func testTheFigureShadowsOnlyAShadowedPlacement() throws {
    let scene = try yard()
    var open = scene
    open.props[0].shadowed = false
    let shaded = try draw(scene)
    let unshaded = try draw(open)
    let luminance = { (c: SIMD3<Int>) in c.x + c.y + c.z }
    let darker = shaded.count { c, x, y in luminance(c) + 12 < luminance(unshaded.at(x, y)) }
    let lighter = shaded.count { c, x, y in luminance(c) > luminance(unshaded.at(x, y)) + 12 }
    XCTAssertGreaterThan(darker, 20, "the figure's shadow falls on the shadowed studio")
    XCTAssertEqual(lighter, 0, "a shadow only darkens")
  }
}
