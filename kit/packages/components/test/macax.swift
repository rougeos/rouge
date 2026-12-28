// macax: what assistive technology reads of an app on macOS, through the system's accessibility
// interface (AXUIElement), for description.py. macOS only.
//   macax PID      one JSON line an element of the process, depth-first: its role and subrole, and its
//                  title, whether it is enabled and whether it is modal, its description (where AppKit puts a name that is not a title), value and help (where it
//                  puts our description), each if it has one.
//   macax PID press HELP   presses the first element with that help, as assistive technology does;
//                  "pressed", or the system's answer. Exit status 4: there is none.
// Exit status 3: the system does not let this process read other apps (the Accessibility
// permission), so nothing can be said. It never asks for the permission.
import ApplicationServices
import Foundation

let args = CommandLine.arguments
guard args.count == 2 || (args.count == 4 && args[2] == "press"), let pid = Int32(args[1]) else {
    print("usage: macax PID [press HELP]")
    exit(2)
}
guard AXIsProcessTrusted() else { exit(3) }

func read(_ e: AXUIElement, _ name: String) -> CFTypeRef? {
    var v: CFTypeRef?
    return AXUIElementCopyAttributeValue(e, name as CFString, &v) == .success ? v : nil
}

func walk(_ e: AXUIElement, _ depth: Int) {
    var line: [String: Any] = ["depth": depth]
    for (key, name) in [("role", kAXRoleAttribute), ("subrole", kAXSubroleAttribute), ("title", kAXTitleAttribute), ("description", kAXDescriptionAttribute),
                        ("value", kAXValueAttribute), ("help", kAXHelpAttribute)] {
        if let s = read(e, name) as? String, !s.isEmpty { line[key] = s }
    }
    if let enabled = read(e, kAXEnabledAttribute) as? Bool { line["enabled"] = enabled }
    if let modal = read(e, kAXModalAttribute) as? Bool { line["modal"] = modal }
    let data = try! JSONSerialization.data(withJSONObject: line, options: [.sortedKeys])
    print(String(data: data, encoding: .utf8)!)
    // The menu bar is the system's, and long.
    if depth > 40 || line["role"] as? String == kAXMenuBarRole { return }
    for c in read(e, kAXChildrenAttribute) as? [AXUIElement] ?? [] { walk(c, depth + 1) }
}

func described(_ help: String, in e: AXUIElement, _ depth: Int = 0) -> AXUIElement? {
    if read(e, kAXHelpAttribute) as? String == help { return e }
    if depth > 40 || read(e, kAXRoleAttribute) as? String == kAXMenuBarRole { return nil }
    return (read(e, kAXChildrenAttribute) as? [AXUIElement] ?? []).lazy.compactMap { described(help, in: $0, depth + 1) }.first
}

let app = AXUIElementCreateApplication(pid)
if args.count == 4 {
    guard let e = described(args[3], in: app) else { exit(4) }
    let answer = AXUIElementPerformAction(e, kAXPressAction as CFString)
    print(answer == .success ? "pressed" : "\(answer.rawValue)")
} else {
    walk(app, 0)
}
