import AppKit
import PlushViewer
import SwiftUI

internal struct PlushViewerApp: App {
  var body: some Scene {
    WindowGroup("Plush Viewer") { ViewerWindow() }
  }
}

NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.activate()
PlushViewerApp.main()
