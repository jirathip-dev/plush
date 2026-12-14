import Foundation
import PlushCore
import simd

/// The stage's key light, accent lamp and ambient, each at day, dusk and night.
public struct PlushLights: Sendable {
  public var keyDir: SIMD4<Float>
  public var accentPos: SIMD4<Float>
  public var accentColor: SIMD4<Float>
  public var accentPower: SIMD4<Float>
  public var dayKey: SIMD4<Float>
  public var duskKey: SIMD4<Float>
  public var nightKey: SIMD4<Float>
  public var dayAmbient: SIMD4<Float>
  public var duskAmbient: SIMD4<Float>
  public var nightAmbient: SIMD4<Float>

  /// A plain white key from the front and above, a grey ambient and no accent lamp.
  public static let neutral = PlushLights(
    keyDir: SIMD4(0.3, 0.8, 0.6, 0),
    accentPos: SIMD4(-1.2, 0.5, -0.7, 0),
    accentColor: SIMD4(1, 1, 1, 0),
    accentPower: .zero,
    dayKey: SIMD4(1.15, 1.15, 1.15, 0),
    duskKey: SIMD4(1.0, 0.85, 0.7, 0),
    nightKey: SIMD4(0.45, 0.5, 0.65, 0),
    dayAmbient: SIMD4(0.4, 0.4, 0.42, 0),
    duskAmbient: SIMD4(0.3, 0.27, 0.3, 0),
    nightAmbient: SIMD4(0.14, 0.16, 0.24, 0)
  )
}

internal struct PlushUniforms {
  internal var resolution: SIMD2<Float>
  internal var time: Float
  internal var timeOfDay: Float
  internal var gaze: SIMD2<Float>
  internal var posXZ: SIMD2<Float>
  internal var camera: SIMD4<Float>
  internal var camTarget: SIMD4<Float>
  internal var furColor: SIMD4<Float>
  internal var blushColor: SIMD4<Float>
  internal var stitchColor: SIMD4<Float>
  internal var lights: PlushLights

  internal init(
    palette: Palette, camera: Camera, lights: PlushLights, resolution: SIMD2<Float>,
    time: Float, timeOfDay: Float, gaze: SIMD2<Float>, orbit: Float
  ) {
    self.resolution = resolution
    self.time = time
    self.timeOfDay = timeOfDay
    self.gaze = gaze
    self.posXZ = .zero
    self.camera = SIMD4(camera.distance, orbit, 0, 0)
    self.camTarget = SIMD4(camera.target.simd, camera.height)
    self.furColor = SIMD4(palette.fur.simd, 0)
    self.blushColor = SIMD4(palette.blush.simd, 0)
    self.stitchColor = SIMD4(palette.stitch.simd, 0)
    self.lights = lights
  }
}
