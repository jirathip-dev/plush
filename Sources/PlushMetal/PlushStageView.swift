import Foundation
import MetalKit
import PlushCore
import SwiftUI
import simd

/// Live animation and interaction state driving a `PlushStageView`.
@MainActor
public final class PlushStageState: ObservableObject {
  @Published public var plush: Plush
  @Published public var scene: PlushCore.Scene
  @Published public var mood: Mood
  @Published public var timeOfDay: Float
  @Published public var isTalking: Bool = false
  @Published public var lights: PlushLights = .neutral

  public var talkEnvelopeProvider: (@Sendable () -> Float)?
  public var visemeProvider: (@Sendable () -> Viseme)?
  public var onPet: (() -> Void)?
  public var onPetTick: (() -> Void)?
  public var onPoke: (() -> Void)?

  public var gazeTarget: SIMD2<Float> = .zero
  public var camOrbitTarget: Float = 0
  public var isPetting: Bool = false
  public var isBusy: Bool = false
  public var listenPerk: Float = 0
  public var petPulse: Float = 0
  public var pokePulse: Float = 0
  public var armWaveImpulse: Float = 0

  public var poses: [String: Pose] = [:]
  public var moodPoses: [Mood: String] = [:]
  public var petPose = "pet"
  public var pokePose = "poke"

  public init(plush: Plush, scene: PlushCore.Scene, mood: Mood = .cozy, timeOfDay: Float = 1.0) {
    self.plush = plush
    self.scene = scene
    self.mood = mood
    self.timeOfDay = timeOfDay
  }

  public func updatePet(active: Bool, normalizedPoint: SIMD2<Float>) {
    let started = active && !isPetting
    isPetting = active
    if active {
      gazeTarget = SIMD2<Float>(normalizedPoint.x * 0.65, normalizedPoint.y * 0.45)
      mood = .happy
      if started { onPet?() }
      onPetTick?()
    }
  }

  public func triggerPet() {
    petPulse = 1.0
    mood = .happy
    onPet?()
  }

  public func triggerPoke() {
    pokePulse = 1.0
    mood = .surprised
    onPoke?()
  }

  public func triggerWave() {
    armWaveImpulse = 1.0
  }
}

#if os(macOS)
  /// The macOS SwiftUI stage: one plush, standing on the sky, that looks, blinks and answers a poke.
  public struct PlushStageView: NSViewRepresentable {
    @ObservedObject private var state: PlushStageState

    public init(state: PlushStageState) {
      self.state = state
    }

    public func makeCoordinator() -> PlushMetalRenderer {
      PlushMetalRenderer(state: state)
    }

    public func makeNSView(context: Context) -> PlushInteractiveMTKView {
      let view = PlushInteractiveMTKView(frame: .zero, device: MTLCreateSystemDefaultDevice())
      view.configure(state: state)
      context.coordinator.attach(to: view)
      return view
    }

    public func updateNSView(_ nsView: PlushInteractiveMTKView, context: Context) {
      nsView.configure(state: state)
    }
  }
#elseif os(iOS)
  /// The iOS SwiftUI stage: one plush, standing on the sky, that looks, blinks and answers a poke.
  public struct PlushStageView: UIViewRepresentable {
    @ObservedObject private var state: PlushStageState

    public init(state: PlushStageState) {
      self.state = state
    }

    public func makeCoordinator() -> PlushMetalRenderer {
      PlushMetalRenderer(state: state)
    }

    public func makeUIView(context: Context) -> MTKView {
      let view = MTKView(frame: .zero, device: MTLCreateSystemDefaultDevice())
      context.coordinator.attach(to: view)
      return view
    }

    public func updateUIView(_ uiView: MTKView, context: Context) {}
  }
#endif
