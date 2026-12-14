import Foundation
import PlushCore
import XCTest

internal struct BodyFixture: Decodable {
  let tolerance: Float
  let noiseTolerance: Float
  let cases: [Case]
  let props: [PropCase]

  enum CodingKeys: String, CodingKey {
    case tolerance, cases, props
    case noiseTolerance = "noise_tolerance"
  }

  struct Case: Decodable {
    let name: String
    let pose: String
    let yaw: Float
    let pitch: Float
    let outfit: Bool
    let channels: [String: Float]
    let pokeAt: [Float]
    let look: [Float]
    let point: [Float]
    let expected: Expected

    enum CodingKeys: String, CodingKey {
      case name, pose, yaw, pitch, outfit, channels, look, point, expected
      case pokeAt = "poke_at"
    }
  }

  struct PropCase: Decodable {
    let name: String
    let prop: String
    let point: [Float]
    let timeOfDay: Float
    let expected: Expected

    enum CodingKeys: String, CodingKey {
      case name, prop, point, expected
      case timeOfDay = "time_of_day"
    }
  }

  struct Expected: Decodable {
    let distance: Float
    let part: String?
    let surface: ExpectedSurface
  }

  struct ExpectedSurface: Decodable {
    let alb: [Float]
    let spec: Float
    let gloss: Float
    let wrap: Float
    let sheen: Float
    let emit: [Float]
  }
}

internal final class BindingsFixtureTests: XCTestCase {
  private func vec3(_ v: [Float]) -> Vec3 { Vec3(x: v[0], y: v[1], z: v[2]) }

  private func check(
    _ got: Sample, materials: [String], _ want: BodyFixture.Expected, _ tol: Float,
    _ name: String
  ) {
    XCTAssertEqual(got.distance, want.distance, accuracy: tol, "\(name): distance")
    XCTAssertEqual(got.part.map { materials[Int($0)] }, want.part, "\(name): part")
    let s = got.surface
    let pairs: [(Float, Float, String)] = [
      (s.alb.x, want.surface.alb[0], "alb.x"), (s.alb.y, want.surface.alb[1], "alb.y"),
      (s.alb.z, want.surface.alb[2], "alb.z"), (s.spec, want.surface.spec, "spec"),
      (s.gloss, want.surface.gloss, "gloss"), (s.wrap, want.surface.wrap, "wrap"),
      (s.sheen, want.surface.sheen, "sheen"), (s.emit.x, want.surface.emit[0], "emit.x"),
      (s.emit.y, want.surface.emit[1], "emit.y"), (s.emit.z, want.surface.emit[2], "emit.z"),
    ]
    for (a, b, field) in pairs {
      XCTAssertEqual(a, b, accuracy: tol, "\(name): \(field)")
    }
  }

  internal func testTheBodyFixtureReadsTheSameThroughTheBindings() throws {
    let fixture = try Fixtures.decode(BodyFixture.self, "body-conformance-v2.json")
    let bare = try Fixtures.plush()
    let dressed = try Fixtures.dressed()
    let poses = try Fixtures.poses()
    XCTAssertEqual(fixture.cases.count, 20)
    for c in fixture.cases {
      let plush = c.outfit ? dressed : bare
      var channels = defaultChannels()
      channels.floats.merge(c.channels) { $1 }
      channels.pokeAt = vec3(c.pokeAt)
      channels.look = Vec2(x: c.look[0], y: c.look[1])
      let pose = try XCTUnwrap(poses[c.pose], c.name)
      let got = try plush.sample(
        at: vec3(c.point), pose: pose, look: Vec2(x: c.yaw, y: c.pitch), channels: channels)
      check(got, materials: plush.info().materials, c.expected, fixture.tolerance, c.name)
    }
  }

  internal func testTheBlockFixtureReadsTheSameThroughTheBindings() throws {
    let fixture = try Fixtures.decode(BodyFixture.self, "body-conformance-v2.json")
    XCTAssertFalse(fixture.props.isEmpty)
    for c in fixture.props {
      let prop = try Prop(json: Fixtures.text(c.prop))
      let got = try prop.sample(at: vec3(c.point), timeOfDay: c.timeOfDay)
      check(got, materials: prop.materials(), c.expected, fixture.tolerance, c.name)
    }
  }

  internal func testANewerFileIsRefusedByItsVersion() throws {
    let newer = try Fixtures.text("neutral-plush.plush.json")
      .replacingOccurrences(of: "\"schema_version\": 3", with: "\"schema_version\": 4")
    XCTAssertThrowsError(try Plush(json: newer)) { error in
      XCTAssertEqual(error as? PlushError, .UnsupportedSchemaVersion(found: 4))
    }
  }

  internal func testTheShaderComesOutAsWgslAndMetal() throws {
    let shader = try Fixtures.dressed().shader()
    XCTAssertTrue(shader.wgsl.contains("fn plush_distance("))
    XCTAssertTrue(shader.msl.contains("PlushHit plush_distance("))
    XCTAssertEqual(shader.materials, try Fixtures.dressed().info().materials)
  }
}
