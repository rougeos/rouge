// Trial only (T1118): two fingers and keys, posted through the system, a line of stdin each.
import AppKit
let source = CGEventSource(stateID: .hidSystemState)
setvbuf(stdout, nil, _IONBF, 0)
var at = CGPoint.zero
func field(_ n: UInt32) -> CGEventField { CGEventField(rawValue: n)! }
while let line = readLine() {
    let words = line.split(separator: " ").map(String.init)
    let n = words.dropFirst().map { Double($0)! }
    switch words[0] {
    case "move":
        at = CGPoint(x: n[0], y: n[1])
        CGEvent(mouseEventSource: source, mouseType: .mouseMoved, mouseCursorPosition: at, mouseButton: .left)?.post(tap: .cghidEventTap)
    case "scroll":
        let e = CGEvent(scrollWheelEvent2Source: source, units: .pixel, wheelCount: 2, wheel1: Int32(n[1].rounded()), wheel2: Int32(n[0].rounded()), wheel3: 0)!
        e.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
        e.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: n[1] / 10)
        e.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis2, value: n[0] / 10)
        e.setDoubleValueField(.scrollWheelEventPointDeltaAxis1, value: n[1])
        e.setDoubleValueField(.scrollWheelEventPointDeltaAxis2, value: n[0])
        e.setIntegerValueField(field(99), value: Int64(n[2]))
        e.location = at
        e.post(tap: .cghidEventTap)
    case "pinch":
        let e = CGEvent(source: source)!
        e.type = CGEventType(rawValue: 29)!
        e.setIntegerValueField(field(110), value: 8)
        e.setDoubleValueField(field(113), value: n[0])
        e.setIntegerValueField(field(132), value: Int64(n[1]))
        e.location = at
        e.post(tap: .cgSessionEventTap)
    case "key":
        for isDown in [true, false] {
            CGEvent(keyboardEventSource: source, virtualKey: CGKeyCode(n[0]), keyDown: isDown)?.post(tap: .cghidEventTap)
        }
    case "notch":
        let e = CGEvent(scrollWheelEvent2Source: source, units: .line, wheelCount: 1, wheel1: Int32(n[0]), wheel2: 0, wheel3: 0)!
        e.flags = .maskControl
        e.location = at
        e.post(tap: .cghidEventTap)
    default: break
    }
    print("ok")
}
