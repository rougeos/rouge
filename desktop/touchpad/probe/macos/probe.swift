// The touchpad probe on macOS (T478, D222): a window that writes what AppKit gives it from the
// trackpad and the mouse, in the probe log (desktop/touchpad/docs/probe-log.md), through public
// interfaces only: NSEvent's scroll phases and momentum, magnify and rotate, swipes, mouse moves
// and clicks, and NSTouch's touches (an indirect touch device's normalized positions and its size).
// It writes nothing about the machine: no model, no device name, only what the events carry.
//
//   swiftc -O probe.swift -o touchpad-probe
//   ./touchpad-probe OUT.jsonl [--seconds S]
//
// Each event is one JSON line: `t` its own time (NSEvent.timestamp, the uptime clock), `arr`
// when the window took it, both in microseconds. The window shows the counts and the last line.
// What it measures on a real Mac stays untracked until the owner has answered Q214.
import AppKit

setvbuf(stdout, nil, _IOLBF, 0)
let argv = Array(CommandLine.arguments.dropFirst())
func fail(_ text: String, _ code: Int32) -> Never {
    FileHandle.standardError.write((text + "\n").data(using: .utf8)!)
    exit(code)
}
let outPath: String = {
    guard let p = argv.first, !p.hasPrefix("--") else { fail("usage: touchpad-probe OUT.jsonl [--seconds S]", 2) }
    return p
}()
let seconds: Double? = argv.firstIndex(of: "--seconds").flatMap { i in i + 1 < argv.count ? Double(argv[i + 1]) : nil }
let out: FileHandle = {
    guard FileManager.default.createFile(atPath: outPath, contents: nil), let h = FileHandle(forWritingAtPath: outPath) else {
        fail("cannot write \(outPath)", 1)
    }
    return h
}()

func us(_ s: TimeInterval) -> Int64 { Int64((s * 1_000_000).rounded()) }

func write(_ obj: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: obj, options: [.sortedKeys]) else { return }
    out.write(data)
    out.write("\n".data(using: .utf8)!)
}

write(["k": "probe", "v": 1, "writer": "probe.swift", "level": "protocol", "clock": "uptime", "times": "us"])

func phase(_ p: NSEvent.Phase) -> String {
    if p.contains(.mayBegin) { return "may_begin" }
    if p.contains(.began) { return "begin" }
    if p.contains(.changed) { return "change" }
    if p.contains(.stationary) { return "change" }
    if p.contains(.ended) { return "end" }
    if p.contains(.cancelled) { return "cancel" }
    return "none"
}

func momentum(_ p: NSEvent.Phase) -> String {
    if p.contains(.began) { return "begin" }
    if p.contains(.changed) { return "change" }
    if p.contains(.ended) || p.contains(.cancelled) { return "end" }
    return "none"
}

final class ProbeView: NSView {
    var counts: [String: Int] = [:]
    var last = ""
    // A pinch's scale and angle since its begin.
    var scale = 1.0
    var angle = 0.0
    // Each touch's id, by its identity, for this run.
    var ids: [NSObject: Int] = [:]
    var nextId = 0

    override var acceptsFirstResponder: Bool { true }
    override var isFlipped: Bool { true }

    override init(frame: NSRect) {
        super.init(frame: frame)
        allowedTouchTypes = [.indirect]
        wantsRestingTouches = true
    }

    required init?(coder: NSCoder) { fatalError() }

    func log(_ kind: String, _ e: NSEvent, _ fields: [String: Any]) {
        var line = fields
        line["k"] = kind
        line["t"] = us(e.timestamp)
        line["arr"] = us(ProcessInfo.processInfo.systemUptime)
        write(line)
        counts[kind, default: 0] += 1
        last = "\(kind) \(fields.sorted { $0.key < $1.key }.map { "\($0.key)=\($0.value)" }.joined(separator: " "))"
        needsDisplay = true
    }

    override func scrollWheel(with e: NSEvent) {
        var f: [String: Any] = [
            "unit": e.hasPreciseScrollingDeltas ? "pt" : "line",
            "source": e.hasPreciseScrollingDeltas ? "finger" : "wheel",
            "phase": phase(e.phase),
            "momentum": momentum(e.momentumPhase),
        ]
        if e.scrollingDeltaX != 0 { f["dx"] = Double(e.scrollingDeltaX) }
        if e.scrollingDeltaY != 0 { f["dy"] = Double(e.scrollingDeltaY) }
        log("scroll", e, f)
    }

    override func magnify(with e: NSEvent) {
        if e.phase.contains(.began) { scale = 1; angle = 0 }
        scale *= 1 + Double(e.magnification)
        log("pinch", e, ["phase": phase(e.phase), "scale": scale, "angle": angle, "dx": 0, "dy": 0, "fingers": 2])
    }

    override func rotate(with e: NSEvent) {
        if e.phase.contains(.began) { scale = 1; angle = 0 }
        angle += Double(e.rotation)
        log("pinch", e, ["phase": phase(e.phase), "scale": scale, "angle": angle, "dx": 0, "dy": 0, "fingers": 2])
    }

    override func swipe(with e: NSEvent) {
        log("swipe", e, ["phase": "end", "dx": Double(e.deltaX), "dy": Double(e.deltaY), "fingers": 3])
    }

    func move(_ e: NSEvent) {
        let p = convert(e.locationInWindow, from: nil)
        log("move", e, ["x": Double(p.x), "y": Double(p.y)])
    }

    override func mouseMoved(with e: NSEvent) { move(e) }
    override func mouseDragged(with e: NSEvent) { move(e) }
    override func rightMouseDragged(with e: NSEvent) { move(e) }
    override func mouseDown(with e: NSEvent) { log("button", e, ["button": 272, "state": "press"]) }
    override func mouseUp(with e: NSEvent) { log("button", e, ["button": 272, "state": "release"]) }
    override func rightMouseDown(with e: NSEvent) { log("button", e, ["button": 273, "state": "press"]) }
    override func rightMouseUp(with e: NSEvent) { log("button", e, ["button": 273, "state": "release"]) }
    override func otherMouseDown(with e: NSEvent) { log("button", e, ["button": 274, "state": "press"]) }
    override func otherMouseUp(with e: NSEvent) { log("button", e, ["button": 274, "state": "release"]) }

    // The pad's touches. Its documentation gives the device's size in points (1/72 inch), so
    // millimeters are 25.4 / 72 of them: to be checked against a ruler before any measurement
    // leans on it. The position is normalized, from the bottom-left, and written from the top-left.
    func touches(_ e: NSEvent, _ which: NSTouch.Phase, _ name: String) {
        for touch in e.touches(matching: which, in: self) {
            let key = touch.identity as! NSObject
            let id: Int
            if let known = ids[key] { id = known } else { id = nextId; nextId += 1; ids[key] = id }
            let size = touch.deviceSize
            let mm = 25.4 / 72
            log("touch", e, [
                "id": id, "phase": touch.isResting ? "rest" : name,
                "x_mm": Double(touch.normalizedPosition.x * size.width) * mm,
                "y_mm": Double((1 - touch.normalizedPosition.y) * size.height) * mm,
            ])
            if which == .ended || which == .cancelled { ids[key] = nil }
        }
    }

    override func touchesBegan(with e: NSEvent) { touches(e, .began, "begin") }
    override func touchesMoved(with e: NSEvent) { touches(e, .moved, "move") }
    override func touchesEnded(with e: NSEvent) { touches(e, .ended, "end") }
    override func touchesCancelled(with e: NSEvent) { touches(e, .cancelled, "cancel") }

    override func keyDown(with e: NSEvent) {
        if e.keyCode == 53 { NSApp.terminate(nil) } // Escape
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
        let text = """
        Touchpad probe: scroll, pinch, move, tap or click here. Escape ends it.
        Writing to \(outPath)

        \(counts.sorted { $0.key < $1.key }.map { "\($0.key): \($0.value)" }.joined(separator: "   "))

        \(last)
        """
        (text as NSString).draw(at: NSPoint(x: 20, y: 20), withAttributes: [
            .font: NSFont.monospacedSystemFont(ofSize: 13, weight: .regular),
            .foregroundColor: NSColor.labelColor,
        ])
    }
}

final class Delegate: NSObject, NSApplicationDelegate {
    var window: NSWindow!

    func applicationDidFinishLaunching(_ n: Notification) {
        window = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 900, height: 600),
                          styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
        window.title = "Touchpad probe"
        let view = ProbeView(frame: window.contentLayoutRect)
        window.contentView = view
        window.acceptsMouseMovedEvents = true
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(view)
        NSApp.activate(ignoringOtherApps: true)
        let frame = window.frame
        print("{\"ready\":true,\"x\":\(Int(frame.minX)),\"y\":\(Int(frame.minY)),\"w\":\(Int(frame.width)),\"h\":\(Int(frame.height))}")
        if let s = seconds {
            DispatchQueue.main.asyncAfter(deadline: .now() + s) { NSApp.terminate(nil) }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ app: NSApplication) -> Bool { true }

    func applicationWillTerminate(_ n: Notification) { try? out.close() }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let delegate = Delegate()
app.delegate = delegate
app.run()
