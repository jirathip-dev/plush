import Foundation
import Metal
import PlushCore
import PlushRig
import simd

internal struct PlushStageFurUniforms {
  internal var worldMatrix: simd_float4x4
  internal var headWorldMatrix: simd_float4x4
  internal var face0: SIMD4<Float>
  internal var face1: SIMD4<Float>
  internal var motion: SIMD4<Float>
  internal var headParams: SIMD4<Float>
  internal var earParams: SIMD4<Float>
  internal var pokeLocal: SIMD4<Float>
  internal var eyeAnchor = PlushFaceAnchors().eye
  internal var eyeNormal = PlushFaceAnchors().eyeNormal
  internal var browAnchor = PlushFaceAnchors().brow
  internal var browNormal = PlushFaceAnchors().browNormal
  internal var mouthAnchor = PlushFaceAnchors().mouth
  internal var mouthNormal = PlushFaceAnchors().mouthNormal

  internal mutating func place(_ a: PlushFaceAnchors) {
    eyeAnchor = a.eye
    eyeNormal = a.eyeNormal
    browAnchor = a.brow
    browNormal = a.browNormal
    mouthAnchor = a.mouth
    mouthNormal = a.mouthNormal
  }
}

/// The stage's Metal source for a plush in a scene: its generated body and props, then the stage's own shaders.
public enum PlushShaderLibrary {
  /// The joined text the stage compiles: the generated body and props, the backdrop, the baker, fur and face.
  public static func metalSource(for plush: Plush, scene: Scene, props: [Prop]) throws -> String {
    [
      try propsShader(plush: plush, scene: scene, props: props).msl,
      PlushShaderCore.source,
      PlushFurShaders.backdrop,
      PlushFurShaders.baker,
      PlushFurShaders.shells,
      PlushFurShaders.faceParts,
    ].joined(separator: "\n")
  }

  internal static func shadowedParts(scene: Scene, props: [Prop]) -> [Float] {
    let parts = scene.props.flatMap { at -> [Float] in
      let painted = props.first { $0.id() == at.prop }?.materials().filter { $0 != "sky" }
      return Array(repeating: at.shadowed ? 1 : 0, count: painted?.count ?? 0)
    }
    return parts.isEmpty ? [0] : parts
  }
}

internal final class PlushHybridPipeline {
  internal let plush: Plush
  internal let scene: Scene
  internal let props: [Prop]
  internal let info: PlushInfo
  internal let backdropPipe: MTLRenderPipelineState
  internal let furBasePipe: MTLRenderPipelineState
  internal let furShellPipe: MTLRenderPipelineState
  internal let facePipe: MTLRenderPipelineState
  internal let depthWriteState: MTLDepthStencilState
  internal let depthReadOnlyState: MTLDepthStencilState
  internal let bakedMesh: PlushBakedMesh
  internal let faceMesh: PlushFaceMesh
  internal let shadowed: [Float]
  private let restPlaced: [UInt8]
  internal let shellCount: Int = PlushHybridPipeline.platformShells

  #if os(iOS)
    internal static let platformShells = 10
  #else
    internal static let platformShells = 14
  #endif

  internal init(
    plush: Plush,
    scene: Scene,
    props: [Prop],
    device: MTLDevice,
    queue: MTLCommandQueue,
    colorFormat: MTLPixelFormat,
    depthFormat: MTLPixelFormat
  ) throws {
    self.plush = plush
    self.scene = scene
    self.props = props
    self.info = plush.info()
    self.shadowed = PlushShaderLibrary.shadowedParts(scene: scene, props: props)
    self.restPlaced = [UInt8](try placed(scene: scene, props: props, timeOfDay: 0))
    let src = try PlushShaderLibrary.metalSource(for: plush, scene: scene, props: props)
    let lib = try device.makeLibrary(source: src, options: nil)

    self.backdropPipe = try Self.makePipeline(
      device: device, lib: lib, vert: "plushVertex", frag: "plushBackdropFragment",
      colorFormat: colorFormat, depthFormat: depthFormat, blend: false)
    self.furBasePipe = try Self.makePipeline(
      device: device, lib: lib, vert: "plushFurVertex", frag: "plushFurBaseFragment",
      colorFormat: colorFormat, depthFormat: depthFormat, blend: false)
    self.furShellPipe = try Self.makePipeline(
      device: device, lib: lib, vert: "plushFurVertex", frag: "plushFurShellFragment",
      colorFormat: colorFormat, depthFormat: depthFormat, blend: true)
    self.facePipe = try Self.makePipeline(
      device: device, lib: lib, vert: "plushFaceVertex", frag: "plushFaceFragment",
      colorFormat: colorFormat, depthFormat: depthFormat, blend: false)

    let dw = MTLDepthStencilDescriptor()
    dw.depthCompareFunction = .lessEqual
    dw.isDepthWriteEnabled = true
    let dr = MTLDepthStencilDescriptor()
    dr.depthCompareFunction = .lessEqual
    dr.isDepthWriteEnabled = false
    guard let dwState = device.makeDepthStencilState(descriptor: dw),
      let drState = device.makeDepthStencilState(descriptor: dr)
    else {
      throw NSError(domain: "PlushHybridPipeline", code: 1)
    }
    self.depthWriteState = dwState
    self.depthReadOnlyState = drState
    self.bakedMesh = try PlushMeshBaker.bake(
      plush: plush, device: device, queue: queue, library: lib)
    self.faceMesh = try PlushFaceGeometry.build(device: device)
  }

  internal func draws(_ plush: Plush, in scene: Scene, with props: [Prop]) -> Bool {
    self.plush === plush && self.scene == scene && self.props.elementsEqual(props, by: ===)
  }

  internal func placedBytes(timeOfDay: Float) -> [UInt8] {
    (try? placed(scene: scene, props: props, timeOfDay: timeOfDay)).map { [UInt8]($0) }
      ?? restPlaced
  }

  internal func encode(
    into enc: MTLRenderCommandEncoder,
    uniforms u: inout PlushUniforms,
    fur: inout PlushStageFurUniforms,
    bones: [simd_float4x4]
  ) {
    fur.place(bakedMesh.faceAnchors)
    let placed = placedBytes(timeOfDay: u.timeOfDay)
    enc.setCullMode(.none)
    enc.setDepthStencilState(depthWriteState)
    enc.setRenderPipelineState(backdropPipe)
    enc.setFragmentBytes(&u, length: MemoryLayout<PlushUniforms>.stride, index: 0)
    enc.setFragmentBytes(placed, length: placed.count, index: 1)
    enc.setFragmentBytes(shadowed, length: shadowed.count * MemoryLayout<Float>.stride, index: 2)
    enc.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)

    drawBody(enc, furBasePipe, &u, &fur, bones, instances: 1)
    drawFace(
      enc, &u, &fur, count: faceMesh.mouthIndexCount, offset: faceMesh.mouthIndexOffset)
    enc.setDepthStencilState(depthReadOnlyState)
    drawBody(enc, furShellPipe, &u, &fur, bones, instances: shellCount)
    enc.setDepthStencilState(depthWriteState)
    drawFace(enc, &u, &fur, count: faceMesh.eyesAndBrowsIndexCount, offset: 0)
  }

  private func drawBody(
    _ enc: MTLRenderCommandEncoder, _ pipe: MTLRenderPipelineState,
    _ u: inout PlushUniforms, _ fur: inout PlushStageFurUniforms,
    _ bones: [simd_float4x4], instances: Int
  ) {
    enc.setRenderPipelineState(pipe)
    enc.setVertexBuffer(bakedMesh.vertexBuffer, offset: 0, index: 0)
    enc.setVertexBytes(&u, length: MemoryLayout<PlushUniforms>.stride, index: 1)
    enc.setVertexBytes(&fur, length: MemoryLayout<PlushStageFurUniforms>.stride, index: 2)
    enc.setVertexBytes(bones, length: bones.count * MemoryLayout<simd_float4x4>.stride, index: 3)
    enc.setFragmentBytes(&u, length: MemoryLayout<PlushUniforms>.stride, index: 0)
    enc.setFragmentBytes(&fur, length: MemoryLayout<PlushStageFurUniforms>.stride, index: 1)
    enc.setFragmentBuffer(bakedMesh.restRig, offset: 0, index: 2)
    enc.drawIndexedPrimitives(
      type: .triangle, indexCount: bakedMesh.indexCount, indexType: .uint32,
      indexBuffer: bakedMesh.indexBuffer, indexBufferOffset: 0, instanceCount: instances)
  }

  private func drawFace(
    _ enc: MTLRenderCommandEncoder, _ u: inout PlushUniforms,
    _ fur: inout PlushStageFurUniforms, count: Int, offset: Int
  ) {
    enc.setRenderPipelineState(facePipe)
    enc.setVertexBuffer(faceMesh.vertexBuffer, offset: 0, index: 0)
    enc.setVertexBytes(&u, length: MemoryLayout<PlushUniforms>.stride, index: 1)
    enc.setVertexBytes(&fur, length: MemoryLayout<PlushStageFurUniforms>.stride, index: 2)
    enc.setFragmentBytes(&u, length: MemoryLayout<PlushUniforms>.stride, index: 0)
    enc.setFragmentBytes(&fur, length: MemoryLayout<PlushStageFurUniforms>.stride, index: 1)
    enc.drawIndexedPrimitives(
      type: .triangle, indexCount: count, indexType: .uint32,
      indexBuffer: faceMesh.indexBuffer, indexBufferOffset: offset)
  }

  private static func makePipeline(
    device: MTLDevice,
    lib: MTLLibrary,
    vert: String,
    frag: String,
    colorFormat: MTLPixelFormat,
    depthFormat: MTLPixelFormat,
    blend: Bool
  ) throws -> MTLRenderPipelineState {
    let desc = MTLRenderPipelineDescriptor()
    desc.vertexFunction = lib.makeFunction(name: vert)
    desc.fragmentFunction = lib.makeFunction(name: frag)
    desc.depthAttachmentPixelFormat = depthFormat
    let att = desc.colorAttachments[0]
    att?.pixelFormat = colorFormat
    if blend {
      att?.isBlendingEnabled = true
      att?.rgbBlendOperation = .add
      att?.alphaBlendOperation = .add
      att?.sourceRGBBlendFactor = .sourceAlpha
      att?.destinationRGBBlendFactor = .oneMinusSourceAlpha
      att?.sourceAlphaBlendFactor = .one
      att?.destinationAlphaBlendFactor = .oneMinusSourceAlpha
    }
    return try device.makeRenderPipelineState(descriptor: desc)
  }
}
