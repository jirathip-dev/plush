import Foundation
import PlushCore
import PlushMetal

@main
internal struct PlushSnapshotCLI {
  private static let moods: [String: Mood] = [
    "cozy": .cozy, "happy": .happy, "curious": .curious, "sleepy": .sleepy,
    "surprised": .surprised,
  ]

  internal static func main() throws {
    let parsed = try parseArguments(Array(CommandLine.arguments.dropFirst()))
    let outDir = parsed.0
    var options = parsed.1
    let (plush, outfitSuffix) = try loadPlush(&options)
    guard let scenePath = options.removeValue(forKey: "scene") else {
      throw usage("--scene is required")
    }
    let scene = try scene(json: text(scenePath))
    let props = try (options.removeValue(forKey: "props") ?? "")
      .split(separator: ",").map { try Prop(json: text(String($0))) }
    let (width, height) = try parseSize(&options)
    let pose = try loadPose(&options)
    let moodName = options.removeValue(forKey: "mood") ?? "happy"
    guard let mood = moods[moodName] else { throw usage("unknown mood `\(moodName)`") }
    let request = PlushSnapshotRequest(
      filename: options.removeValue(forKey: "name")
        ?? "\(plush.info().id)\(outfitSuffix)-\(scene.id).png",
      plush: plush,
      scene: scene,
      props: props,
      width: width,
      height: height,
      timeOfDay: try number(&options, "time-of-day", 0.90),
      mood: mood,
      facingYaw: try number(&options, "yaw", 0.12),
      talk: try number(&options, "talk", 0.20),
      camOrbit: try number(&options, "orbit", 0),
      pose: pose
    )
    if let unknown = options.keys.sorted().first { throw usage("unknown flag --\(unknown)") }

    for url in try PlushSnapshotter.render([request], to: outDir) {
      print("Rendered: \(url.path)")
    }
  }

  private static func text(_ path: String) throws -> String {
    try String(contentsOfFile: path, encoding: .utf8)
  }

  private static func parseArguments(_ input: [String]) throws -> (URL, [String: String]) {
    var args = input
    let outDir: URL
    if let first = args.first, !first.hasPrefix("--") {
      outDir = URL(fileURLWithPath: first, isDirectory: true)
      args.removeFirst()
    } else {
      outDir = URL(fileURLWithPath: FileManager.default.currentDirectoryPath, isDirectory: true)
        .appendingPathComponent("snapshots", isDirectory: true)
    }
    var options: [String: String] = [:]
    while !args.isEmpty {
      let flag = args.removeFirst()
      guard flag.hasPrefix("--"), let value = args.first else {
        throw usage("expected `--flag value`, got `\(flag)`")
      }
      args.removeFirst()
      options[String(flag.dropFirst(2))] = value
    }
    return (outDir, options)
  }

  private static func loadPlush(_ options: inout [String: String]) throws -> (Plush, String) {
    guard let plushPath = options.removeValue(forKey: "plush") else {
      throw usage("--plush is required")
    }
    let plush = try Plush(json: text(plushPath))
    guard let outfitPath = options.removeValue(forKey: "outfit") else { return (plush, "") }
    let outfit = try text(outfitPath)
    let fields = try JSONSerialization.jsonObject(with: Data(outfit.utf8)) as? [String: Any]
    let id = fields?["id"] as? String ?? "outfit"
    return (try plush.wearing(outfitJson: outfit), "+\(id)")
  }

  private static func parseSize(_ options: inout [String: String]) throws -> (Int, Int) {
    guard let size = options.removeValue(forKey: "size") else { return (720, 900) }
    let parts = size.split(separator: "x").compactMap { Int($0) }
    guard parts.count == 2 else { throw usage("--size wants WxH, got `\(size)`") }
    return (parts[0], parts[1])
  }

  private static func loadPose(_ options: inout [String: String]) throws -> Pose {
    guard let poseName = options.removeValue(forKey: "pose") else { return standPose() }
    guard let libraryPath = options.removeValue(forKey: "poses") else {
      throw usage("--pose needs --poses <library.poses.json>")
    }
    let library = try poseLibrary(json: text(libraryPath))
    guard let named = library[poseName] else {
      throw usage(
        "unknown pose `\(poseName)`; one of: \(library.keys.sorted().joined(separator: ", "))")
    }
    return named
  }

  private static func number(_ options: inout [String: String], _ key: String, _ fallback: Float)
    throws -> Float
  {
    guard let raw = options.removeValue(forKey: key) else { return fallback }
    guard let value = Float(raw) else { throw usage("--\(key) wants a number, got `\(raw)`") }
    return value
  }

  private static func usage(_ problem: String) -> NSError {
    NSError(
      domain: "plush-snapshot", code: 64,
      userInfo: [
        NSLocalizedDescriptionKey:
          "\(problem)\nusage: plush-snapshot <outDir> --plush p.json [--outfit o.json] "
          + "--scene s.json [--props a.prop.json,b.prop.json] [--name f.png] [--size WxH] "
          + "[--poses lib.json --pose p] [--mood m] [--yaw r] [--orbit r] [--time-of-day t] [--talk t]"
      ])
  }
}
