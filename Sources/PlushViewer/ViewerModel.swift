import Foundation
import PlushCore
import PlushMetal

/// The viewer's choices: a cast folder, one of its characters, one version of it, and a pose.
@MainActor
public final class ViewerModel: ObservableObject {
  @Published public private(set) var cast: CastCheckout?
  @Published public private(set) var characters: [String] = []
  @Published public private(set) var character: String?
  @Published public private(set) var versions: [RecipeVersion] = []
  @Published public private(set) var version: RecipeVersion?
  @Published public private(set) var stage: PlushStageState?
  @Published public private(set) var problem: String?
  @Published public private(set) var poseNames: [String] = []
  @Published public var pose: String? {
    didSet { holdPose() }
  }

  private var poses: [String: Pose] = [:]
  private static let moods: [Mood] = [.cozy, .happy, .curious, .sleepy, .surprised]
  private static let studio = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .appendingPathComponent("../../spec/fixtures")
    .standardizedFileURL

  public init() {}

  /// Opens a cast checkout and lists its characters and poses.
  public func open(_ folder: URL) {
    let cast = CastCheckout(folder: folder)
    reset()
    do {
      characters = try cast.characters()
      poses = try cast.poseLibraries().reduce(into: [:]) { all, path in
        all.merge(try poseLibrary(json: cast.text(path))) { _, new in new }
      }
      poseNames = poses.keys.sorted()
      self.cast = cast
    } catch {
      problem = "\(error)"
    }
  }

  /// Lists the versions of `path`, newest first, and draws the newest.
  public func pick(character path: String) {
    guard let cast else { return }
    character = path
    do {
      versions = try cast.versions(of: path)
    } catch {
      versions = []
      problem = "\(error)"
      return
    }
    if let newest = versions.first { pick(version: newest) }
  }

  /// Draws `version` of the picked character on the same stage, or shows why its recipe does not load.
  public func pick(version: RecipeVersion) {
    guard let cast, let character else { return }
    self.version = version
    do {
      let plush = try Plush(json: cast.recipe(character, at: version))
      if let stage {
        stage.plush = plush
      } else {
        stage = try Self.stage(for: plush)
        holdPose()
      }
      problem = nil
    } catch {
      problem = "\(error)"
    }
  }

  private func reset() {
    cast = nil
    characters = []
    character = nil
    versions = []
    version = nil
    poses = [:]
    poseNames = []
    pose = nil
    problem = nil
  }

  private func holdPose() {
    guard let stage else { return }
    stage.poses = poses
    stage.isWandering = pose == nil
    stage.moodPoses =
      pose.map { name in Dictionary(uniqueKeysWithValues: Self.moods.map { ($0, name) }) } ?? [:]
  }

  private static func stage(for plush: Plush) throws -> PlushStageState {
    let text = { (name: String) in
      try String(contentsOf: studio.appendingPathComponent(name), encoding: .utf8)
    }
    return try PlushStageState(
      plush: plush, scene: scene(json: text("neutral-scene.scene.json")),
      props: [Prop(json: text("studio.prop.json"))], isWandering: true)
  }
}
