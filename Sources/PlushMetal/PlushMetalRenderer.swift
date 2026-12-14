import Foundation
import MetalKit
import PlushCore
import PlushRig
import simd

/// The stage's shell-fur Metal renderer: one plush walking its scene among the scene's props.
@MainActor
public final class PlushMetalRenderer: NSObject, MTKViewDelegate {
  internal let state: PlushStageState
  private var device: MTLDevice?
  private var queue: MTLCommandQueue?
  private var hybrid: PlushHybridPipeline?
  internal var startTime: CFAbsoluteTime = CFAbsoluteTimeGetCurrent()
  internal var lastFrameTime: CFAbsoluteTime = CFAbsoluteTimeGetCurrent()

  internal var smoothTod: Float
  internal var currentPose = standPose()
  internal var currentFace = PlushFaceState()
  internal var poseInitialized = false
  internal var gaze: SIMD2<Float> = .zero
  internal var idleGlance: SIMD2<Float> = .zero
  internal var nextGlance: Float = 3.2
  internal var camOrbit: Float = 0
  internal var blink: Float = 0
  internal var blinkPhase: Float = 0
  internal var nextBlink: Float = 2.4
  internal var pet: Float = 0
  internal var poke: Float = 0
  internal var pokeSpring: Float = 0
  internal var pokeTimer: Float = 9.0
  internal var waveTimer: Float = 9.0
  internal var hop: Float = 0
  internal var armWave: Float = 0
  internal var talk: Float = 0
  internal var smoothViseme = Viseme(open: 0, round: 0, smile: 0)
  internal var earLTimer: Float = 1.8
  internal var earRTimer: Float = 3.2
  internal var earL: Float = 0
  internal var earR: Float = 0
  internal var tuft: Float = 0
  internal var facingYaw: Float = 0
  internal var facingTurn: Float = 0
  internal var walker: (plush: Plush, walker: Walker)?
  internal var stance: Stance?
  internal var walkSpeed: Float = 0
  internal var waypointIndex: Int = 0
  internal var nextWanderIn: Float = 4.5

  public init(state: PlushStageState) {
    self.state = state
    self.smoothTod = state.timeOfDay
    super.init()
  }

  public func attach(to view: MTKView) {
    guard let dev = MTLCreateSystemDefaultDevice() else { return }
    view.device = dev
    view.colorPixelFormat = .bgra8Unorm
    view.depthStencilPixelFormat = .depth32Float
    view.clearDepth = 1.0
    view.framebufferOnly = true
    view.preferredFramesPerSecond = 60
    view.enableSetNeedsDisplay = false
    view.isPaused = false
    view.autoResizeDrawable = false
    view.delegate = self
    clampDrawable(of: view)

    self.device = dev
    self.queue = dev.makeCommandQueue()
    rebuildPipeline()
  }

  public func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}

  private func clampDrawable(of view: MTKView) {
    let maxSide: CGFloat = 1120
    #if os(macOS)
      let scale = max(view.window?.backingScaleFactor ?? 2.0, 1.0)
    #else
      let scale = max(view.contentScaleFactor, 1.0)
    #endif
    let targetW = view.bounds.width * min(scale, 1.5)
    let targetH = view.bounds.height * min(scale, 1.5)
    guard targetW > 1, targetH > 1 else { return }
    let factor = min(1.0, maxSide / max(targetW, targetH))
    let clamped = CGSize(width: floor(targetW * factor), height: floor(targetH * factor))
    if abs(view.drawableSize.width - clamped.width) > 0.5
      || abs(view.drawableSize.height - clamped.height) > 0.5
    {
      view.drawableSize = clamped
    }
  }

  private func rebuildPipeline() {
    guard let dev = device, let q = queue else { return }
    do {
      hybrid = try PlushHybridPipeline(
        plush: state.plush, scene: state.scene, props: state.props, device: dev, queue: q,
        colorFormat: .bgra8Unorm, depthFormat: .depth32Float)
    } catch {
      assertionFailure("PlushMetal pipeline failed: \(error)")
    }
  }

  public func draw(in view: MTKView) {
    if hybrid?.draws(state.plush, in: state.scene, with: state.props) != true {
      rebuildPipeline()
    }
    clampDrawable(of: view)
    guard let hybrid, let queue,
      let rpd = view.currentRenderPassDescriptor,
      let drawable = view.currentDrawable,
      let cb = queue.makeCommandBuffer(),
      let enc = cb.makeRenderCommandEncoder(descriptor: rpd)
    else { return }

    let now = CFAbsoluteTimeGetCurrent()
    let dt = Float(min(max(now - lastFrameTime, 1.0 / 240.0), 1.0 / 20.0))
    lastFrameTime = now
    let elapsed = Float(now - startTime)
    stepRig(dt: dt, elapsed: elapsed)

    var frame = buildFrame(hybrid: hybrid, size: view.drawableSize, elapsed: elapsed)
    frame.encode(hybrid, into: enc)
    enc.endEncoding()

    cb.present(drawable)
    cb.commit()
  }

  private func buildFrame(hybrid: PlushHybridPipeline, size: CGSize, elapsed: Float) -> PlushFrame {
    let w = Float(max(size.width, 1))
    let h = Float(max(size.height, 1))
    let breath = sin(elapsed * 2.1)
    let happyBounce: Float = state.mood == .happy ? abs(sin(elapsed * 4.2)) * 0.032 : 0
    hop = max(0, pokeSpring) * 0.14 + happyBounce + talk * 0.018
    let squash = breath * 0.018 - pokeSpring * 0.11 + pet * 0.04

    let u = PlushUniforms(
      palette: hybrid.info.palette, scene: state.scene, resolution: SIMD2<Float>(w, h),
      time: elapsed, timeOfDay: smoothTod, gaze: gaze, orbit: camOrbit,
      figure: SIMD3(state.plushPosXZ, hop))
    let swayVec = SIMD3<Float>(
      sin(elapsed * 1.6) * 0.14, -0.35 - hop * 1.8, cos(elapsed * 1.3) * 0.10)
    return PlushFrame(
      hybrid: hybrid, rig: makeRigState(elapsed: elapsed, squash: squash), face: currentFace,
      uniforms: u, motion: swayVec)
  }
}
