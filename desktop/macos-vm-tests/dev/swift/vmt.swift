// vmt: the test driver used in the macOS test VM. Sends real input through the system, reads and
// operates the accessibility tree from outside the app (the way VoiceOver does), lists the
// windows of one process (for capturing exactly that window), and traces scrolling.
//
//   vmt windows PID|NAME            on-screen windows of a process: id, layer, bounds, title
//   vmt activate PID                bring the app to the front
//   vmt keys SPEC...                key presses: "tab", "shift+tab", "cmd+a", "ctrl+opt+right",
//                                   "text:Hello" (typed with real key codes), "sleep:300", "hold:e:900"
//   vmt click X Y [right|double]    mouse click at global top-left coordinates
//   vmt find PID QUERY              elements whose id/title/desc/value contains QUERY (path, role, frame)
//   vmt get PID ID ATTR             read an attribute of the element with that AXIdentifier (or "#title")
//   vmt act PID ID ACTION           perform an action (AXPress, AXIncrement, AXScrollToVisible...)
//   vmt set PID ID ATTR VALUE       set an attribute: VALUE as "s:text", "n:42", "b:1", "r:loc,len"
//   vmt param PID ID PARAM ARG      parameterised attribute: ARG "r:loc,len" or "n:index" or "p:x,y"
//   vmt focused PID                 the focused element (role, id, title, value, selection)
//   vmt observe PID SECONDS         log AX notifications from the app (focus, value, selection...)
//   vmt scrolltrace PID GESTURE X Y SECONDS OUT.json   post a scroll gesture at X,Y and sample the
//                                   list's offset through accessibility (rows "Row N")
//   vmt scroll GESTURE X Y          post a scroll gesture only
//   vmt texts PID [MAXDEPTH]        every AXStaticText/AXTextField value under the app's windows
import AppKit
import ApplicationServices
import Foundation
import Vision
import Carbon

setvbuf(stdout, nil, _IOLBF, 0)
let args = Array(CommandLine.arguments.dropFirst())
func die(_ s: String) -> Never { FileHandle.standardError.write((s + "\n").data(using: .utf8)!); exit(2) }
func now() -> Double { Date().timeIntervalSince1970 }
func msleep(_ ms: Double) { usleep(useconds_t(max(0, ms) * 1000)) }

// MARK: - accessibility helpers
func attr(_ e: AXUIElement, _ n: String) -> AnyObject? {
    var v: AnyObject?; return AXUIElementCopyAttributeValue(e, n as CFString, &v) == .success ? v : nil
}
func str(_ e: AXUIElement, _ n: String) -> String { (attr(e, n) as? String) ?? "" }
func kids(_ e: AXUIElement) -> [AXUIElement] { (attr(e, "AXChildren") as? [AXUIElement]) ?? [] }
func frame(_ e: AXUIElement) -> CGRect? {
    guard let p = attr(e, "AXPosition"), let s = attr(e, "AXSize") else { return nil }
    var pt = CGPoint.zero, sz = CGSize.zero
    AXValueGetValue(p as! AXValue, .cgPoint, &pt); AXValueGetValue(s as! AXValue, .cgSize, &sz)
    return CGRect(origin: pt, size: sz)
}
func position(_ e: AXUIElement) -> CGPoint? {
    guard let p = attr(e, "AXPosition") else { return nil }
    var pt = CGPoint.zero; AXValueGetValue(p as! AXValue, .cgPoint, &pt); return pt
}
func desc(_ v: AnyObject?) -> String {
    guard let v = v else { return "nil" }
    if let s = v as? String { return "\"\(s.count > 200 ? String(s.prefix(200)) + "…" : s)\"" }
    if let n = v as? NSNumber { return n.stringValue }
    if CFGetTypeID(v) == AXValueGetTypeID() {
        let ax = v as! AXValue
        switch AXValueGetType(ax) {
        case .cgPoint: var p = CGPoint.zero; AXValueGetValue(ax, .cgPoint, &p); return "point(\(p.x),\(p.y))"
        case .cgSize: var s = CGSize.zero; AXValueGetValue(ax, .cgSize, &s); return "size(\(s.width),\(s.height))"
        case .cgRect: var r = CGRect.zero; AXValueGetValue(ax, .cgRect, &r); return "rect(\(r.origin.x),\(r.origin.y),\(r.width),\(r.height))"
        case .cfRange: var r = CFRange(); AXValueGetValue(ax, .cfRange, &r); return "range(\(r.location),\(r.length))"
        default: return "axvalue"
        }
    }
    if let a = v as? NSAttributedString { return "attributed(\"\(a.string.prefix(120))\")" }
    if let a = v as? [AnyObject] { return "array(\(a.count))" }
    if CFGetTypeID(v) == AXUIElementGetTypeID() { let e = v as! AXUIElement; return "element(\(str(e, "AXRole")) id=\(str(e, "AXIdentifier")) title=\(str(e, "AXTitle")) desc=\(str(e, "AXDescription")))" }
    return String(describing: v)
}
func appEl(_ pid: pid_t) -> AXUIElement { let a = AXUIElementCreateApplication(pid); AXUIElementSetMessagingTimeout(a, 5); return a }
func roots(_ app: AXUIElement) -> [AXUIElement] {
    var w = (attr(app, "AXWindows") as? [AXUIElement]) ?? []
    if w.isEmpty { w = kids(app).filter { str($0, "AXRole") == "AXWindow" } }
    return w
}
func label(_ e: AXUIElement) -> String {
    let parts = [str(e, "AXTitle"), str(e, "AXDescription"), (attr(e, "AXValue") as? String) ?? ""]
    return parts.filter { !$0.isEmpty }.joined(separator: " | ")
}
// Walks windows depth first; visit returns false to stop.
func walk(_ e: AXUIElement, _ path: String, _ depth: Int, _ maxDepth: Int, _ visit: (AXUIElement, String, Int) -> Bool) -> Bool {
    if !visit(e, path, depth) { return false }
    if depth >= maxDepth { return true }
    for (i, k) in kids(e).enumerated() { if !walk(k, path + "/\(i)", depth + 1, maxDepth, visit) { return false } }
    return true
}
// An element by AXIdentifier, or by "#text" (title/description/value equal to text), or "~text" (contains).
func findEl(_ pid: pid_t, _ key: String) -> AXUIElement? {
    let app = appEl(pid)
    _ = AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
    var found: AXUIElement?
    for w in roots(app) {
        _ = walk(w, "", 0, 60) { e, _, _ in
            let match: Bool
            if key.hasPrefix("#") { let t = String(key.dropFirst()); match = [str(e, "AXTitle"), str(e, "AXDescription"), (attr(e, "AXValue") as? String) ?? ""].contains(t) }
            else if key.hasPrefix("~") { match = label(e).contains(String(key.dropFirst())) }
            else { match = str(e, "AXIdentifier") == key }
            if match { found = e; return false }
            return true
        }
        if found != nil { break }
    }
    return found
}
func parseValue(_ s: String) -> AnyObject {
    if s.hasPrefix("s:") { return String(s.dropFirst(2)) as CFString }
    if s.hasPrefix("n:") { return NSNumber(value: Double(s.dropFirst(2)) ?? 0) }
    if s.hasPrefix("b:") { return (s.dropFirst(2) == "1" ? kCFBooleanTrue : kCFBooleanFalse)! }
    if s.hasPrefix("r:") { let p = s.dropFirst(2).split(separator: ",").map { Int($0) ?? 0 }; var r = CFRange(location: p[0], length: p[1]); return AXValueCreate(.cfRange, &r)! }
    if s.hasPrefix("p:") { let p = s.dropFirst(2).split(separator: ",").map { Double($0) ?? 0 }; var pt = CGPoint(x: p[0], y: p[1]); return AXValueCreate(.cgPoint, &pt)! }
    if s.hasPrefix("z:") { let p = s.dropFirst(2).split(separator: ",").map { Double($0) ?? 0 }; var sz = CGSize(width: p[0], height: p[1]); return AXValueCreate(.cgSize, &sz)! }
    return s as CFString
}
func describeEl(_ e: AXUIElement) -> String {
    var s = str(e, "AXRole"); let sr = str(e, "AXSubrole"); if !sr.isEmpty { s += "/" + sr }
    for (k, l) in [("AXIdentifier", "id"), ("AXTitle", "title"), ("AXDescription", "desc")] { let v = str(e, k); if !v.isEmpty { s += " \(l)=\"\(v)\"" } }
    if let v = attr(e, "AXValue") { s += " value=\(desc(v).replacingOccurrences(of: "\n", with: "\\n"))" }
    if let f = frame(e) { s += " frame=(\(Int(f.minX)),\(Int(f.minY)),\(Int(f.width)),\(Int(f.height)))" }
    if let r = attr(e, "AXSelectedTextRange") { s += " sel=\(desc(r))" }
    if let f = attr(e, "AXFocused") as? NSNumber, f.boolValue { s += " focused" }
    return s
}

// MARK: - input
let keyCodes: [String: CGKeyCode] = [
    "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11, "q": 12, "w": 13, "e": 14, "r": 15,
    "y": 16, "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22, "5": 23, "=": 24, "9": 25, "7": 26, "-": 27, "8": 28, "0": 29,
    "]": 30, "o": 31, "u": 32, "[": 33, "i": 34, "p": 35, "return": 36, "l": 37, "j": 38, "'": 39, "k": 40, ";": 41, "\\": 42,
    ",": 43, "/": 44, "n": 45, "m": 46, ".": 47, "tab": 48, "space": 49, "`": 50, "delete": 51, "escape": 53, "f5": 96, "f1": 122,
    "f2": 120, "f3": 99, "f4": 118, "f6": 97, "f7": 98, "f8": 100, "home": 115, "pageup": 116, "fwddelete": 117, "end": 119,
    "pagedown": 121, "left": 123, "right": 124, "down": 125, "up": 126, "eisu": 102, "kana": 104,
]
let shifted: [Character: String] = ["!": "1", "@": "2", "#": "3", "$": "4", "%": "5", "^": "6", "&": "7", "*": "8", "(": "9", ")": "0",
    "_": "-", "+": "=", "{": "[", "}": "]", "|": "\\", ":": ";", "\"": "'", "<": ",", ">": ".", "?": "/", "~": "`"]
let src = CGEventSource(stateID: .hidSystemState)
func post(_ code: CGKeyCode, _ flags: CGEventFlags, down: Bool, repeatKey: Bool = false) {
    guard let ev = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down) else { return }
    var f = flags
    if (123...126).contains(Int(code)) || [115, 116, 117, 119, 121].contains(Int(code)) { f.insert(.maskSecondaryFn); if code >= 123 { f.insert(.maskNumericPad) } }
    ev.flags = f
    if repeatKey { ev.setIntegerValueField(.keyboardEventAutorepeat, value: 1) }
    ev.post(tap: .cghidEventTap)
}
func modFlags(_ mods: [Substring]) -> CGEventFlags {
    var f: CGEventFlags = []
    for m in mods {
        switch m { case "cmd": f.insert(.maskCommand); case "shift": f.insert(.maskShift); case "opt", "alt": f.insert(.maskAlternate)
        case "ctrl": f.insert(.maskControl); case "fn": f.insert(.maskSecondaryFn); default: die("unknown modifier \(m)") }
    }
    return f
}
let modKeys: [String: CGKeyCode] = ["cmd": 55, "shift": 56, "opt": 58, "alt": 58, "ctrl": 59, "fn": 63]
func press(_ spec: String) {
    let parts = spec.split(separator: "+")
    let key = String(parts.last!), mods = parts.dropLast()
    guard let code = keyCodes[key] ?? (key.count == 1 ? keyCodes[key.lowercased()] : nil) else { die("unknown key \(key)") }
    var flags = modFlags(Array(mods))
    if key.count == 1, key != key.lowercased() { flags.insert(.maskShift) }
    // Modifier key downs first, as a keyboard does (VoiceOver and input methods watch them).
    var held: CGEventFlags = []
    for m in mods { held.insert(modFlags([m])); post(modKeys[String(m)]!, held, down: true); msleep(8) }
    post(code, flags, down: true); msleep(12); post(code, flags, down: false)
    for m in mods.reversed() { held.remove(modFlags([m])); msleep(8); post(modKeys[String(m)]!, held, down: false) }
}
func typeText(_ t: String) {
    for ch in t {
        if ch == " " { press("space") } else if ch == "\n" { press("return") }
        else if let base = shifted[ch] { press("shift+" + base) }
        else if keyCodes[String(ch).lowercased()] != nil { press(ch.isUppercase ? "shift+" + ch.lowercased() : String(ch)) }
        else { // not on the US keyboard: a unicode key event
            let u = Array(String(ch).utf16)
            for down in [true, false] { let ev = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: down)!; ev.keyboardSetUnicodeString(stringLength: u.count, unicodeString: u); ev.post(tap: .cghidEventTap) }
        }
        msleep(35)
    }
}
func keys(_ specs: [String]) {
    for s in specs {
        if s.hasPrefix("text:") { typeText(String(s.dropFirst(5))) }
        else if s.hasPrefix("sleep:") { msleep(Double(s.dropFirst(6)) ?? 100) }
        else if s.hasPrefix("hold:") { // hold:KEY:MS (key repeat events, as a held key sends)
            let p = s.split(separator: ":"); let code = keyCodes[String(p[1])]!; let ms = Double(p[2]) ?? 900
            post(code, [], down: true); let t0 = now(); msleep(400)
            while (now() - t0) * 1000 < ms { post(code, [], down: true, repeatKey: true); msleep(50) }
            post(code, [], down: false)
        } else { press(s) }
        msleep(60)
    }
}
func click(_ x: Double, _ y: Double, _ kind: String) {
    let p = CGPoint(x: x, y: y)
    CGEvent(mouseEventSource: src, mouseType: .mouseMoved, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap); msleep(50)
    let (dn, up, btn): (CGEventType, CGEventType, CGMouseButton) = kind == "right" ? (.rightMouseDown, .rightMouseUp, .right) : (.leftMouseDown, .leftMouseUp, .left)
    for n in 1...(kind == "double" ? 2 : 1) {
        let d = CGEvent(mouseEventSource: src, mouseType: dn, mouseCursorPosition: p, mouseButton: btn)!; d.setIntegerValueField(.mouseEventClickState, value: Int64(n)); d.post(tap: .cghidEventTap); msleep(30)
        let u = CGEvent(mouseEventSource: src, mouseType: up, mouseCursorPosition: p, mouseButton: btn)!; u.setIntegerValueField(.mouseEventClickState, value: Int64(n)); u.post(tap: .cghidEventTap); msleep(40)
    }
}

// MARK: - scroll gestures (trackpad phases; dy > 0 moves content down, towards the top)
struct ScrollEv { let t: Double; let dy: Double; let phase: Int64; let momentum: Int64; let continuous: Bool }
func gesture(_ name: String) -> [ScrollEv] {
    var evs: [ScrollEv] = []; var t = 0.0
    func finger(_ deltas: [Double], dt: Double) {
        evs.append(ScrollEv(t: t, dy: 0, phase: 128, momentum: 0, continuous: true))  // may begin
        t += dt
        for (i, d) in deltas.enumerated() { evs.append(ScrollEv(t: t, dy: d, phase: i == 0 ? 1 : 2, momentum: 0, continuous: true)); t += dt }
        evs.append(ScrollEv(t: t, dy: 0, phase: 4, momentum: 0, continuous: true))     // ended
    }
    func momentum(_ first: Double, decay: Double, dt: Double) {
        t += 0.012
        var d = first; var k = 0
        while abs(d) >= 0.5 { evs.append(ScrollEv(t: t, dy: d, phase: 0, momentum: k == 0 ? 1 : 2, continuous: true)); d *= decay; t += dt; k += 1 }
        evs.append(ScrollEv(t: t, dy: 0, phase: 0, momentum: 3, continuous: true))
    }
    switch name {
    case "drag-top":       // at the top: a slow 240-pt pull down over 1.2 s, hold 0.3 s, release; no momentum
        finger(Array(repeating: 4.0, count: 60) + Array(repeating: 0.0, count: 18), dt: 1.0 / 60)
    case "to-2000":        // a slow move 2,000 pt down the list, no momentum (sets up the next gestures)
        finger(Array(repeating: -25.0, count: 80), dt: 1.0 / 60)
    case "flick-top":      // a flick towards the top at about 12.8 pt/ms, then trackpad-like momentum
        finger([-0.0, 40, 100, 107, 107, 107], dt: 0.008)
        momentum(213, decay: 0.95, dt: 1.0 / 60)
    case "flick-mid":      // a moderate flick down the list (about 3 pt/ms) that coasts and stops mid-list
        finger([-10, -24, -24, -24, -24], dt: 0.008)
        momentum(-50, decay: 0.95, dt: 1.0 / 60)
    case "wheel-down":     // one notch of a wheel mouse (line based, no phases)
        evs.append(ScrollEv(t: 0, dy: -1, phase: 0, momentum: 0, continuous: false))
    case "wheel-up":
        evs.append(ScrollEv(t: 0, dy: 1, phase: 0, momentum: 0, continuous: false))
    default: die("unknown gesture \(name)")
    }
    return evs
}
func postScroll(_ e: ScrollEv, _ x: Double, _ y: Double) {
    let ev: CGEvent
    if e.continuous {
        ev = CGEvent(scrollWheelEvent2Source: src, units: .pixel, wheelCount: 1, wheel1: Int32(e.dy.rounded()), wheel2: 0, wheel3: 0)!
        ev.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
        ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: e.dy / 10)
        ev.setIntegerValueField(.scrollWheelEventDeltaAxis1, value: Int64(e.dy.sign == .minus ? -1 : (e.dy == 0 ? 0 : 1)))
        ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis1, value: e.dy)
        ev.setIntegerValueField(CGEventField(rawValue: 99)!, value: e.phase)       // kCGScrollWheelEventScrollPhase
        ev.setIntegerValueField(.scrollWheelEventMomentumPhase, value: e.momentum)
    } else {
        ev = CGEvent(scrollWheelEvent2Source: src, units: .line, wheelCount: 1, wheel1: Int32(e.dy), wheel2: 0, wheel3: 0)!
    }
    ev.location = CGPoint(x: x, y: y)
    ev.post(tap: .cghidEventTap)
}
func runGesture(_ name: String, _ x: Double, _ y: Double, t0: Double) -> [[String: Any]] {
    CGEvent(mouseEventSource: src, mouseType: .mouseMoved, mouseCursorPosition: CGPoint(x: x, y: y), mouseButton: .left)?.post(tap: .cghidEventTap)
    msleep(30)
    var log: [[String: Any]] = []
    if name.hasPrefix("key-") {  // keyboard scrolling: key-pagedown, key-down, key-space (one press)
        let k = String(name.dropFirst(4)); press(k == "space" ? "space" : k)
        log.append(["t": now() - t0, "key": k]); return log
    }
    let start = now()
    for e in gesture(name) {
        let wait = start + e.t - now(); if wait > 0 { msleep(wait * 1000) }
        postScroll(e, x, y)
        log.append(["t": now() - t0, "dy": e.dy, "phase": e.phase, "momentum": e.momentum])
    }
    return log
}

// Offset of a list from the rows "Row N" visible in it: offset = (N-1)*h - (y - top).
final class RowTracker {
    let pid: pid_t; let x: Double; let y: Double
    var el: AXUIElement?; var n = 0; var h = 28.0; var top = 0.0
    var container: AXUIElement?
    init(pid: pid_t, x: Double, y: Double) { self.pid = pid; self.x = x; self.y = y }
    func rowNumber(_ e: AXUIElement) -> Int? {
        for t in [str(e, "AXTitle"), (attr(e, "AXValue") as? String) ?? "", str(e, "AXDescription")] where t.hasPrefix("Row ") {
            let digits = t.dropFirst(4).prefix { $0.isNumber }
            if let n = Int(digits) { return n }
        }
        return nil
    }
    func rowNumberDeep(_ e: AXUIElement) -> Int? {
        if let n = rowNumber(e) { return n }
        for k in kids(e).prefix(3) { if let n = rowNumber(k) { return n }; for g in kids(k).prefix(3) { if let n = rowNumber(g) { return n } } }
        return nil
    }
    func scan() -> [(Int, AXUIElement, CGPoint)] {
        var out: [(Int, AXUIElement, CGPoint)] = []
        for w in roots(appEl(pid)) {
            _ = walk(w, "", 0, 40) { e, _, _ in
                if let n = self.rowNumber(e), let f = frame(e), Double(f.minX) <= self.x, Double(f.maxX) >= self.x - 50 { out.append((n, e, f.origin)) }
                return true
            }
        }
        return out.sorted { $0.0 < $1.0 }
    }
    // h, top (where row 1 sits at offset 0, assuming the list is at offset 0 now) and the list
    // element: the first ancestor of a row with many children, whose children are the row items.
    func calibrate() -> Bool {
        let rows = scan()
        guard rows.count >= 3 else { return false }
        let i = rows.firstIndex { Double($0.2.y) >= y } ?? rows.count / 2
        let a = rows[max(0, i - 1)], b = rows[max(1, i)]
        h = Double(b.2.y - a.2.y) / Double(b.0 - a.0)
        top = Double(a.2.y) - Double(a.0 - 1) * h
        var item = a.1
        while let p = attr(item, "AXParent"), CFGetTypeID(p) == AXUIElementGetTypeID() {
            let pe = p as! AXUIElement
            if kids(pe).count >= 10 { container = pe; break }
            item = pe
        }
        return h > 0 && container != nil
    }
    // The row item nearest the sampling point, by binary search over the list's children.
    func pick() {
        guard let c = container else { el = nil; return }
        let items = kids(c)
        var lo = 0, hi = items.count - 1
        while lo < hi {
            let m = (lo + hi) / 2
            if let p = position(items[m]), Double(p.y) < y { lo = m + 1 } else { hi = m }
        }
        for j in [lo, lo - 1, lo + 1, lo - 2, lo + 2] where j >= 0 && j < items.count {
            if let k = rowNumberDeep(items[j]) { el = items[j]; n = k; return }
        }
        el = nil
    }
    func offset() -> Double? {
        if el == nil { pick() }
        guard let e = el, let p = position(e) else { el = nil; return nil }
        let off = Double(n - 1) * h - (Double(p.y) - top)
        if abs(Double(p.y) - y) > 200 { el = nil }
        return off
    }
}

// MARK: - VoiceOver caption panel
func ocr(_ path: String) -> String {
    guard let img = NSImage(contentsOfFile: path), let cg = img.cgImage(forProposedRect: nil, context: nil, hints: nil) else { return "(no image)" }
    let req = VNRecognizeTextRequest(); req.recognitionLevel = .accurate; req.usesLanguageCorrection = false
    if ProcessInfo.processInfo.environment["OCR_CPU"] == "1" { req.usesCPUOnly = true }
    do { try VNImageRequestHandler(cgImage: cg, options: [:]).perform([req]) } catch { return "(ocr error: \(error))" }
    let obs = (req.results ?? []).sorted { $0.boundingBox.minY > $1.boundingBox.minY }
    return obs.compactMap { $0.topCandidates(1).first?.string }.joined(separator: " ")
}
// VoiceOver's caption panel: the VoiceOver process's small window at a high layer.
func captionWindow() -> Int? {
    guard let vo = NSWorkspace.shared.runningApplications.first(where: { $0.bundleIdentifier == "com.apple.VoiceOver" })?.processIdentifier else { return nil }
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowOwnerPID as String] as? pid_t) == vo {
        let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
        if (b["Height"] ?? 0) < 400 && (b["Width"] ?? 0) < 1200 { return w[kCGWindowNumber as String] as? Int }
    }
    return nil
}

// MARK: - commands
guard let cmd = args.first else { die("usage: see the header of vmt.swift") }
func pidArg(_ i: Int) -> pid_t {
    guard args.count > i else { die("missing PID") }
    if let p = pid_t(args[i]) { return p }
    if let a = NSWorkspace.shared.runningApplications.first(where: { $0.localizedName == args[i] || $0.bundleIdentifier == args[i] }) { return a.processIdentifier }
    die("no process \(args[i])")
}
switch cmd {
case "windows":
    let pid = pidArg(1)
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowOwnerPID as String] as? pid_t) == pid {
        let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
        print("id=\(w[kCGWindowNumber as String] ?? 0) layer=\(w[kCGWindowLayer as String] ?? 0) bounds=\(Int(b["X"] ?? 0)),\(Int(b["Y"] ?? 0)),\(Int(b["Width"] ?? 0)),\(Int(b["Height"] ?? 0)) name=\(w[kCGWindowName as String] ?? "")")
    }
case "activate":
    let pid = pidArg(1)
    guard let a = NSRunningApplication(processIdentifier: pid) else { die("no app") }
    a.activate(options: [.activateAllWindows])
    msleep(400); print("active=\(a.isActive)")
case "keys": keys(Array(args.dropFirst()))
case "click": click(Double(args[1])!, Double(args[2])!, args.count > 3 ? args[3] : "left")
case "find":
    let pid = pidArg(1); let q = args[2]; let app = appEl(pid)
    _ = AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
    for w in roots(app) { _ = walk(w, "", 0, 60) { e, path, _ in
        if q == "*" || label(e).contains(q) || str(e, "AXIdentifier").contains(q) { print("\(path) \(describeEl(e))") }; return true } }
case "waitfor":  // vmt waitfor PID TEXT SECONDS: poll the tree until an element's label or value contains TEXT
    let pid = pidArg(1); let q = args[2]; let limit = now() + (Double(args[3]) ?? 10); let app = appEl(pid)
    _ = AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
    var hit = false
    while !hit && now() < limit {
        for w in roots(app) where !hit { _ = walk(w, "", 0, 60) { e, _, _ in
            if label(e).contains(q) || ((attr(e, "AXValue") as? String) ?? "").contains(q) { hit = true; return false }; return true } }
        if !hit { msleep(4) }
    }
    print(hit ? String(format: "found_at=%.4f", now()) : "timeout")
case "get":
    let pid = pidArg(1); guard let e = findEl(pid, args[2]) else { die("not found \(args[2])") }
    if args[3] == "*" {
        var names: CFArray?; AXUIElementCopyAttributeNames(e, &names)
        for n in (names as? [String]) ?? [] where n != "AXChildren" { print("\(n) = \(desc(attr(e, n)))") }
        var acts: CFArray?; AXUIElementCopyActionNames(e, &acts); print("actions = \((acts as? [String]) ?? [])")
        var ps: CFArray?; AXUIElementCopyParameterizedAttributeNames(e, &ps); print("parameterized = \((ps as? [String]) ?? [])")
    } else { print(desc(attr(e, args[3]))) }
case "act":
    let pid = pidArg(1); guard let e = findEl(pid, args[2]) else { die("not found \(args[2])") }
    let err = AXUIElementPerformAction(e, args[3] as CFString); print("result=\(err.rawValue)")
case "set":
    let pid = pidArg(1); guard let e = findEl(pid, args[2]) else { die("not found \(args[2])") }
    var b: DarwinBoolean = false; AXUIElementIsAttributeSettable(e, args[3] as CFString, &b)
    let err = AXUIElementSetAttributeValue(e, args[3] as CFString, parseValue(args[4]))
    print("settable=\(b.boolValue) result=\(err.rawValue) now=\(desc(attr(e, args[3])))")
case "param":
    let pid = pidArg(1); guard let e = findEl(pid, args[2]) else { die("not found \(args[2])") }
    var out: AnyObject?
    let err = AXUIElementCopyParameterizedAttributeValue(e, args[3] as CFString, parseValue(args[4]), &out)
    print("result=\(err.rawValue) value=\(desc(out))")
case "focused":
    let pid = pidArg(1); let app = appEl(pid)
    if let f = attr(app, "AXFocusedUIElement") { print(describeEl(f as! AXUIElement)) } else { print("none") }
case "texts":
    let pid = pidArg(1); let app = appEl(pid); let md = args.count > 2 ? Int(args[2]) ?? 40 : 40
    for w in roots(app) { _ = walk(w, "", 0, md) { e, _, d in
        let r = str(e, "AXRole"); let l = label(e)
        if !l.isEmpty, ["AXStaticText", "AXTextField", "AXTextArea", "AXButton", "AXWindow"].contains(r) { print(String(repeating: " ", count: d) + r + ": " + l) }
        return true } }
case "observe":
    let pid = pidArg(1); let secs = Double(args[2]) ?? 10
    let app = appEl(pid)
    _ = AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
    var obs: AXObserver?
    let t0 = now()
    let cb: AXObserverCallback = { _, el, note, ref in
        let t0 = Unmanaged<NSNumber>.fromOpaque(ref!).takeUnretainedValue().doubleValue
        print(String(format: "%.3f ", now() - t0) + (note as String) + " " + describeEl(el))
    }
    guard AXObserverCreate(pid, cb, &obs) == .success, let o = obs else { die("observer failed") }
    let ref = Unmanaged.passRetained(NSNumber(value: t0)).toOpaque()
    for n in ["AXFocusedUIElementChanged", "AXValueChanged", "AXSelectedTextChanged", "AXTitleChanged", "AXUIElementDestroyed",
              "AXCreated", "AXLayoutChanged", "AXSelectedChildrenChanged", "AXAnnouncementRequested", "AXFocusedWindowChanged",
              "AXMenuOpened", "AXRowCountChanged", "AXLiveRegionChanged"] {
        let r = AXObserverAddNotification(o, app, n as CFString, ref); if r != .success { print("add \(n): \(r.rawValue)") }
    }
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(o), .defaultMode)
    print("observing \(secs) s"); RunLoop.current.run(until: Date(timeIntervalSinceNow: secs))
case "ime":  // vmt ime list | enable ID | disable ID | select ID | current
    let sub = args[1]
    let all = (TISCreateInputSourceList(nil, true).takeRetainedValue() as? [TISInputSource]) ?? []
    func prop(_ s: TISInputSource, _ k: CFString) -> String {
        guard let p = TISGetInputSourceProperty(s, k) else { return "" }
        return (Unmanaged<AnyObject>.fromOpaque(p).takeUnretainedValue() as? String) ?? ""
    }
    func enabled(_ s: TISInputSource) -> Bool {
        guard let p = TISGetInputSourceProperty(s, kTISPropertyInputSourceIsEnabled) else { return false }
        return CFBooleanGetValue(Unmanaged<CFBoolean>.fromOpaque(p).takeUnretainedValue())
    }
    switch sub {
    case "list": for s in all where enabled(s) { print(prop(s, kTISPropertyInputSourceID)) }
    case "all": for s in all { print(prop(s, kTISPropertyInputSourceID), enabled(s) ? "enabled" : "-") }
    case "current": print(prop(TISCopyCurrentKeyboardInputSource().takeRetainedValue(), kTISPropertyInputSourceID))
    case "enable", "disable", "select":
        guard let s = all.first(where: { prop($0, kTISPropertyInputSourceID) == args[2] }) else { die("no input source \(args[2])") }
        let r = sub == "enable" ? TISEnableInputSource(s) : sub == "disable" ? TISDisableInputSource(s) : TISSelectInputSource(s)
        print("\(sub) \(args[2]): \(r)")
    default: die("ime list|enable|disable|select|current")
    }
case "secure":  // is secure keyboard entry on (a password field being edited turns it on)
    print("secureEventInput=\(IsSecureEventInputEnabled())")
case "menu":  // vmt menu PID: the items of a menu open in the app (context menu), through accessibility
    let app = appEl(pidArg(1))
    func items(_ e: AXUIElement, _ d: Int) {
        for k in kids(e) {
            let r = str(k, "AXRole")
            if r == "AXMenuItem" { let t = str(k, "AXTitle"); print(String(repeating: "  ", count: d) + (t.isEmpty ? "—" : t)) }
            if r == "AXMenu" || d < 1 { items(k, d + (r == "AXMenu" ? 1 : 0)) }
        }
    }
    for k in kids(app) where str(k, "AXRole") == "AXMenu" { items(k, 0) }
    for w in roots(app) { for k in kids(w) where str(k, "AXRole") == "AXMenu" { items(k, 0) } }
case "popups":  // on-screen windows above the normal layer owned by input-method and picker processes
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    let wanted = ["SCIM", "Kotoeri", "Japanese", "Pinyin", "TextInput", "CharacterPalette", "Emoji", "PressAndHold", "Character", "Input", "IM"]
    for w in list {
        let owner = w[kCGWindowOwnerName as String] as? String ?? ""
        let pid = w[kCGWindowOwnerPID as String] as? pid_t ?? 0
        if !(wanted.contains { owner.contains($0) }) && (args.count < 2 || pid != pid_t(args[1]) ?? -1) { continue }
        let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
        print("id=\(w[kCGWindowNumber as String] ?? 0) owner=\(owner) layer=\(w[kCGWindowLayer as String] ?? 0) bounds=\(Int(b["X"] ?? 0)),\(Int(b["Y"] ?? 0)),\(Int(b["Width"] ?? 0)),\(Int(b["Height"] ?? 0))")
    }
case "caret":  // vmt caret PID: the focused text element's insertion point rectangle (AXBoundsForRange)
    let app = appEl(pidArg(1))
    guard let f = attr(app, "AXFocusedUIElement") else { die("no focused element") }
    let e = f as! AXUIElement
    var r = CFRange(location: 0, length: 0)
    if let sel = attr(e, "AXSelectedTextRange") { AXValueGetValue(sel as! AXValue, .cfRange, &r) }
    var rr = CFRange(location: max(0, r.location - 1), length: r.location > 0 ? 1 : 0)
    var out: AnyObject?
    let err = AXUIElementCopyParameterizedAttributeValue(e, "AXBoundsForRange" as CFString, AXValueCreate(.cfRange, &rr)!, &out)
    print("sel=(\(r.location),\(r.length)) bounds=\(err == .success ? desc(out) : "error \(err.rawValue)") element=\(describeEl(e))")
case "ocr":  // vmt ocr IMAGE: the text in an image (Vision, on this machine)
    print(ocr(args[1]))
case "sheet":  // vmt sheet OUT.png IMAGES...: stack caption images with their file names, for reading
    // Two columns; each caption cropped to its top CROP points (two lines of text).
    let files = Array(args.dropFirst(2)); let labelW = 60.0
    let crop = Double(ProcessInfo.processInfo.environment["SHEET_CROP"] ?? "80") ?? 80
    let cols = Int(ProcessInfo.processInfo.environment["SHEET_COLS"] ?? "2") ?? 2
    let imgs = files.compactMap { NSImage(contentsOfFile: $0) }
    let cw = labelW + (imgs.map { Double($0.size.width) }.max() ?? 600) + 10
    let rows = (imgs.count + cols - 1) / cols
    let w = cw * Double(cols), h = Double(rows) * (crop + 4)
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(w), pixelsHigh: Int(h), bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState(); NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    NSColor.white.setFill(); NSRect(x: 0, y: 0, width: w, height: h).fill()
    for (i, img) in imgs.enumerated() {
        let c = i / rows, r = i % rows
        let x = Double(c) * cw, y = h - Double(r + 1) * (crop + 4)
        let name = URL(fileURLWithPath: files[i]).deletingPathExtension().lastPathComponent
        (name as NSString).draw(at: NSPoint(x: x + 4, y: y + crop / 2 - 8), withAttributes: [.font: NSFont.systemFont(ofSize: 15), .foregroundColor: NSColor.black])
        let ih = Double(img.size.height)
        img.draw(in: NSRect(x: x + labelW, y: y, width: Double(img.size.width), height: crop),
                 from: NSRect(x: 0, y: ih - crop, width: Double(img.size.width), height: crop), operation: .copy, fraction: 1)
    }
    NSGraphicsContext.restoreGraphicsState()
    try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[1]))
case "vo":   // vmt vo OUTDIR TAG KEYS...: press keys, then capture VoiceOver's caption panel and read it
    let dir = args[1], tag = args[2]
    keys(Array(args.dropFirst(3)))
    msleep(Double(ProcessInfo.processInfo.environment["VO_WAIT"] ?? "1300") ?? 1300)
    guard let wid = captionWindow() else { die("no VoiceOver caption panel") }
    let path = "\(dir)/\(tag).png"
    let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); p.arguments = ["-x", "-o", "-l", String(wid), path]
    try! p.run(); p.waitUntilExit()
    // Vision's text recognition fails in this VM (nilError), so the panel images are read by eye
    // from sheets made with `vmt sheet`.
    print("\(tag)\t\(args.dropFirst(3).joined(separator: " "))")
case "scroll":
    _ = runGesture(args[1], Double(args[2])!, Double(args[3])!, t0: now())
case "scrolltrace":
    let pid = pidArg(1); let g = args[2]; let x = Double(args[3])!, y = Double(args[4])!, secs = Double(args[5])!; let outPath = args[6]
    let tr = RowTracker(pid: pid, x: x, y: y)
    _ = AXUIElementSetAttributeValue(appEl(pid), "AXManualAccessibility" as CFString, kCFBooleanTrue)
    msleep(300)
    guard tr.calibrate() else { die("no rows found") }
    // top (where row 1 sits at offset 0) is computed from the rows now, which assumes the list is
    // at offset 0; pass TOP=<value printed by an earlier run at offset 0> otherwise.
    if let tp = ProcessInfo.processInfo.environment["TOP"], let v = Double(tp) { tr.top = v }
    print("h=\(tr.h) top=\(tr.top) items=\(kids(tr.container!).count)")
    let t0 = now()
    var samples: [[String: Double]] = []
    let done = DispatchSemaphore(value: 0)
    var evlog: [[String: Any]] = []
    DispatchQueue.global().async { msleep(150); evlog = runGesture(g, x, y, t0: t0); done.signal() }
    while now() - t0 < secs {
        let ts = now() - t0
        if let o = tr.offset() { samples.append(["t": ts, "offset": o]) }
        msleep(2)
    }
    done.wait()
    let out: [String: Any] = ["gesture": g, "row_height": tr.h, "samples": samples, "events": evlog]
    try! JSONSerialization.data(withJSONObject: out, options: []).write(to: URL(fileURLWithPath: outPath))
    print("samples=\(samples.count) h=\(tr.h) first=\(samples.first?["offset"] ?? -1) last=\(samples.last?["offset"] ?? -1)")
default: die("unknown command \(cmd)")
}
