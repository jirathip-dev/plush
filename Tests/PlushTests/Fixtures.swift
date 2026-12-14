import Foundation
import PlushCore

internal enum Fixtures {
  internal static let folder = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .appendingPathComponent("../../spec/fixtures")
    .standardizedFileURL

  internal static func text(_ name: String) throws -> String {
    try String(contentsOf: folder.appendingPathComponent(name), encoding: .utf8)
  }

  internal static func decode<T: Decodable>(_ type: T.Type, _ name: String) throws -> T {
    try JSONDecoder().decode(type, from: Data(contentsOf: folder.appendingPathComponent(name)))
  }

  internal static func plush() throws -> Plush {
    try Plush(json: text("neutral-plush.plush.json"))
  }

  internal static func dressed() throws -> Plush {
    try plush().wearing(outfitJson: text("neutral-outfit.outfit.json"))
  }

  internal static func prop(_ name: String) throws -> Prop {
    try Prop(json: text(name))
  }

  internal static func poses() throws -> [String: Pose] {
    try poseLibrary(json: text("neutral-poses.poses.json"))
  }
}
