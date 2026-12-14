import Foundation
import Metal
import PlushCore
import PlushRig
import simd

internal struct PlushFurVertex {
  internal var restPos: SIMD4<Float>
  internal var restNormal: SIMD4<Float>
  internal var restTangent: SIMD4<Float>
  internal var albedo: SIMD4<Float>
  internal var headPos: SIMD4<Float>
  internal var boneIndices: SIMD4<UInt32>
  internal var boneWeights: SIMD4<Float>
}

internal struct PlushBakedMesh {
  internal let vertexBuffer: MTLBuffer
  internal let indexBuffer: MTLBuffer
  internal let indexCount: Int
  internal let vertexCount: Int
  internal let skinPalette: PlushSkinPalette
  internal let restRig: MTLBuffer
  internal let faceAnchors: PlushFaceAnchors
}

private struct BakerGridUniforms {
  internal var origin: SIMD4<Float>
  internal var step: SIMD4<Float>
  internal var dims: SIMD4<UInt32>
  internal var restHeadInv: simd_float4x4
  internal var boneCapsStart:
    (
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>
    )
  internal var boneCapsEnd:
    (
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>, SIMD4<Float>, SIMD4<Float>, SIMD4<Float>,
      SIMD4<Float>
    )
}

internal enum PlushMeshBaker {
  internal static func bake(
    plush: Plush,
    device: MTLDevice,
    queue: MTLCommandQueue,
    library: MTLLibrary
  ) throws -> PlushBakedMesh {
    let (samplePipe, bakePipe) = try kernels(library: library, device: device)

    var restPose = standPose()
    restPose.view = 0
    let still = Vec2(x: 0, y: 0)
    let restSk = plush.skeleton(pose: restPose, look: still)
    var channels = defaultChannels()
    channels.floats["blush_amount"] = 0
    let rigBytes = [UInt8](
      plush.rig(pose: restPose, look: still, channels: channels, place: .still))
    guard let restRig = device.makeBuffer(bytes: rigBytes, length: rigBytes.count) else {
      throw NSError(domain: "PlushMeshBaker", code: 7)
    }
    let skinPalette = PlushSkinPalette(plush: plush)

    let (origin, step, dims) = computeGrid(skeleton: restSk)
    let totalSamples = dims.x * dims.y * dims.z
    guard
      let fieldBuf = device.makeBuffer(
        length: totalSamples * MemoryLayout<Float>.stride, options: .storageModeShared)
    else {
      throw NSError(domain: "PlushMeshBaker", code: 2)
    }

    var gridU = makeGridUniforms(origin: origin, step: step, dims: dims, palette: skinPalette)
    try dispatchSample(
      queue: queue, pipe: samplePipe, fieldBuf: fieldBuf, gridU: &gridU, restRig: restRig,
      dims: dims)

    let ptr = fieldBuf.contents().bindMemory(to: Float.self, capacity: totalSamples)
    let grid = PlushSDFGrid(
      field: Array(UnsafeBufferPointer(start: ptr, count: totalSamples)), dims: dims,
      origin: origin, step: step)
    let faceAnchors = PlushFaceSolver.solve(
      grid: grid, head: restSk.head, marks: plush.info().rig.marks)
    let sn = SurfaceNets.extract(field: ptr, dims: dims, origin: origin, step: step)
    guard !sn.positions.isEmpty, !sn.indices.isEmpty else {
      throw NSError(
        domain: "PlushMeshBaker", code: 3,
        userInfo: [NSLocalizedDescriptionKey: "Empty surface net for \(plush.info().id)"])
    }

    let (rawPosBuf, vertBuf, idxBuf) = try meshBuffers(sn, device: device)

    try dispatchBake(
      queue: queue, pipe: bakePipe, rawPosBuf: rawPosBuf, vertBuf: vertBuf,
      gridU: &gridU, restRig: restRig, count: sn.positions.count)

    return PlushBakedMesh(
      vertexBuffer: vertBuf, indexBuffer: idxBuf, indexCount: sn.indices.count,
      vertexCount: sn.positions.count, skinPalette: skinPalette, restRig: restRig,
      faceAnchors: faceAnchors)
  }

  private static func kernels(library: MTLLibrary, device: MTLDevice) throws -> (
    MTLComputePipelineState, MTLComputePipelineState
  ) {
    guard let sampleFn = library.makeFunction(name: "sampleRestBodySDF"),
      let bakeFn = library.makeFunction(name: "bakePlushVertices")
    else {
      throw NSError(
        domain: "PlushMeshBaker", code: 1,
        userInfo: [NSLocalizedDescriptionKey: "Missing baker compute kernels"])
    }
    return (
      try device.makeComputePipelineState(function: sampleFn),
      try device.makeComputePipelineState(function: bakeFn)
    )
  }

  private static func meshBuffers(_ sn: SurfaceNetMesh, device: MTLDevice) throws -> (
    MTLBuffer, MTLBuffer, MTLBuffer
  ) {
    guard
      let rawPosBuf = device.makeBuffer(
        bytes: sn.positions,
        length: sn.positions.count * MemoryLayout<SIMD4<Float>>.stride,
        options: .storageModeShared),
      let vertBuf = device.makeBuffer(
        length: sn.positions.count * MemoryLayout<PlushFurVertex>.stride,
        options: .storageModeShared),
      let idxBuf = device.makeBuffer(
        bytes: sn.indices,
        length: sn.indices.count * MemoryLayout<UInt32>.stride,
        options: .storageModeShared)
    else {
      throw NSError(domain: "PlushMeshBaker", code: 4)
    }
    return (rawPosBuf, vertBuf, idxBuf)
  }

  private static func computeGrid(skeleton sk: Skeleton)
    -> (SIMD3<Float>, SIMD3<Float>, SIMD3<Int>)
  {
    let pts = sk.points.isEmpty ? [SIMD3<Float>(0, 0.8, 0)] : sk.points.map(\.simd)
    var mn = pts[0]
    var mx = pts[0]
    for p in pts {
      mn = simd_min(mn, p)
      mx = simd_max(mx, p)
    }
    let pad = SIMD3<Float>(0.56, 0.62, 0.56)
    let origin = mn - pad
    let span = (mx + pad) - origin
    let dims = SIMD3<Int>(64, 80, 64)
    let step = SIMD3<Float>(
      span.x / Float(dims.x - 1), span.y / Float(dims.y - 1), span.z / Float(dims.z - 1))
    return (origin, step, dims)
  }

  private static func makeGridUniforms(
    origin: SIMD3<Float>, step: SIMD3<Float>, dims: SIMD3<Int>, palette: PlushSkinPalette
  ) -> BakerGridUniforms {
    let cs = palette.capsuleStart
    let ce = palette.capsuleEnd
    return BakerGridUniforms(
      origin: SIMD4(origin, 0),
      step: SIMD4(step, 0),
      dims: SIMD4(UInt32(dims.x), UInt32(dims.y), UInt32(dims.z), 0),
      restHeadInv: palette.restHeadInv,
      boneCapsStart: (
        cs[0], cs[1], cs[2], cs[3], cs[4], cs[5], cs[6], cs[7], cs[8], cs[9], cs[10], cs[11], cs[12]
      ),
      boneCapsEnd: (
        ce[0], ce[1], ce[2], ce[3], ce[4], ce[5], ce[6], ce[7], ce[8], ce[9], ce[10], ce[11], ce[12]
      )
    )
  }

  private static func dispatchSample(
    queue: MTLCommandQueue,
    pipe: MTLComputePipelineState,
    fieldBuf: MTLBuffer,
    gridU: inout BakerGridUniforms,
    restRig: MTLBuffer,
    dims: SIMD3<Int>
  ) throws {
    guard let cb = queue.makeCommandBuffer(), let enc = cb.makeComputeCommandEncoder() else {
      throw NSError(domain: "PlushMeshBaker", code: 5)
    }
    enc.setComputePipelineState(pipe)
    enc.setBuffer(fieldBuf, offset: 0, index: 0)
    enc.setBytes(&gridU, length: MemoryLayout<BakerGridUniforms>.stride, index: 1)
    enc.setBuffer(restRig, offset: 0, index: 2)
    let tg = MTLSize(width: 4, height: 4, depth: 4)
    let grid = MTLSize(width: dims.x, height: dims.y, depth: dims.z)
    enc.dispatchThreads(grid, threadsPerThreadgroup: tg)
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
  }

  private static func dispatchBake(
    queue: MTLCommandQueue,
    pipe: MTLComputePipelineState,
    rawPosBuf: MTLBuffer,
    vertBuf: MTLBuffer,
    gridU: inout BakerGridUniforms,
    restRig: MTLBuffer,
    count: Int
  ) throws {
    guard let cb = queue.makeCommandBuffer(), let enc = cb.makeComputeCommandEncoder() else {
      throw NSError(domain: "PlushMeshBaker", code: 6)
    }
    enc.setComputePipelineState(pipe)
    enc.setBuffer(rawPosBuf, offset: 0, index: 0)
    enc.setBuffer(vertBuf, offset: 0, index: 1)
    enc.setBytes(&gridU, length: MemoryLayout<BakerGridUniforms>.stride, index: 2)
    enc.setBuffer(restRig, offset: 0, index: 3)
    var total = UInt32(count)
    enc.setBytes(&total, length: MemoryLayout<UInt32>.stride, index: 4)
    let tg = MTLSize(width: min(64, pipe.maxTotalThreadsPerThreadgroup), height: 1, depth: 1)
    enc.dispatchThreads(MTLSize(width: count, height: 1, depth: 1), threadsPerThreadgroup: tg)
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
  }
}

extension Placement {
  /// Standing at the origin, unturned, unscaled and unsquashed: the figure's own space.
  internal static let still = Placement(
    world: Frame(
      rotation: Rotation(
        row0: Vec3(x: 1, y: 0, z: 0), row1: Vec3(x: 0, y: 1, z: 0), row2: Vec3(x: 0, y: 0, z: 1)),
      origin: Vec3(x: 0, y: 0, z: 0), s: 1),
    squash: 0)
}
