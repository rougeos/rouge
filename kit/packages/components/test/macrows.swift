// macrows: what a list, a table or a sidebar gives assistive technology on macOS, through the
// system's accessibility interface (AXUIElement), for reader_rows_mac.py. macOS only. NAME is the
// element's own name, in the process PID.
//   macrows PID read NAME           one JSON line: its role, how many columns it names, the names of
//                                   its selected rows and of all its rows, its header's role and the
//                                   name of the first element there, that element's role and subrole,
//                                   and its children, each with its
//                                   role, its name and the first element inside it, or if there is none
//                                   the words for its role, which VoiceOver then says after the name
//   macrows PID press NAME ROW      presses the row, in a table by its first cell, where VoiceOver's
//                                   cursor is; "pressed", or the answer
//   macrows PID watch NAME SECONDS  "watching", then the name of each notification told of it
//   macrows PID focus NAME SECONDS  "watching", then the name of each element the app says has the
//                                   focus, which is what VoiceOver says next
//   macrows PID walk NAME INDEX STEPS  goes as VoiceOver's cursor does in a table and an outline: to
//                                   the row that states INDEX, then to the next index (the one before,
//                                   with STEPS below zero), each row asked to scroll into view. As
//                                   VoiceOver, it reads the index of the first row told and counts on
//                                   from there, so the rows told have to follow each other. One JSON
//                                   line: the rows' names, the most rows told at once, and the count of
//                                   rows the element states. It ends early at an index no row states.
// Exit status 3: the system does not let this process read other apps (the Accessibility
// permission). It never asks for it. 4: there is no element of that name.
import ApplicationServices
import Foundation

let args = CommandLine.arguments
guard args.count >= 4, let pid = Int32(args[1]) else {
    print("usage: macrows PID read|press|watch|focus|walk NAME [ROW|SECONDS|INDEX STEPS]")
    exit(2)
}
guard AXIsProcessTrusted() else { exit(3) }
setvbuf(stdout, nil, _IOLBF, 0)

func read(_ e: AXUIElement, _ name: String) -> CFTypeRef? {
    var v: CFTypeRef?
    return AXUIElementCopyAttributeValue(e, name as CFString, &v) == .success ? v : nil
}
func elements(_ e: AXUIElement, _ name: String) -> [AXUIElement]? { read(e, name) as? [AXUIElement] }
func role(_ e: AXUIElement) -> String { read(e, kAXRoleAttribute) as? String ?? "" }
func name(_ e: AXUIElement) -> String {
    [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute].lazy.compactMap { read(e, $0) as? String }.first { !$0.isEmpty } ?? ""
}
func named(_ wanted: String, in e: AXUIElement, _ depth: Int = 0) -> AXUIElement? {
    if name(e) == wanted && [kAXListRole, kAXTableRole, kAXOutlineRole].contains(role(e)) { return e }
    if depth > 40 || role(e) == kAXMenuBarRole { return nil }
    return (elements(e, kAXChildrenAttribute) ?? []).lazy.compactMap { named(wanted, in: $0, depth + 1) }.first
}

let app = AXUIElementCreateApplication(pid)
guard let holder = named(args[3], in: app) else { exit(4) }

switch args[2] {
case "read":
    var line: [String: Any] = ["role": role(holder), "selected": (elements(holder, kAXSelectedRowsAttribute) ?? []).map(name)]
    line["rows"] = (elements(holder, kAXRowsAttribute) ?? []).map(name)
    if let columns = elements(holder, kAXColumnsAttribute) { line["columns"] = columns.count }
    if let header = read(holder, kAXHeaderAttribute) {
        let first = elements(header as! AXUIElement, kAXChildrenAttribute)?.first
        line["header"] = [role(header as! AXUIElement), first.map(name) ?? ""]
        line["headerCell"] = first.map { [role($0), read($0, kAXSubroleAttribute) as? String ?? ""] } ?? []
    }
    line["children"] = (elements(holder, kAXChildrenAttribute) ?? []).map { child -> [String: Any] in
        var c: [String: Any] = ["role": role(child), "name": name(child)]
        if let first = elements(child, kAXChildrenAttribute)?.first {
            c["first"] = [role(first), name(first)]
        } else {
            c["words"] = read(child, kAXRoleDescriptionAttribute) as? String ?? ""
        }
        return c
    }
    print(String(data: try! JSONSerialization.data(withJSONObject: line, options: [.sortedKeys]), encoding: .utf8)!)
case "press":
    guard args.count > 4, let row = elements(holder, kAXRowsAttribute)?.first(where: { name($0) == args[4] }) else { exit(4) }
    let cell = elements(row, kAXChildrenAttribute)?.first { role($0) == kAXCellRole }
    let answer = AXUIElementPerformAction(cell ?? row, kAXPressAction as CFString)
    print(answer == .success ? "pressed" : "\(answer.rawValue)")
case "watch":
    var made: AXObserver?
    // A C function captures nothing: the element it looks for comes with each notification.
    let answer = AXObserverCreate(pid, { _, element, told, wanted in
        if let wanted, CFEqual(element, Unmanaged<AXUIElement>.fromOpaque(wanted).takeUnretainedValue()) { print(told) }
    }, &made)
    guard answer == .success, let observer = made else { print("no observer: \(answer.rawValue)"); exit(5) }
    for told in [kAXSelectedRowsChangedNotification, kAXSelectedChildrenChangedNotification] {
        AXObserverAddNotification(observer, app, told as CFString, Unmanaged.passUnretained(holder).toOpaque())
    }
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(observer), .defaultMode)
    print("watching")
    CFRunLoopRunInMode(.defaultMode, args.count > 4 ? Double(args[4]) ?? 5 : 5, false)
case "focus":
    var made: AXObserver?
    let answer = AXObserverCreate(pid, { _, element, _, _ in print(name(element)) }, &made)
    guard answer == .success, let observer = made else { print("no observer: \(answer.rawValue)"); exit(5) }
    AXObserverAddNotification(observer, app, kAXFocusedUIElementChangedNotification as CFString, nil)
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(observer), .defaultMode)
    print("watching")
    CFRunLoopRunInMode(.defaultMode, args.count > 4 ? Double(args[4]) ?? 5 : 5, false)
case "walk":
    guard args.count > 5, var index = Int(args[4]), let steps = Int(args[5]) else { exit(2) }
    var most = 0
    var names: [String] = []
    func told(_ i: Int) -> AXUIElement? {
        var v: CFArray?
        return i >= 0 && AXUIElementCopyAttributeValues(holder, kAXRowsAttribute as CFString, i, 1, &v) == .success ? (v as? [AXUIElement])?.first : nil
    }
    func row(_ wanted: Int) -> AXUIElement? {
        for _ in 0..<250 {
            var count: CFIndex = 0
            AXUIElementGetAttributeValueCount(holder, kAXRowsAttribute as CFString, &count)
            most = max(most, count)
            if let first = told(0), let start = read(first, "AXIndex") as? Int, let found = told(wanted - start), read(found, "AXIndex") as? Int == wanted { return found }
            usleep(4_000)
        }
        return nil
    }
    while let found = row(index) {
        names.append(name(found))
        let inside = elements(found, kAXChildrenAttribute)?.first ?? found
        AXUIElementPerformAction(inside, "AXScrollToVisible" as CFString)
        if names.count > abs(steps) { break }
        index += steps < 0 ? -1 : 1
    }
    let walked: [String: Any] = ["names": names, "most": most, "count": read(holder, "AXRowCount") as? Int ?? -1]
    print(String(data: try! JSONSerialization.data(withJSONObject: walked, options: [.sortedKeys]), encoding: .utf8)!)
default:
    exit(2)
}
