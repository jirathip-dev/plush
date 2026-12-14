import PlushCore
import simd

/// Continuous parametric facial expression (portable contract for PlushMetal and Loom).
public struct PlushFaceState: Equatable, Sendable {
  public var mouthOpen: Float
  public var mouthRound: Float
  public var mouthSmile: Float
  public var browTilt: Float
  public var browRaise: Float
  public var eyeSquint: Float
  public var blush: Float

  public init(
    mouthOpen: Float = 0,
    mouthRound: Float = 0,
    mouthSmile: Float = 0.35,
    browTilt: Float = 0,
    browRaise: Float = 0,
    eyeSquint: Float = 0,
    blush: Float = 0.42
  ) {
    self.mouthOpen = mouthOpen
    self.mouthRound = mouthRound
    self.mouthSmile = mouthSmile
    self.browTilt = browTilt
    self.browRaise = browRaise
    self.eyeSquint = eyeSquint
    self.blush = blush
  }

  public static func forMood(_ mood: Mood, pet: Float, poke: Float) -> PlushFaceState {
    var face: PlushFaceState
    switch mood {
    case .cozy:
      face = PlushFaceState(
        mouthOpen: 0, mouthRound: 0, mouthSmile: 0.45,
        browTilt: 0.08, browRaise: 0.06, eyeSquint: 0.06, blush: 0.42)
    case .happy:
      face = PlushFaceState(
        mouthOpen: 0.06, mouthRound: 0.12, mouthSmile: 0.92,
        browTilt: 0.12, browRaise: 0.32, eyeSquint: 0.32, blush: 0.72)
    case .curious:
      face = PlushFaceState(
        mouthOpen: 0.04, mouthRound: 0.55, mouthSmile: 0.10,
        browTilt: 0.30, browRaise: 0.45, eyeSquint: 0.0, blush: 0.38)
    case .sleepy:
      face = PlushFaceState(
        mouthOpen: 0.02, mouthRound: 0.40, mouthSmile: 0.12,
        browTilt: 0.35, browRaise: -0.20, eyeSquint: 0.58, blush: 0.35)
    case .surprised:
      face = PlushFaceState(
        mouthOpen: 0.48, mouthRound: 0.85, mouthSmile: -0.10,
        browTilt: 0.22, browRaise: 0.85, eyeSquint: 0.0, blush: 0.58)
    }
    if pet > 0.01 {
      let k = min(1, pet)
      face.mouthSmile = min(1, face.mouthSmile + 0.55 * k)
      face.eyeSquint = min(1, face.eyeSquint + 0.65 * k)
      face.blush = min(1, face.blush + 0.48 * k)
      face.browTilt = face.browTilt + (0.28 - face.browTilt) * k
      face.browRaise = face.browRaise + (0.18 - face.browRaise) * k
    }
    if poke > 0.01 {
      let k = min(1, poke)
      face.mouthOpen = max(face.mouthOpen, 0.58 * k)
      face.mouthRound = max(face.mouthRound, 0.88 * k)
      face.browRaise = min(1, face.browRaise + 0.75 * k)
      face.eyeSquint *= max(0, 1 - k)
      face.blush = min(1, face.blush + 0.35 * k)
    }
    return face
  }

  public func applyingViseme(_ viseme: Viseme) -> PlushFaceState {
    var out = self
    out.mouthOpen = max(out.mouthOpen, min(1, viseme.open))
    if viseme.open > 0.04 {
      let w = min(1, viseme.open * 2.5)
      out.mouthRound = out.mouthRound + (viseme.round - out.mouthRound) * w
      out.mouthSmile = out.mouthSmile + (viseme.smile - out.mouthSmile) * (w * 0.6)
    }
    return out
  }

  public func blended(toward target: PlushFaceState, _ t: Float) -> PlushFaceState {
    let k = max(0, min(1, t))
    func mix(_ a: Float, _ b: Float) -> Float { a + (b - a) * k }
    return PlushFaceState(
      mouthOpen: mix(mouthOpen, target.mouthOpen),
      mouthRound: mix(mouthRound, target.mouthRound),
      mouthSmile: mix(mouthSmile, target.mouthSmile),
      browTilt: mix(browTilt, target.browTilt),
      browRaise: mix(browRaise, target.browRaise),
      eyeSquint: mix(eyeSquint, target.eyeSquint),
      blush: mix(blush, target.blush)
    )
  }

  public var packed0: SIMD4<Float> {
    SIMD4<Float>(mouthOpen, mouthRound, mouthSmile, blush)
  }

  public var packed1: SIMD4<Float> {
    SIMD4<Float>(browTilt, browRaise, eyeSquint, 0)
  }
}
