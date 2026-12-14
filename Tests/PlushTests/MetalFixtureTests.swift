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
  """

internal final class MetalFixtureTests: XCTestCase {
  private func kernel(_ plush: Plush, _ device: MTLDevice) throws -> MTLComputePipelineState {
    let source = try PlushShaderLibrary.metalSource(for: plush) + probe
    let library = try device.makeLibrary(source: source, options: nil)
    let function = try XCTUnwrap(library.makeFunction(name: "plush_fixture_probe"))
    return try device.makeComputePipelineState(function: function)
  }

  private func run(
    _ pipe: MTLComputePipelineState, _ queue: MTLCommandQueue, rig: Data, at: SIMD4<Float>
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
    let kernels = [false: try kernel(bare, device), true: try kernel(dressed, device)]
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
      let got = try run(pipe, queue, rig: rig, at: SIMD4(c.point[0], c.point[1], c.point[2], 1))
      let materials = plush.info().materials
      let part = Int(got.y)
      XCTAssertEqual(part >= 0 ? materials[part] : nil, c.expected.part, "\(c.name): part")
      XCTAssertEqual(got.x, c.expected.distance, accuracy: fixture.noiseTolerance, c.name)
    }
  }
}
