import Foundation
import PlushCore

@main
internal struct PlushCompileCLI {
  internal static func main() throws {
    var options: [String: String] = [:]
    var args = Array(CommandLine.arguments.dropFirst())
    while args.count >= 2, args[0].hasPrefix("--") {
      options[String(args[0].dropFirst(2))] = args[1]
      args.removeFirst(2)
    }
    let target = options["target"] ?? "metal"
    guard args.isEmpty, let plushPath = options["plush"], let outPath = options["out"],
      ["wgsl", "metal"].contains(target)
    else {
      throw NSError(
        domain: "plush-compile", code: 64,
        userInfo: [
          NSLocalizedDescriptionKey:
            "usage: plush-compile --plush p.json [--outfit o.json] [--target wgsl|metal] --out Body.metal"
        ])
    }
    var plush = try Plush(json: String(contentsOfFile: plushPath, encoding: .utf8))
    if let outfitPath = options["outfit"] {
      plush = try plush.wearing(outfitJson: String(contentsOfFile: outfitPath, encoding: .utf8))
    }
    let shader = try plush.shader()
    let source = target == "wgsl" ? shader.wgsl : shader.msl
    try source.write(to: URL(fileURLWithPath: outPath), atomically: true, encoding: .utf8)
    print("Wrote \(outPath)")
  }
}
