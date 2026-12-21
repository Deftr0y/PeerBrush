// External test driver: read only this editor's rendered windows and send ordinary UI events.
import AppKit
import Vision

func run() throws -> Int32 {
    // Standalone command-line tools have no application event loop.
    // Connect AppKit to the window server without becoming active.
    let driver = NSApplication.shared
    driver.setActivationPolicy(.prohibited)
    let args = CommandLine.arguments
    guard args.count == 4, let pid = Int32(args[1]),
          let app = NSRunningApplication(processIdentifier: pid) else { return 4 }
    let recovery = args[2] == "recovery" && ["Cancel", "Open recovery workspace"].contains(args[3])
    let fixture = app.bundleIdentifier == "com.peerbrush.RecoveryDialogTest"
        && ProcessInfo.processInfo.environment["GITHUB_JOB"] == "native"
        && recovery
    guard fixture || app.bundleIdentifier == "com.peerbrush.PeerBrush" else { return 5 }
    if args[2] == "quit" { return app.terminate() ? 0 : 1 }
    guard recovery || ["click", "see"].contains(args[2]) else { return 1 }
    if recovery || args[2] == "click" {
        guard CGPreflightPostEventAccess() else { return 3 }
        if !app.isActive {
            guard app.activate(options: []) else { return 6 }
            Thread.sleep(forTimeInterval: 0.25)
        }
    }
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    var stage: Int32 = 7
    for row in windows where row[kCGWindowOwnerPID as String] as? Int32 == pid {
        guard let id = row[kCGWindowNumber as String] as? Int,
              let bounds = row[kCGWindowBounds as String] as? NSDictionary,
              let frame = CGRect(dictionaryRepresentation: bounds as CFDictionary), frame.width > 80 else { continue }
        stage = max(stage, 8)
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".png")
        defer { try? FileManager.default.removeItem(at: url) }
        let capture = Process()
        capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        capture.arguments = ["-x", "-o", "-l", String(id), url.path]
        try capture.run()
        capture.waitUntilExit()
        guard capture.terminationStatus == 0 else { continue }
        stage = 9
        let text = VNRecognizeTextRequest()
        text.recognitionLevel = .accurate
        try VNImageRequestHandler(url: url).perform([text])
        if recovery {
            // Use AppKit's standard alert shortcuts. Never send a system-wide
            // key or a mouse event to a potentially covered button.
            let labels = (text.results ?? []).compactMap { $0.topCandidates(1).first?.string.lowercased() }
            guard ["update recovery", "open recovery workspace", "cancel"].allSatisfy({ phrase in
                labels.contains(where: { $0.contains(phrase) })
            }) else { return 14 }
            let key: CGKeyCode = args[3] == "Cancel" ? 53 : 36
            for down in [true, false] {
                guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted",
                      !app.isTerminated, app.isActive,
                      NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { return 12 }
                guard let event = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: down) else { return 13 }
                event.flags = []
                event.postToPid(pid)
            }
            return 0
        }
        for observation in text.results ?? [] {
            guard let best = observation.topCandidates(1).first,
                  let range = best.string.range(of: args[3], options: [.caseInsensitive]) else { continue }
            if args[2] == "see" { return 0 }
            guard let match = try best.boundingBox(for: range) else { return 10 }
            let point = CGPoint(x: frame.minX + match.boundingBox.midX * frame.width,
                                y: frame.minY + (1 - match.boundingBox.midY) * frame.height)
            // Quartz uses a top-left origin, AppKit a bottom-left origin.
            // Check the normal app window and ask AppKit which window would
            // actually receive the press, including any interactive overlays.
            let screenPoint = NSPoint(x: point.x, y: CGDisplayBounds(CGMainDisplayID()).maxY - point.y)
            guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted",
                  let front = windows.first(where: { row in
                      guard let rect = row[kCGWindowBounds as String] as? NSDictionary,
                            let frame = CGRect(dictionaryRepresentation: rect as CFDictionary),
                            row[kCGWindowLayer as String] as? Int == 0 else { return false }
                      return frame.contains(point)
                  }), front[kCGWindowNumber as String] as? Int == id else { return 11 }
            for kind in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
                guard !app.isTerminated, NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { return 12 }
                if kind != .leftMouseUp {
                    let hit = NSWindow.windowNumber(at: screenPoint, belowWindowWithWindowNumber: 0)
                    if hit <= 0 { return 16 }
                    if hit != id {
                        guard let other = windows.first(where: { $0[kCGWindowNumber as String] as? Int == hit })
                        else { return 17 }
                        if other[kCGWindowOwnerPID as String] as? Int32 == pid { return 18 }
                        if let level = other[kCGWindowLayer as String] as? Int, level > 0 { return 19 }
                        return 15
                    }
                }
                guard let event = CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: point,
                                          mouseButton: .left) else { return 13 }
                event.post(tap: .cghidEventTap)
                Thread.sleep(forTimeInterval: 0.08)
            }
            return 0
        }
    }
    return stage
}
do { exit(try run()) } catch { exit(2) }
