// gplay: posts a recorded or scripted scroll gesture through the system (CGEvent, HID tap).
//   gplay GESTURE.json X Y
// GESTURE.json: {"events": [{"t", "dx", "dy", "phase", "momentum", "line": false}]}; t in seconds from
// the start; dx/dy in points (dy > 0 moves content down, towards the top); phase 128 may-begin,
// 1 began, 2 changed, 4 ended, 8 cancelled; momentum 1 begin, 2 continue, 3 end; "line": a
// mouse-wheel notch (dy lines, no phases). Prints the uptime at which each event was posted.
import AppKit

setvbuf(stdout, nil, _IOLBF, 0)
let a = Array(CommandLine.arguments.dropFirst())
let g = try! JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: a[0]))) as! [String: Any]
let evs = g["events"] as! [[String: Any]]
let x = Double(a[1])!, y = Double(a[2])!
let src = CGEventSource(stateID: .hidSystemState)
func up() -> Double { ProcessInfo.processInfo.systemUptime }
func num(_ e: [String: Any], _ k: String) -> Double { (e[k] as? Double) ?? Double((e[k] as? Int) ?? 0) }
CGEvent(mouseEventSource: src, mouseType: .mouseMoved, mouseCursorPosition: CGPoint(x: x, y: y), mouseButton: .left)?.post(tap: .cghidEventTap)
usleep(400_000)
let start = up() + 0.05
var posted: [Double] = []
for e in evs {
    let wait = start + num(e, "t") - up(); if wait > 0 { usleep(useconds_t(wait * 1e6)) }
    let dx = num(e, "dx"), dy = num(e, "dy")
    let ev: CGEvent
    if (e["line"] as? Bool) == true {
        ev = CGEvent(scrollWheelEvent2Source: src, units: .line, wheelCount: 2, wheel1: Int32(dy), wheel2: Int32(dx), wheel3: 0)!
    } else {
        ev = CGEvent(scrollWheelEvent2Source: src, units: .pixel, wheelCount: 2, wheel1: Int32(dy.rounded()), wheel2: Int32(dx.rounded()), wheel3: 0)!
        ev.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
        ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: dy / 10)
        ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis2, value: dx / 10)
        ev.setIntegerValueField(.scrollWheelEventDeltaAxis1, value: Int64(dy.sign == .minus ? -1 : (dy == 0 ? 0 : 1)))
        ev.setIntegerValueField(.scrollWheelEventDeltaAxis2, value: Int64(dx.sign == .minus ? -1 : (dx == 0 ? 0 : 1)))
        ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis1, value: dy)
        ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis2, value: dx)
        ev.setIntegerValueField(CGEventField(rawValue: 99)!, value: Int64(num(e, "phase")))
        ev.setIntegerValueField(.scrollWheelEventMomentumPhase, value: Int64(num(e, "momentum")))
    }
    ev.location = CGPoint(x: x, y: y)
    ev.post(tap: .cghidEventTap)
    posted.append(up())
}
print("{\"posted\": \(posted.count), \"first\": \(posted.first ?? 0), \"last\": \(posted.last ?? 0)}")
