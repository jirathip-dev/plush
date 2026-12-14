import Foundation
import MetalKit
import simd

#if os(macOS)
  /// The stage's macOS view: a drag pets, a tap on the body pokes and on the floor walks there, a right drag or scroll turns the camera.
  public final class PlushInteractiveMTKView: MTKView {
    private var state: PlushStageState?
    private var dragDistance: CGFloat = 0
    private var mouseDownPoint: CGPoint = .zero
    private var isOrbitDragging = false

    internal func configure(state: PlushStageState) {
      self.state = state
    }

    public override func updateTrackingAreas() {
      super.updateTrackingAreas()
      for area in trackingAreas { removeTrackingArea(area) }
      addTrackingArea(
        NSTrackingArea(
          rect: bounds,
          options: [.activeInKeyWindow, .mouseMoved, .inVisibleRect],
          owner: self,
          userInfo: nil
        ))
    }

    public override func mouseMoved(with event: NSEvent) {
      guard let state, !state.isPetting else { return }
      let n = normalizedPoint(for: event)
      state.gazeTarget = SIMD2<Float>(n.x * 0.75, n.y * 0.55)
    }

    public override func mouseDown(with event: NSEvent) {
      dragDistance = 0
      mouseDownPoint = convert(event.locationInWindow, from: nil)
      isOrbitDragging = event.modifierFlags.contains(.option)
    }

    public override func rightMouseDown(with event: NSEvent) {
      dragDistance = 0
      mouseDownPoint = convert(event.locationInWindow, from: nil)
      isOrbitDragging = true
    }

    public override func rightMouseDragged(with event: NSEvent) {
      guard let state else { return }
      let pt = convert(event.locationInWindow, from: nil)
      let dx = Float(pt.x - mouseDownPoint.x)
      mouseDownPoint = pt
      state.camOrbitTarget = max(-0.88, min(0.88, state.camOrbitTarget - dx * 0.006))
    }

    public override func rightMouseUp(with event: NSEvent) {
      isOrbitDragging = false
    }

    public override func scrollWheel(with event: NSEvent) {
      guard let state else { return }
      let dx = Float(event.scrollingDeltaX)
      guard abs(dx) > 0.1 else { return }
      state.camOrbitTarget = max(-0.88, min(0.88, state.camOrbitTarget + dx * 0.004))
    }

    public override func mouseDragged(with event: NSEvent) {
      guard let state else { return }
      let pt = convert(event.locationInWindow, from: nil)
      let dx = Float(pt.x - mouseDownPoint.x)
      dragDistance += hypot(pt.x - mouseDownPoint.x, pt.y - mouseDownPoint.y)
      mouseDownPoint = pt

      if isOrbitDragging {
        state.camOrbitTarget = max(-0.88, min(0.88, state.camOrbitTarget - dx * 0.006))
        return
      }
      if dragDistance > 12 {
        state.updatePet(active: true, normalizedPoint: normalizedPoint(for: event))
      }
    }

    public override func mouseUp(with event: NSEvent) {
      let wasTap = dragDistance <= 12 && !isOrbitDragging
      let n = normalizedPoint(for: event)
      isOrbitDragging = false
      guard let state else { return }
      state.updatePet(active: false, normalizedPoint: .zero)
      guard wasTap else { return }
      let screenX = state.plushPosXZ.x * 0.72
      if abs(n.x - screenX) < 0.34 && n.y > -0.25 && n.y < 0.72 {
        state.triggerPoke()
      } else {
        state.walkToFloor(normalizedX: n.x, normalizedY: n.y)
      }
    }

    private func normalizedPoint(for event: NSEvent) -> SIMD2<Float> {
      let pt = convert(event.locationInWindow, from: nil)
      let nx = Float((pt.x / max(bounds.width, 1)) * 2.0 - 1.0)
      let ny = Float((pt.y / max(bounds.height, 1)) * 2.0 - 1.0)
      return SIMD2<Float>(max(-1, min(1, nx)), max(-1, min(1, ny)))
    }
  }
#endif
