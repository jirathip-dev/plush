import Foundation

/// One commit that changed a character's recipe, with the tags that point at it.
public struct RecipeVersion: Hashable, Sendable, Identifiable {
  public let commit: String
  public let date: String
  public let subject: String
  public let tags: [String]

  public var id: String { commit }

  public var label: String {
    let name = tags.isEmpty ? String(commit.prefix(8)) : tags.joined(separator: ", ")
    return "\(name)  \(date)  \(subject)"
  }
}

/// A cast repository the user picked: its recipes are read through git, never copied.
public struct CastCheckout: Sendable {
  public let folder: URL

  public init(folder: URL) {
    self.folder = folder
  }

  /// The tracked `.plush.json` files, as repository paths.
  public func characters() throws -> [String] {
    try lines(git("ls-files", "--", "*.plush.json"))
  }

  /// The commits that changed `path`, newest first.
  public func versions(of path: String) throws -> [RecipeVersion] {
    try lines(
      git(
        "log", "--format=%H%x1f%cs%x1f%s%x1f%D", "--decorate-refs=refs/tags/", "--", path)
    ).map { line in
      let field = line.components(separatedBy: "\u{1f}")
      let tags = field[3].components(separatedBy: ", ").filter { $0.hasPrefix("tag: ") }
        .map { String($0.dropFirst(5)) }
      return RecipeVersion(commit: field[0], date: field[1], subject: field[2], tags: tags)
    }
  }

  /// The recipe text of `path` as `version` left it.
  public func recipe(_ path: String, at version: RecipeVersion) throws -> String {
    try git("show", "\(version.commit):\(path)")
  }

  /// The tracked `.poses.json` files, as repository paths.
  public func poseLibraries() throws -> [String] {
    try lines(git("ls-files", "--", "*.poses.json"))
  }

  public func text(_ path: String) throws -> String {
    try String(contentsOf: folder.appendingPathComponent(path), encoding: .utf8)
  }

  private func lines(_ text: String) -> [String] {
    text.split(separator: "\n").map(String.init)
  }

  private func git(_ args: String...) throws -> String {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/git")
    process.arguments = ["-C", folder.path] + args
    let out = Pipe()
    let err = Pipe()
    process.standardOutput = out
    process.standardError = err
    try process.run()
    let said = out.fileHandleForReading.readDataToEndOfFile()
    let complaint = err.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else {
      throw CastError.git(String(decoding: complaint, as: UTF8.self))
    }
    return String(decoding: said, as: UTF8.self)
  }
}

/// Why a cast folder could not be read.
public enum CastError: Error, CustomStringConvertible {
  case git(String)

  public var description: String {
    switch self {
    case .git(let said): "git: \(said.trimmingCharacters(in: .whitespacesAndNewlines))"
    }
  }
}
