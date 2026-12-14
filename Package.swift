// swift-tools-version: 6.0
import Foundation
import PackageDescription

let packageDir = URL(fileURLWithPath: #filePath)
  .deletingLastPathComponent()
  .standardizedFileURL.path
let isRootPackage =
  URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
  .standardizedFileURL.path == packageDir

let strict: [SwiftSetting] =
  (ProcessInfo.processInfo.environment["GATEKEEPER_STRICT"] == "1" && isRootPackage)
  ? [.unsafeFlags(["-warnings-as-errors"])]
  : []

let package = Package(
  name: "plush",
  platforms: [
    .macOS(.v15),
    .iOS(.v18),
  ],
  products: [
    .library(name: "PlushCore", targets: ["PlushCore"]),
    .library(name: "PlushRig", targets: ["PlushRig"]),
    .library(name: "PlushMetal", targets: ["PlushMetal"]),
    .executable(name: "plush-compile", targets: ["PlushCompileCLI"]),
    .executable(name: "plush-snapshot", targets: ["PlushSnapshotCLI"]),
    .executable(name: "plush-viewer", targets: ["PlushViewerApp"]),
  ],
  targets: [
    .binaryTarget(name: "PlushCoreFFI", path: "PlushCoreFFI.xcframework"),
    .target(name: "PlushCore", dependencies: ["PlushCoreFFI"], swiftSettings: strict),
    .target(name: "PlushRig", dependencies: ["PlushCore"], swiftSettings: strict),
    .target(name: "PlushMetal", dependencies: ["PlushCore", "PlushRig"], swiftSettings: strict),
    .executableTarget(name: "PlushCompileCLI", dependencies: ["PlushCore"], swiftSettings: strict),
    .executableTarget(
      name: "PlushSnapshotCLI", dependencies: ["PlushCore", "PlushMetal"], swiftSettings: strict),
    .target(name: "PlushViewer", dependencies: ["PlushCore", "PlushMetal"], swiftSettings: strict),
    .executableTarget(name: "PlushViewerApp", dependencies: ["PlushViewer"], swiftSettings: strict),
    .testTarget(
      name: "PlushTests", dependencies: ["PlushCore", "PlushRig", "PlushMetal", "PlushViewer"],
      swiftSettings: strict),
  ]
)
