// Trial only (T973): posts one sideways trackpad stroke through the system, with the fingers' phases
// and the system's momentum, at a point of the screen.  swipe_stroke X Y '[[t, dx, dy, phase, momentum], ...]'
import AppKit

let args = Array(CommandLine.arguments.dropFirst())
let at = CGPoint(x: Double(args[0])!, y: Double(args[1])!)
let events = try! JSONSerialization.jsonObject(with: args[2].data(using: .utf8)!) as! [[Double]]
let source = CGEventSource(stateID: .hidSystemState)
CGEvent(mouseEventSource: source, mouseType: .mouseMoved, mouseCursorPosition: at, mouseButton: .left)?.post(tap: .cghidEventTap)
usleep(200_000)
let start = ProcessInfo.processInfo.systemUptime + 0.02
for e in events {
    let wait = start + e[0] - ProcessInfo.processInfo.systemUptime
    if wait > 0 { usleep(useconds_t(wait * 1e6)) }
    let (dx, dy) = (e[1], e[2])
    let ev = CGEvent(scrollWheelEvent2Source: source, units: .pixel, wheelCount: 2, wheel1: Int32(dy.rounded()), wheel2: Int32(dx.rounded()), wheel3: 0)!
    ev.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
    ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: dy / 10)
    ev.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis2, value: dx / 10)
    ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis1, value: dy)
    ev.setDoubleValueField(.scrollWheelEventPointDeltaAxis2, value: dx)
    ev.setIntegerValueField(CGEventField(rawValue: 99)!, value: Int64(e[3]))
    ev.setIntegerValueField(.scrollWheelEventMomentumPhase, value: Int64(e[4]))
    ev.location = at
    ev.post(tap: .cghidEventTap)
}
usleep(100_000)
