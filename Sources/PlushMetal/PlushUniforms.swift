import Foundation
import PlushCore
import simd

internal struct PlushLights {
  internal var keyDir: SIMD4<Float>
  internal var accentPos: SIMD4<Float>
  internal var accentColor: SIMD4<Float>
  internal var accentPower: SIMD4<Float>
  internal var dayKey: SIMD4<Float>
  internal var duskKey: SIMD4<Float>
  internal var nightKey: SIMD4<Float>
  internal var dayAmbient: SIMD4<Float>
  internal var duskAmbient: SIMD4<Float>
  internal var nightAmbient: SIMD4<Float>

  internal init(_ l: Lighting) {
    func v(_ x: Vec3) -> SIMD4<Float> { SIMD4(x.simd, 0) }
    keyDir = v(l.keyDir)
    accentPos = v(l.accentPos)
    accentColor = v(l.accentColor)
    accentPower = v(l.accentPower)
    dayKey = v(l.dayKey)
    duskKey = v(l.duskKey)
    nightKey = v(l.nightKey)
    dayAmbient = v(l.dayAmbient)
    duskAmbient = v(l.duskAmbient)
    nightAmbient = v(l.nightAmbient)
  }
}

internal struct PlushSky {
  internal var dayHorizon: SIMD4<Float>
  internal var dayZenith: SIMD4<Float>
  internal var duskHorizon: SIMD4<Float>
  internal var duskZenith: SIMD4<Float>
  internal var nightHorizon: SIMD4<Float>
  internal var nightZenith: SIMD4<Float>

  internal init(_ s: Sky) {
    dayHorizon = SIMD4(s.day.horizon.simd, 0)
    dayZenith = SIMD4(s.day.zenith.simd, 0)
    duskHorizon = SIMD4(s.dusk.horizon.simd, 0)
    duskZenith = SIMD4(s.dusk.zenith.simd, 0)
    nightHorizon = SIMD4(s.night.horizon.simd, 0)
    nightZenith = SIMD4(s.night.zenith.simd, 0)
  }
}

internal struct PlushUniforms {
  internal var resolution: SIMD2<Float>
  internal var time: Float
  internal var timeOfDay: Float
  internal var gaze: SIMD2<Float>
  internal var figure: SIMD4<Float>
  internal var camera: SIMD4<Float>
  internal var camTarget: SIMD4<Float>
  internal var furColor: SIMD4<Float>
  internal var blushColor: SIMD4<Float>
  internal var stitchColor: SIMD4<Float>
  internal var lights: PlushLights
  internal var sky: PlushSky

  internal init(
    palette: Palette, scene: Scene, resolution: SIMD2<Float>, time: Float, timeOfDay: Float,
    gaze: SIMD2<Float>, orbit: Float, figure: SIMD3<Float>
  ) {
    self.resolution = resolution
    self.time = time
    self.timeOfDay = timeOfDay
    self.gaze = gaze
    self.figure = SIMD4(figure, 0)
    self.camera = SIMD4(scene.camera.distance, orbit, scene.camera.focalLength, 0)
    self.camTarget = SIMD4(scene.camera.target.simd, scene.camera.height)
    self.furColor = SIMD4(palette.fur.simd, 0)
    self.blushColor = SIMD4(palette.blush.simd, 0)
    self.stitchColor = SIMD4(palette.stitch.simd, 0)
    self.lights = PlushLights(scene.lighting)
    self.sky = PlushSky(scene.sky)
  }
}
