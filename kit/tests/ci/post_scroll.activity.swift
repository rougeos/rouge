// post_scroll: posts a trackpad gesture through the system (CGEvent, HID tap) over the first
// window of a process, the fingers' phases and the system's momentum as a trackpad sends them.
// For the macOS flick check (tests/conformance/mac_flick.py).
//
//   post_scroll GESTURE.json PID
//
// GESTURE.json: {"events": [{"t", "dy", "phase", "momentum"}]}: t in seconds from the start; dy in
// points (> 0 moves the content down, towards its top); phase (the fingers', CGScrollPhase) 128
// may-begin, 1 began, 2 changed, 4 ended, 8 cancelled, 0 none; momentum (CGMomentumScrollPhase)
// 0 none, 1 begin, 2 continue, 3 end. Prints {"posted", "first", "last", "top", "foreign"}: times in
// seconds of the system's uptime; the owners of the front window under the point, read before the
// first event and after the last (another window over ours takes the events); and what another
// program did to the pointer from the first event to WATCH seconds after the last (a move away
// from the point, a button pressed), which would take the events elsewhere or stop a glide. On a
// shared machine another session's checks post input too.
import AppKit

setvbuf(stdout, nil, _IOLBF, 0)
let args = Array(CommandLine.arguments.dropFirst())
guard args.count == 2, let pid = Int(args[1]) else {
    FileHandle.standardError.write("usage: post_scroll GESTURE.json PID\n".data(using: .utf8)!)
    exit(2)
}
let gesture = try! JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: args[0]))) as! [String: Any]
let events = gesture["events"] as! [[String: Any]]

// The process's first window on screen, in the global display space (origin at the top left).
func window(of pid: Int) -> CGRect? {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowOwnerPID as String] as? Int) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
        if let b = w[kCGWindowBounds as String] as? [String: Any], let r = CGRect(dictionaryRepresentation: b as CFDictionary) {
            return r
        }
    }
    return nil
}
var frame: CGRect? = nil
for _ in 0..<50 {
    frame = window(of: pid)
    if frame != nil { break }
    usleep(100_000)
}
guard let r = frame else {
    FileHandle.standardError.write("post_scroll: no window of process \(pid) on screen\n".data(using: .utf8)!)
    exit(3)
}
let at = CGPoint(x: r.midX, y: r.midY)

// The front window under the point: its owner's process and name.
func top(at p: CGPoint) -> String {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowLayer as String] as? Int) == 0 {
        if let b = w[kCGWindowBounds as String] as? [String: Any], let r = CGRect(dictionaryRepresentation: b as CFDictionary), r.contains(p) {
            return "\((w[kCGWindowOwnerPID as String] as? Int) ?? 0) \((w[kCGWindowOwnerName as String] as? String) ?? "?")"
        }
    }
    return "0 none"
}
let source = CGEventSource(stateID: .hidSystemState)
let watch = Double(ProcessInfo.processInfo.environment["WATCH"] ?? "1.5") ?? 1.5
var foreign: [String] = []
func look() {
    let p = CGEvent(source: nil)?.location ?? at
    if abs(p.x - at.x) > 1 || abs(p.y - at.y) > 1, !foreign.contains("pointer moved") { foreign.append("pointer moved") }
    for (b, name) in [(CGMouseButton.left, "left"), (.right, "right"), (.center, "middle")]
    where CGEventSource.buttonState(.combinedSessionState, button: b) && !foreign.contains("\(name) button down") {
        foreign.append("\(name) button down")
    }
}
func uptime() -> Double { ProcessInfo.processInfo.systemUptime }
func number(_ e: [String: Any], _ k: String) -> Double { (e[k] as? Double) ?? Double((e[k] as? Int) ?? 0) }

CGEvent(mouseEventSource: source, mouseType: .mouseMoved, mouseCursorPosition: at, mouseButton: .left)?.post(tap: .cghidEventTap)
usleep(400_000)
let before = top(at: at)
let start = uptime() + 0.05
var posted: [Double] = []
var previous = 0.0
let activity = ProcessInfo.processInfo.beginActivity(options: [.userInitiated, .latencyCritical], reason: "posting a gesture")
for e in events {
    // Its place in the gesture, and never sooner after the event posted before it than the gesture
    // has it: a poster that fell behind would otherwise send the late ones together, and movements
    // under 2 ms apart hold no speed (T1497).
    let due = max(start + number(e, "t"), (posted.last ?? start) + number(e, "t") - previous)
    previous = number(e, "t")
    let wait = due - uptime()
    if wait > 0 { usleep(useconds_t(wait * 1e6)) }
    look()
    let dy = number(e, "dy")
    guard let ev = CGEvent(scrollWheelEvent2Source: source, units: .pixel, wheelCount: 1, wheel1: Int32(dy.rounded()), wheel2: 0, wheel3: 0) else { continue }
    ev.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
    ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: dy / 10)
    ev.setIntegerValueField(.scrollWheelEventDeltaAxis1, value: dy < 0 ? -1 : (dy == 0 ? 0 : 1))
    ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis1, value: dy)
    // The fingers' phase (kCGScrollWheelEventScrollPhase, field 99) and the system's momentum.
    ev.setIntegerValueField(CGEventField(rawValue: 99)!, value: Int64(number(e, "phase")))
    ev.setIntegerValueField(.scrollWheelEventMomentumPhase, value: Int64(number(e, "momentum")))
    ev.location = at
    ev.post(tap: .cghidEventTap)
    posted.append(uptime())
}
let until = uptime() + watch
while uptime() < until { look(); usleep(10_000) }
let after = top(at: at)
let gaps = zip(posted, posted.dropFirst()).prefix(8).map { (($1 - $0) * 10000).rounded() / 10 }
print("{\"gaps\": \(gaps), \"posted\": \(posted.count), \"first\": \(posted.first ?? 0), \"last\": \(posted.last ?? 0), \"top\": [\"\(before)\", \"\(after)\"], \"foreign\": [\(foreign.map { "\"\($0)\"" }.joined(separator: ", "))]}")
