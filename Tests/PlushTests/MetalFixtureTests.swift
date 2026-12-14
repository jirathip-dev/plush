import Foundation
import Metal
import PlushCore
import XCTest

@testable import PlushMetal

private let probe = """

  kernel void plush_fixture_probe(
      constant PlushRig &rig [[buffer(0)]],
      constant float4 &at [[buffer(1)]],
      device float4 *out [[buffer(2)]],
      uint i [[thread_position_in_grid]]
  ) {
      PlushHit hit = plush_distance(at.xyz, rig);
      out[i] = float4(hit.distance, float(hit.part), hit.fur, 0.0);
  }

  kernel void plush_props_probe(
      constant PlushProps &props [[buffer(0)]],
      constant float4 &at [[buffer(1)]],
      device float4 *out [[buffer(2)]],
      uint i [[thread_position_in_grid]]
  ) {
      PlushHit hit = plush_props_distance(at.xyz, props);
      out[i] = float4(hit.distance, float(hit.part), 0.0, 0.0);
  }
  """

internal final class MetalFixtureTests: XCTestCase {
  private func kernel(
    _ name: String, _ plush: Plush, _ scene: Scene, _ props: [Prop], _ device: MTLDevice
  ) throws -> MTLComputePipelineState {
    let source =
      try PlushShaderLibrary.metalSource(for: plush, scene: scene, props: props) + probe
    let library = try device.makeLibrary(source: source, options: nil)
    let function = try XCTUnwrap(library.makeFunction(name: name))
    return try device.makeComputePipelineState(function: function)
  }

  private func run(
    _ pipe: MTLComputePipelineState, _ queue: MTLCommandQueue, _ rig: Data, at: SIMD4<Float>
  ) throws -> SIMD4<Float> {
    let device = queue.device
    let rigBuf = try XCTUnwrap(device.makeBuffer(bytes: [UInt8](rig), length: rig.count))
    let outBuf = try XCTUnwrap(device.makeBuffer(length: MemoryLayout<SIMD4<Float>>.stride))
    var point = at
    let cb = try XCTUnwrap(queue.makeCommandBuffer())
    let enc = try XCTUnwrap(cb.makeComputeCommandEncoder())
    enc.setComputePipelineState(pipe)
    enc.setBuffer(rigBuf, offset: 0, index: 0)
    enc.setBytes(&point, length: MemoryLayout<SIMD4<Float>>.stride, index: 1)
    enc.setBuffer(outBuf, offset: 0, index: 2)
    enc.dispatchThreads(
      MTLSize(width: 1, height: 1, depth: 1),
      threadsPerThreadgroup: MTLSize(width: 1, height: 1, depth: 1))
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    XCTAssertEqual(cb.status, .completed)
    return outBuf.contents().load(as: SIMD4<Float>.self)
  }

  internal func testTheCompiledBodyGivesTheFixtureOnMetal() throws {
    let device = try XCTUnwrap(MTLCreateSystemDefaultDevice())
    let queue = try XCTUnwrap(device.makeCommandQueue())
    let fixture = try Fixtures.decode(BodyFixture.self, "body-conformance-v2.json")
    let bare = try Fixtures.plush()
    let dressed = try Fixtures.dressed()
    let poses = try Fixtures.poses()
    let scene = try scene(json: Fixtures.text("neutral-scene.scene.json"))
    let studio = [try Fixtures.prop("studio.prop.json")]
    let kernels = [
      false: try kernel("plush_fixture_probe", bare, scene, studio, device),
      true: try kernel("plush_fixture_probe", dressed, scene, studio, device),
    ]
    XCTAssertEqual(fixture.cases.count, 20)
    for c in fixture.cases {
      let plush = c.outfit ? dressed : bare
      var channels = defaultChannels()
      channels.floats.merge(c.channels) { $1 }
      channels.pokeAt = Vec3(x: c.pokeAt[0], y: c.pokeAt[1], z: c.pokeAt[2])
      channels.look = Vec2(x: c.look[0], y: c.look[1])
      let pose = try XCTUnwrap(poses[c.pose], c.name)
      let rig = plush.rig(
        pose: pose, look: Vec2(x: c.yaw, y: c.pitch), channels: channels, place: .still)
      let pipe = try XCTUnwrap(kernels[c.outfit])
      let got = try run(pipe, queue, rig, at: SIMD4(c.point[0], c.point[1], c.point[2], 1))
      let materials = plush.info().materials
      let part = Int(got.y)
      XCTAssertEqual(part >= 0 ? materials[part] : nil, c.expected.part, "\(c.name): part")
      XCTAssertEqual(got.x, c.expected.distance, accuracy: fixture.noiseTolerance, c.name)
    }
  }

  internal func testTheJoinedPropsGiveTheBlocksFixtureAtBothPlacements() throws {
    let device = try XCTUnwrap(MTLCreateSystemDefaultDevice())
    let queue = try XCTUnwrap(device.makeCommandQueue())
    let fixture = try Fixtures.decode(BodyFixture.self, "body-conformance-v2.json")
    let props = [
      try Fixtures.prop("studio.prop.json"), try Fixtures.prop("neutral-block.prop.json"),
    ]
    var yard = try scene(json: Fixtures.text("neutral-yard.scene.json"))
    yard.props.removeAll { $0.prop != "neutral-block" }
    XCTAssertEqual(yard.props.count, 2)
    let pipe = try kernel("plush_props_probe", try Fixtures.plush(), yard, props, device)
    let bytes = try placed(scene: yard, props: props, timeOfDay: 0)
    let materials = try propsShader(plush: try Fixtures.plush(), scene: yard, props: props)
      .materials
    let cases = fixture.props.filter { $0.prop == "neutral-block.prop.json" }
    XCTAssertEqual(cases.count, 4)
    for at in yard.props {
      let c = cos(at.yaw)
      let s = sin(at.yaw)
      var matched = 0
      for k in cases {
        let p = SIMD3<Float>(k.point[0], k.point[1], k.point[2])
        let turned = SIMD3<Float>(c * p.x + s * p.z, p.y, -s * p.x + c * p.z)
        let world = at.at.simd + turned * at.scale
        let got = try run(pipe, queue, bytes, at: SIMD4(world, 1))
        let want = k.expected.distance * at.scale
        guard Int(got.y) >= 0 else {
          XCTAssertEqual(Int(got.y), -1, "\(k.name): outside the bound, no part")
          XCTAssertLessThan(got.x, want, "\(k.name): the bound is nearer than the block")
          continue
        }
        XCTAssertEqual(materials[Int(got.y)], k.expected.part, "\(k.name): part")
        XCTAssertEqual(got.x, want, accuracy: 1e-4, "\(k.name) at \(at.at)")
        matched += 1
      }
      XCTAssertGreaterThanOrEqual(matched, 3, "the block's points inside its bound")
    }
  }
}
