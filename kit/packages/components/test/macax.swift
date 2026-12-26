// macax: what assistive technology reads of an app on macOS, through the system's accessibility
// interface (AXUIElement), for description.py. macOS only.
//   macax PID      one JSON line an element of the process, depth-first: its role and subrole, and its
//                  title, whether it is enabled, its description (where AppKit puts a name that is not a title), value and help (where it
//                  puts our description), each if it has one.
// Exit status 3: the system does not let this process read other apps (the Accessibility
// permission), so nothing can be said. It never asks for the permission.
import ApplicationServices
import Foundation

guard CommandLine.arguments.count == 2, let pid = Int32(CommandLine.arguments[1]) else {
    print("usage: macax PID")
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
    let data = try! JSONSerialization.data(withJSONObject: line, options: [.sortedKeys])
    print(String(data: data, encoding: .utf8)!)
    // The menu bar is the system's, and long.
    if depth > 40 || line["role"] as? String == kAXMenuBarRole { return }
    for c in read(e, kAXChildrenAttribute) as? [AXUIElement] ?? [] { walk(c, depth + 1) }
}

walk(AXUIElementCreateApplication(pid), 0)
