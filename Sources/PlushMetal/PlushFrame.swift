import Foundation
import Metal
import PlushCore
import PlushRig
import simd

internal struct PlushFrame {
  internal var uniforms: PlushUniforms
  internal var fur: PlushStageFurUniforms
  internal let bones: [simd_float4x4]

  internal init(
    hybrid: PlushHybridPipeline, rig: PlushRigState, face: PlushFaceState,
    uniforms: PlushUniforms, motion: SIMD3<Float>
  ) {
    let info = hybrid.info
    let eval = PlushRigEvaluation(plush: hybrid.plush, state: rig, chalk: info.chalk)
    let furLen = max(0.022, min(0.046, info.proportions.furAmplitude * 3.8))
    let pokeAt = eval.skeleton.hips.matrix * SIMD4<Float>(0, 0.1, 0.4, 1)
    self.bones = hybrid.bakedMesh.skinPalette.deltaMatrices(
      pose: eval.pose, skeleton: eval.skeleton)
    self.uniforms = uniforms
    self.fur = PlushStageFurUniforms(
      worldMatrix: eval.worldMatrix,
      headWorldMatrix: eval.worldMatrix * eval.skeleton.head.matrix,
      face0: face.packed0,
      face1: SIMD4(face.browTilt, face.browRaise, face.eyeSquint, furLen),
      motion: SIMD4(motion, Float(hybrid.shellCount)),
      headParams: SIMD4(info.proportions.headScale.x, 1.0, rig.blink, rig.earL),
      earParams: SIMD4(rig.earR, rig.crest, rig.poke, 0),
      pokeLocal: SIMD4(pokeAt.x, pokeAt.y, pokeAt.z, 0)
    )
  }

  internal mutating func encode(_ hybrid: PlushHybridPipeline, into enc: MTLRenderCommandEncoder) {
    hybrid.encode(into: enc, uniforms: &uniforms, fur: &fur, bones: bones)
  }
}
