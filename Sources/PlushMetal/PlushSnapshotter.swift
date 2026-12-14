import CoreGraphics
import Foundation
import ImageIO
import Metal
import PlushCore
import PlushRig
import UniformTypeIdentifiers
import simd

/// One still PNG to draw: the plush standing in its scene among the props, seen from the scene's camera.
public struct PlushSnapshotRequest: Sendable {
  public var filename: String
  public var plush: Plush
  public var scene: Scene
  public var props: [Prop]
  public var width: Int
  public var height: Int
  public var timeOfDay: Float
  public var mood: Mood
  public var facingYaw: Float
  public var talk: Float
  public var camOrbit: Float
  public var pose: Pose
  public var time: Float
  public var faceOverride: PlushFaceState?

  public init(
    filename: String,
    plush: Plush,
    scene: Scene,
    props: [Prop],
    width: Int = 720,
    height: Int = 900,
    timeOfDay: Float = 1.0,
    mood: Mood = .cozy,
    facingYaw: Float = 0.0,
    talk: Float = 0.0,
    camOrbit: Float = 0.0,
    pose: Pose = standPose(),
    time: Float = 0.0,
    faceOverride: PlushFaceState? = nil
  ) {
    self.filename = filename
    self.plush = plush
    self.scene = scene
    self.props = props
    self.width = width
    self.height = height
    self.timeOfDay = timeOfDay
    self.mood = mood
    self.facingYaw = facingYaw
    self.talk = talk
    self.camOrbit = camOrbit
    self.pose = pose
    self.time = time
    self.faceOverride = faceOverride
  }
}

/// Draws stills offscreen, each a PNG, for checks, thumbnails and icons.
public enum PlushSnapshotter {
  public static func render(_ requests: [PlushSnapshotRequest], to directory: URL) throws -> [URL] {
    guard let device = MTLCreateSystemDefaultDevice(),
      let queue = device.makeCommandQueue()
    else {
      throw NSError(
        domain: "PlushSnapshotter", code: 1,
        userInfo: [NSLocalizedDescriptionKey: "No Metal device available"])
    }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)

    var cache: [PlushHybridPipeline] = []
    var written: [URL] = []
    for req in requests {
      let hybrid: PlushHybridPipeline
      if let existing = cache.first(where: { $0.draws(req.plush, in: req.scene, with: req.props) })
      {
        hybrid = existing
      } else {
        let built = try PlushHybridPipeline(
          plush: req.plush, scene: req.scene, props: req.props, device: device, queue: queue,
          colorFormat: .rgba8Unorm, depthFormat: .depth32Float)
        cache.append(built)
        hybrid = built
      }
      let outURL = directory.appendingPathComponent(req.filename)
      try renderOne(req, hybrid: hybrid, device: device, queue: queue, to: outURL)
      written.append(outURL)
    }
    return written
  }

  private static func passDescriptor(color: MTLTexture, depth: MTLTexture)
    -> MTLRenderPassDescriptor
  {
    let rpd = MTLRenderPassDescriptor()
    rpd.colorAttachments[0].texture = color
    rpd.colorAttachments[0].loadAction = .clear
    rpd.colorAttachments[0].storeAction = .store
    rpd.depthAttachment.texture = depth
    rpd.depthAttachment.loadAction = .clear
    rpd.depthAttachment.clearDepth = 1.0
    rpd.depthAttachment.storeAction = .dontCare
    return rpd
  }

  private static func renderOne(
    _ req: PlushSnapshotRequest,
    hybrid: PlushHybridPipeline,
    device: MTLDevice,
    queue: MTLCommandQueue,
    to url: URL
  ) throws {
    let ss = 2
    let rw = req.width * ss
    let rh = req.height * ss
    let (colorTex, depthTex) = try makeTargets(device: device, width: rw, height: rh)
    let rpd = passDescriptor(color: colorTex, depth: depthTex)

    var pose = req.pose
    pose.view = 0
    var rigState = PlushRigState(pose: pose)
    rigState.position = SIMD3(0, 0.015, 0)
    rigState.yaw = req.facingYaw
    let baseFace = PlushFaceState.forMood(req.mood, pet: 0, poke: 0)
    let face =
      req.faceOverride
      ?? (req.talk > 0.02
        ? baseFace.applyingViseme(Viseme(open: req.talk, round: 0.35, smile: 0.3))
        : baseFace)
    let u = PlushUniforms(
      palette: hybrid.info.palette, scene: req.scene, resolution: SIMD2(Float(rw), Float(rh)),
      time: req.time, timeOfDay: req.timeOfDay, gaze: .zero, orbit: req.camOrbit,
      figure: .zero)
    var frame = PlushFrame(
      hybrid: hybrid, rig: rigState, face: face, uniforms: u, motion: SIMD3(0, -0.35, 0))

    guard let cb = queue.makeCommandBuffer(),
      let enc = cb.makeRenderCommandEncoder(descriptor: rpd)
    else { throw NSError(domain: "PlushSnapshotter", code: 2) }
    frame.encode(hybrid, into: enc)
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()

    try writeDownsampledPNG(
      colorTex: colorTex, width: req.width, height: req.height, ss: ss, to: url)
  }

  private static func makeTargets(device: MTLDevice, width: Int, height: Int) throws -> (
    MTLTexture, MTLTexture
  ) {
    let cd = MTLTextureDescriptor.texture2DDescriptor(
      pixelFormat: .rgba8Unorm, width: width, height: height, mipmapped: false)
    cd.usage = [.renderTarget]
    cd.storageMode = .shared
    let dd = MTLTextureDescriptor.texture2DDescriptor(
      pixelFormat: .depth32Float, width: width, height: height, mipmapped: false)
    dd.usage = [.renderTarget]
    dd.storageMode = .private
    guard let ct = device.makeTexture(descriptor: cd), let dt = device.makeTexture(descriptor: dd)
    else { throw NSError(domain: "PlushSnapshotter", code: 3) }
    return (ct, dt)
  }

  private static func writeDownsampledPNG(
    colorTex: MTLTexture, width: Int, height: Int, ss: Int, to url: URL
  ) throws {
    let rw = width * ss
    let rh = height * ss
    var raw = [UInt8](repeating: 0, count: rw * rh * 4)
    colorTex.getBytes(
      &raw, bytesPerRow: rw * 4, from: MTLRegionMake2D(0, 0, rw, rh), mipmapLevel: 0)
    var out = [UInt8](repeating: 0, count: width * height * 4)
    let area = ss * ss
    for y in 0..<height {
      for x in 0..<width {
        var r = 0
        var g = 0
        var b = 0
        for sy in 0..<ss {
          for sx in 0..<ss {
            let idx = ((y * ss + sy) * rw + (x * ss + sx)) * 4
            r += Int(raw[idx])
            g += Int(raw[idx + 1])
            b += Int(raw[idx + 2])
          }
        }
        let o = (y * width + x) * 4
        out[o] = UInt8(r / area)
        out[o + 1] = UInt8(g / area)
        out[o + 2] = UInt8(b / area)
        out[o + 3] = 255
      }
    }
    let cs = CGColorSpaceCreateDeviceRGB()
    let info = CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue)
    guard
      let ctx = CGContext(
        data: &out, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
        space: cs, bitmapInfo: info.rawValue),
      let cgImg = ctx.makeImage(),
      let dest = CGImageDestinationCreateWithURL(
        url as CFURL, UTType.png.identifier as CFString, 1, nil)
    else { throw NSError(domain: "PlushSnapshotter", code: 4) }
    CGImageDestinationAddImage(dest, cgImg, nil)
    guard CGImageDestinationFinalize(dest) else {
      throw NSError(domain: "PlushSnapshotter", code: 5)
    }
  }
}
