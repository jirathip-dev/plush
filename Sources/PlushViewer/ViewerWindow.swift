import AppKit
import PlushMetal
import SwiftUI

/// The viewer's window: characters and versions on the left, the live stage or the load error on the right.
public struct ViewerWindow: View {
  @StateObject private var model = ViewerModel()

  public init() {}

  public var body: some View {
    NavigationSplitView {
      List {
        Section("Characters") {
          ForEach(model.characters, id: \.self) { path in
            Button(path) { model.pick(character: path) }
              .fontWeight(path == model.character ? .bold : .regular)
          }
        }
        Section("Versions") {
          ForEach(model.versions) { version in
            Button(version.label) { model.pick(version: version) }
              .fontWeight(version == model.version ? .bold : .regular)
          }
        }
      }
      .buttonStyle(.plain)
      .toolbar {
        Button("Open Cast…", action: chooseCast)
      }
    } detail: {
      if let problem = model.problem {
        Text(problem).foregroundStyle(.red).textSelection(.enabled).padding()
      } else if let stage = model.stage, model.version != nil {
        PlushStageView(state: stage)
          .toolbar {
            Picker("Pose", selection: $model.pose) {
              Text("Wander").tag(String?.none)
              ForEach(model.poseNames, id: \.self) { Text($0).tag(String?.some($0)) }
            }
          }
      } else {
        Text(model.cast == nil ? "Open a cast checkout." : "Pick a character.")
          .foregroundStyle(.secondary)
      }
    }
  }

  private func chooseCast() {
    let panel = NSOpenPanel()
    panel.canChooseFiles = false
    panel.canChooseDirectories = true
    if panel.runModal() == .OK, let folder = panel.url { model.open(folder) }
  }
}
