import Foundation
import PlushCore
import simd

/// The simple, app-facing state for one live or still plush.
public struct PlushRigState: Sendable {
  public var pose: Pose
  public var position: SIMD3<Float> = .zero
  public var yaw: Float = 0
  public var scale: Float = 0.92
  public var squash: Float = 0
  public var blink: Float = 0
  public var earL: Float = 0
  public var earR: Float = 0
  public var crest: Float = 0
  public var gaze: SIMD2<Float> = .zero
  public var headYaw: Float = 0
  public var headPitch: Float = 0
  public var poke: Float = 0
  public var pokePose: Pose?
  public var pet: Float = 0
  public var petPose: Pose?

  public init(pose: Pose) { self.pose = pose }

  /// Where the figure stands: its position, its turn about +y and its size, squashed by the pose too.
  public func placement() -> Placement {
    let turn = simd_float3x3(simd_quatf(angle: yaw, axis: SIMD3(0, 1, 0))).transpose
    let rotation = Rotation(
      row0: Vec3(turn.columns.0), row1: Vec3(turn.columns.1), row2: Vec3(turn.columns.2))
    let world = Frame(rotation: rotation, origin: Vec3(position), s: scale)
    return Placement(world: world, squash: squash + pose.squash)
  }

  /// The channels BODY.md §3 reads, filled from this state, its pose and the recipe's chalk.
  public func channels(chalk: Float, pokeAt: SIMD3<Float>) -> Channels {
    let eyes: [String: Float] = [
      "open": 0, "shut": 1, "narrow": 2, "wide": 3, "happy": 4, "strain": 5, "sleepy": 6,
    ]
    let paws = max(chalk, pose.chalky ? 1 : 0)
    let petting = min(1, pet)
    var out = defaultChannels()
    out.floats.merge(
      [
        "ear_L": earL, "ear_R": earR, "crest": crest, "blink": blink,
        "eye_kind": eyes[pose.eyes] ?? 0, "mouth": pose.tongue ? 1 : pose.mouth ? 2 : 0,
        "poke": poke, "blush_amount": 0.42 + 0.5 * petting, "blush_size": 1 + 0.4 * petting,
        "chalk_L": paws, "chalk_R": paws, "props": 1,
      ]
    ) { $1 }
    out.pokeAt = Vec3(pokeAt)
    out.look = Vec2(gaze)
    return out
  }
}

/// A plush evaluated in one state: the rig bytes for its shader, the pose, the skeleton and where it stands.
public struct PlushRigEvaluation: Sendable {
  public let rig: Data
  public let pose: Pose
  public let skeleton: Skeleton
  public let worldMatrix: simd_float4x4
  public let squash: Float

  /// Blends the pet and poke poses in, poses the skeleton and writes the rig bytes.
  public init(plush: Plush, state: PlushRigState, chalk: Float) {
    var pose = state.pose
    if state.pet > 0.01, let pet = state.petPose {
      pose = blend(a: pose, b: pet, t: min(1, state.pet))
    }
    if state.poke > 0.01, let poke = state.pokePose {
      pose = blend(a: pose, b: poke, t: min(1, state.poke))
    }
    var posed = state
    posed.pose = pose
    let look = Vec2(x: state.headYaw, y: state.headPitch)
    let skeleton = plush.skeleton(pose: pose, look: look)
    let pokeAt = (skeleton.hips.matrix * SIMD4<Float>(0, 0.1, 0.4, 1))
    let place = posed.placement()
    let q = max(-0.25, min(0.25, place.squash))
    let squashed = simd_float4x4(diagonal: SIMD4(1 + q * 0.5, 1 - q, 1 + q * 0.5, 1))
    self.rig = plush.rig(
      pose: pose, look: look,
      channels: posed.channels(chalk: chalk, pokeAt: SIMD3(pokeAt.x, pokeAt.y, pokeAt.z)),
      place: place)
    self.pose = pose
    self.skeleton = skeleton
    self.worldMatrix = place.world.matrix * squashed
    self.squash = q
  }
}
