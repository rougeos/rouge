// macpointer: a window's frame on screen, and real pointer and keyboard input through the system
// (CGEvent, HID tap), for mac_window.py. macOS only; screen points from the main display's
// top-left.
//   macpointer win PID              the process's first on-screen window: X Y WIDTH HEIGHT
//   macpointer watch PID MS         waits up to MS for the process's first on-screen window, looking
//                                   every 2 ms, and prints when it was seen (wall-clock ms) and
//                                   its frame: MS X Y WIDTH HEIGHT (first_content_mac.py)
//   macpointer top X Y              the pid owning the frontmost window at X Y
//   macpointer windows [PID]        the windows on screen, front to back, a line each: PID LAYER X Y
//                                   WIDTH HEIGHT ALPHA OWNER; with PID, also that process's windows
//                                   that are off screen, marked "off" (what a check saw when `top`
//                                   found nothing)
//   macpointer own PID              the process's windows on screen, front to back, a line each:
//                                   LAYER X Y WIDTH HEIGHT (a menu the system shows is one of
//                                   them, above layer 0)
//   macpointer move X Y             the pointer to X Y
//   macpointer click X Y [COUNT]    COUNT presses in a row (2: a double press)
//   macpointer rclick X Y           a secondary press (right-click) at X Y
//   macpointer drag X0 Y0 X1 Y1     press, move in steps, release
//   macpointer down N X Y           button N goes down at X Y and stays down (0 the left one, 3
//                                   back, 4 forward); `up N X Y` lets it go
//   macpointer dragto X Y           the pointer to X Y with the left button held (after `down 0`)
//   macpointer type TEXT            types TEXT
//   macpointer typeat GAP TEXT      types TEXT a character every GAP ms, printing when each key
//                                   went down (wall-clock ms) on a line of its own (key_delay_mac.py)
//   macpointer front                the pid of the frontmost application
//   macpointer activate PID         makes the process the active application, all its windows
//                                   in front; prints whether the system took it
//   macpointer quit PID             asks the process to quit, as its Dock item does, once the system
//                                   counts it as launched; prints whether the request was sent
//                                   (window_controls_mac.py)
//   macpointer key CODE             a key by its virtual key code (no modifiers: a modifier posted
//                                   to the HID state can stay down for the whole session)
//   macpointer cmdkey CODE          the key with Command held, as a flag of the key's own events,
//                                   as for Command-W, then Command let go. Prints the modifiers a
//                                   press made then would carry, before and after that (hex)
//   macpointer heldkey MODS CODE    the key with Control or Shift held (MODS: control, shift or
//                                   control+shift), as flags of the key's own events, then let go
import AppKit

let a = Array(CommandLine.arguments.dropFirst())
let src = CGEventSource(stateID: .hidSystemState)
func post(_ e: CGEvent?) { e?.post(tap: .cghidEventTap) }
func mouse(_ type: CGEventType, _ p: CGPoint, clicks: Int64 = 1, button: CGMouseButton = .left) {
    let e = CGEvent(mouseEventSource: src, mouseType: type, mouseCursorPosition: p, mouseButton: button)
    e?.setIntegerValueField(.mouseEventClickState, value: clicks)
    // Else it has the modifiers the system takes for held, a posted key's among them.
    e?.flags = []
    post(e)
}
// Lets the button go, and sees to it that the system has it. A posted release is now and then lost
// (macOS 27 on a hosted runner, T1497): the system then takes the button for held, and the app
// rightly for a press not let go, so a menu stays without the focus. One not seen in 100 ms is
// posted again.
func release(_ type: CGEventType, _ p: CGPoint, clicks: Int64 = 1, button: CGMouseButton = .left) {
    for again in 0..<10 {
        mouse(type, p, clicks: clicks, button: button)
        for _ in 0..<20 {
            if !CGEventSource.buttonState(.combinedSessionState, button: button) { return }
            usleep(5_000)
        }
        FileHandle.standardError.write("macpointer: the release at \(p.x) \(p.y) was lost, posting it again (\(again + 1))\n".data(using: .utf8)!)
    }
    FileHandle.standardError.write("macpointer: the system never took the release\n".data(using: .utf8)!)
    exit(1)
}
func num(_ i: Int) -> Double { Double(a[i])! }

switch a.first ?? "" {
case "win":
    let pid = Int32(a[1])!
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
        if let b = w[kCGWindowBounds as String] as? [String: Any] {
            print("\(b["X"]!) \(b["Y"]!) \(b["Width"]!) \(b["Height"]!)")
            exit(0)
        }
    }
    exit(1)
case "watch":
    let pid = Int32(a[1])!
    let until = Date().addingTimeInterval(num(2) / 1000)
    while Date() < until {
        let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
        for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
            if let b = w[kCGWindowBounds as String] as? [String: Any] {
                print("\(Date().timeIntervalSince1970 * 1000) \(b["X"]!) \(b["Y"]!) \(b["Width"]!) \(b["Height"]!)")
                exit(0)
            }
        }
        usleep(2000)
    }
    exit(1)
case "top":
    let p = CGPoint(x: num(1), y: num(2))
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    for w in list where (w[kCGWindowLayer as String] as? Int) == 0 {
        if let b = w[kCGWindowBounds as String] as? [String: Any],
           let r = CGRect(dictionaryRepresentation: b as CFDictionary), r.contains(p) {
            print(w[kCGWindowOwnerPID as String] as? Int32 ?? 0)
            exit(0)
        }
    }
    exit(1)
case "windows":
    func line(_ w: [String: Any], _ mark: String) -> String {
        let b: [String: Any] = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
        var parts: [String] = []
        parts.append(String(w[kCGWindowOwnerPID as String] as? Int32 ?? 0))
        parts.append(String(w[kCGWindowLayer as String] as? Int ?? -1))
        for k in ["X", "Y", "Width", "Height"] {
            parts.append(String(describing: b[k] ?? "?"))
        }
        parts.append(String(w[kCGWindowAlpha as String] as? Double ?? -1))
        parts.append(w[kCGWindowOwnerName as String] as? String ?? "?")
        return mark + parts.joined(separator: " ")
    }
    let on = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    for w in on { print(line(w, "")) }
    if a.count > 1, let pid = Int32(a[1]) {
        let all = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]]
        for w in all where (w[kCGWindowOwnerPID as String] as? Int32) == pid && (w[kCGWindowIsOnscreen as String] as? Bool) != true {
            print(line(w, "off "))
        }
    }
case "own":
    let pid = Int32(a[1])!
    let on = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    for w in on where (w[kCGWindowOwnerPID as String] as? Int32) == pid {
        let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
        let layer = w[kCGWindowLayer as String] as? Int ?? 0
        print(layer, b["X"] ?? 0, b["Y"] ?? 0, b["Width"] ?? 0, b["Height"] ?? 0)
    }
case "move":
    mouse(.mouseMoved, CGPoint(x: num(1), y: num(2)))
case "click":
    let p = CGPoint(x: num(1), y: num(2))
    let count = a.count > 3 ? Int(a[3])! : 1
    mouse(.mouseMoved, p)
    usleep(80_000)
    for i in 1...count {
        mouse(.leftMouseDown, p, clicks: Int64(i))
        usleep(30_000)
        release(.leftMouseUp, p, clicks: Int64(i))
        usleep(60_000)
    }
case "quit":
    // The system sends no request before it counts the app as launched: at the app's first frame on
    // macOS 15, up to 0.75 s after it on macOS 27 (T1034). Five seconds at most.
    let app = NSRunningApplication(processIdentifier: Int32(a[1])!)
    for _ in 0..<250 where app?.isFinishedLaunching == false {
        RunLoop.current.run(until: Date().addingTimeInterval(0.02))
    }
    print(app?.terminate() ?? false)
case "rclick":
    let p = CGPoint(x: num(1), y: num(2))
    mouse(.mouseMoved, p)
    usleep(80_000)
    mouse(.rightMouseDown, p, button: .right)
    usleep(30_000)
    release(.rightMouseUp, p, button: .right)
    usleep(60_000)
case "down", "up":
    let n = Int64(a[1])!, isDown = a[0] == "down"
    let type: CGEventType = n == 0 ? (isDown ? .leftMouseDown : .leftMouseUp) : (isDown ? .otherMouseDown : .otherMouseUp)
    let e = CGEvent(mouseEventSource: src, mouseType: type, mouseCursorPosition: CGPoint(x: num(2), y: num(3)), mouseButton: n == 0 ? .left : .center)
    e?.setIntegerValueField(.mouseEventButtonNumber, value: n)
    e?.setIntegerValueField(.mouseEventClickState, value: 1)
    e?.flags = []
    post(e)
    usleep(30_000)
case "dragto":
    mouse(.leftMouseDragged, CGPoint(x: num(1), y: num(2)))
    usleep(16_000)
case "drag":
    let p0 = CGPoint(x: num(1), y: num(2)), p1 = CGPoint(x: num(3), y: num(4))
    mouse(.mouseMoved, p0)
    usleep(100_000)
    mouse(.leftMouseDown, p0)
    usleep(100_000)
    let steps = 30
    for i in 1...steps {
        let t = Double(i) / Double(steps)
        mouse(.leftMouseDragged, CGPoint(x: p0.x + (p1.x - p0.x) * t, y: p0.y + (p1.y - p0.y) * t))
        usleep(16_000)
    }
    usleep(150_000)
    mouse(.leftMouseUp, p1)
case "type":
    for ch in a[1].utf16 {
        for down in [true, false] {
            let e = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: down)
            var c = ch
            e?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c)
            post(e)
            usleep(20_000)
        }
    }
case "typeat":
    let gap = UInt32(num(1) * 1000)
    for ch in a[2].utf16 {
        print(String(format: "%.3f", Date().timeIntervalSince1970 * 1000))
        for down in [true, false] {
            let e = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: down)
            var c = ch
            e?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c)
            post(e)
        }
        usleep(gap)
    }
case "front":
    print(NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0)
case "key":
    let code = CGKeyCode(a[1])!
    for down in [true, false] {
        let e = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down)
        e?.flags = []
        post(e)
        usleep(30_000)
    }
case "cmdkey":
    let code = CGKeyCode(a[1])!
    for down in [true, false] {
        let e = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down)
        e?.flags = .maskCommand
        post(e)
        usleep(30_000)
    }
    let held = { String(CGEvent(mouseEventSource: src, mouseType: .leftMouseDown, mouseCursorPosition: .zero, mouseButton: .left)?.flags.rawValue ?? 0, radix: 16) }
    let before = held()
    let release = CGEvent(keyboardEventSource: src, virtualKey: 55, keyDown: false)  // Command
    release?.flags = []
    post(release)
    usleep(30_000)
    print(before, held())
case "heldkey":
    let code = CGKeyCode(a[2])!
    var flags: CGEventFlags = []
    var mods: [CGKeyCode] = []
    if a[1].contains("control") { flags.insert(.maskControl); mods.append(59) }
    if a[1].contains("shift") { flags.insert(.maskShift); mods.append(56) }
    for down in [true, false] {
        let e = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down)
        e?.flags = flags
        post(e)
        usleep(30_000)
    }
    // Else the session takes them for held from here on, as with cmdkey.
    for mod in mods {
        let release = CGEvent(keyboardEventSource: src, virtualKey: mod, keyDown: false)
        release?.flags = []
        post(release)
    }
    usleep(30_000)
default:
    print("usage: macpointer win PID | watch PID MS | top X Y | windows [PID] | move X Y | click X Y [COUNT] | rclick X Y | drag X0 Y0 X1 Y1 | type TEXT | typeat GAP TEXT | front | activate PID | quit PID | key CODE | cmdkey CODE | heldkey MODS CODE")
    exit(2)
}
