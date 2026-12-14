import Foundation
import ImageIO
import PlushCore
import PlushMetal
import XCTest

internal final class StageSnapshotTests: XCTestCase {
  private func pixels(_ url: URL) throws -> (width: Int, height: Int, rgba: [UInt8]) {
    let source = try XCTUnwrap(CGImageSourceCreateWithURL(url as CFURL, nil))
    let image = try XCTUnwrap(CGImageSourceCreateImageAtIndex(source, 0, nil))
    let (w, h) = (image.width, image.height)
    var rgba = [UInt8](repeating: 0, count: w * h * 4)
    let info = CGImageAlphaInfo.premultipliedLast.rawValue
    let drawn = rgba.withUnsafeMutableBytes { raw -> Bool in
      guard
        let ctx = CGContext(
          data: raw.baseAddress, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
          space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: info)
      else { return false }
      ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
      return true
    }
    XCTAssertTrue(drawn)
    return (w, h, rgba)
  }

  internal func testTheStageDrawsTheFigureStandingOnTheSky() throws {
    let scene = try scene(json: Fixtures.text("neutral-scene.scene.json"))
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("plush-stage-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let request = PlushSnapshotRequest(
      filename: "stand.png", plush: try Fixtures.plush(), scene: scene, width: 120, height: 150,
      timeOfDay: 0)
    let urls = try PlushSnapshotter.render([request], to: folder)
    let (w, h, rgba) = try pixels(try XCTUnwrap(urls.first))
    XCTAssertEqual([w, h], [120, 150])

    let at = { (x: Int, y: Int) -> SIMD3<Int> in
      let i = (y * w + x) * 4
      return SIMD3(Int(rgba[i]), Int(rgba[i + 1]), Int(rgba[i + 2]))
    }
    let sky = at(2, 2)
    XCTAssertGreaterThan(sky.z, sky.x, "the day sky is blue")
    var figure = 0
    for y in 0..<h {
      for x in 0..<w {
        let d = at(x, y) &- at(2, y)
        if abs(d.x) + abs(d.y) + abs(d.z) > 60 { figure += 1 }
      }
    }
    XCTAssertGreaterThan(figure, w * h / 20, "the figure covers part of the frame")
    XCTAssertLessThan(figure, w * h / 2, "the sky shows round it")
  }
}
