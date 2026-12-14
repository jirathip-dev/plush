import Foundation
import PlushCore
import simd

/// The rest bones and capsules the stage skins its baked mesh with.
public struct PlushSkinPalette: Sendable {
  public static let boneCount = 13

  public var restBones: [simd_float4x4]
  public var restInvBones: [simd_float4x4]
  public var capsuleStart: [SIMD4<Float>]
  public var capsuleEnd: [SIMD4<Float>]
  public var headOrigin: SIMD3<Float>
  public var restHeadInv: simd_float4x4
  public var tailRoot: SIMD3<Float>

  /// The palette of `plush` in its rest pose: the stand, seen from the front.
  public init(plush: Plush) {
    var restPose = standPose()
    restPose.view = 0
    let sk = plush.skeleton(pose: restPose, look: Vec2(x: 0, y: 0))
    self.tailRoot = plush.info().rig.tailRoot.simd
    let bones = Self.bones(skeleton: sk, tailRoot: tailRoot, tailAngleDeg: restPose.tail)
    self.restBones = bones
    self.restInvBones = bones.map(\.inverse)
    self.headOrigin = sk.head.origin.simd
    self.restHeadInv = sk.head.inverse

    let h = sk.hips.origin.simd
    let hd = sk.head.origin.simd
    let t0 = sk.tail[0].simd
    let t3 = sk.tail[3].simd
    let at = { (list: [Vec3], i: Int) in list[i].simd }
    let shoe = sk.shoe.map(\.origin.simd)
    let segs: [(SIMD3<Float>, SIMD3<Float>, Float)] = [
      (h + SIMD3(0, -0.18, 0), h + SIMD3(0, 0.36, 0), 0.32),
      (hd + SIMD3(0, -0.10, 0), hd + SIMD3(0, 0.24, 0), 0.38),
      (at(sk.armRoot, 0), at(sk.elbow, 0), 0.11),
      (at(sk.elbow, 0), at(sk.paw, 0), 0.09),
      (at(sk.armRoot, 1), at(sk.elbow, 1), 0.11),
      (at(sk.elbow, 1), at(sk.paw, 1), 0.09),
      (sk.leg[0].origin.simd, sk.shin[0].origin.simd, 0.17),
      (sk.shin[0].origin.simd, shoe[0], 0.12),
      (shoe[0], shoe[0] + SIMD3(0, -0.04, 0.24), 0.11),
      (sk.leg[1].origin.simd, sk.shin[1].origin.simd, 0.17),
      (sk.shin[1].origin.simd, shoe[1], 0.12),
      (shoe[1], shoe[1] + SIMD3(0, -0.04, 0.24), 0.11),
      (SIMD3(t0.x, t0.y, t0.z), SIMD3(t3.x, t3.y, t3.z), 0.12),
    ]
    self.capsuleStart = segs.map { SIMD4<Float>($0.0, $0.2) }
    self.capsuleEnd = segs.map { SIMD4<Float>($0.1, 0) }
  }

  /// Each bone's move from its rest place to its place in `skeleton`, posed by `pose`.
  public func deltaMatrices(pose: Pose, skeleton: Skeleton) -> [simd_float4x4] {
    let current = Self.bones(skeleton: skeleton, tailRoot: tailRoot, tailAngleDeg: pose.tail)
    return zip(current, restInvBones).map { $0.0 * $0.1 }
  }

  /// The thirteen bones as matrices: hips, head, each arm and forearm, each leg, shin and shoe, the tail.
  public static func bones(skeleton sk: Skeleton, tailRoot: SIMD3<Float>, tailAngleDeg: Float)
    -> [simd_float4x4]
  {
    let tailRad = tailAngleDeg * Float.pi / 180
    let c = cos(tailRad)
    let s = sin(tailRad)
    let rxTail = simd_float4x4(
      SIMD4(1, 0, 0, 0), SIMD4(0, c, s, 0), SIMD4(0, -s, c, 0), SIMD4(0, 0, 0, 1))
    let toRoot = simd_float4x4(
      SIMD4(1, 0, 0, 0), SIMD4(0, 1, 0, 0), SIMD4(0, 0, 1, 0), SIMD4(tailRoot, 1))
    let frames = [
      sk.hips, sk.head, sk.arm[0], sk.fore[0], sk.arm[1], sk.fore[1],
      sk.leg[0], sk.shin[0], sk.shoe[0], sk.leg[1], sk.shin[1], sk.shoe[1],
    ]
    return frames.map(\.matrix) + [sk.hips.matrix * toRoot * rxTail]
  }
}
