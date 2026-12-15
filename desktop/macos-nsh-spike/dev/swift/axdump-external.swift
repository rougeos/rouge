// Dumps another process's windows through the public AX API, as VoiceOver and Voice Control see
// them. Needs the calling app (the terminal) to be trusted for Accessibility already; it never
// prompts (AXIsProcessTrusted has no prompt). The menu bar is skipped (it lists recent items).
//
//   axdump-external PID [MAX_DEPTH]   -> one line per element on stdout, JSON on fd 3 if open
import ApplicationServices
import Foundation

guard CommandLine.arguments.count > 1, let pid = Int32(CommandLine.arguments[1]) else {
    FileHandle.standardError.write("usage: axdump-external PID [MAX_DEPTH]\n".data(using: .utf8)!)
    exit(2)
}
let maxDepth = CommandLine.arguments.count > 2 ? Int(CommandLine.arguments[2]) ?? 40 : 40
if !AXIsProcessTrusted() {
    print("not trusted for Accessibility: grant the terminal Accessibility in System Settings > Privacy & Security")
    exit(1)
}
let app = AXUIElementCreateApplication(pid)
AXUIElementSetMessagingTimeout(app, 5)

func attr(_ e: AXUIElement, _ name: String) -> AnyObject? {
    var v: AnyObject?
    let err = AXUIElementCopyAttributeValue(e, name as CFString, &v)
    return err == .success ? v : nil
}
func names(_ e: AXUIElement) -> [String] {
    var v: CFArray?
    return AXUIElementCopyAttributeNames(e, &v) == .success ? (v as? [String] ?? []) : []
}
func paramNames(_ e: AXUIElement) -> [String] {
    var v: CFArray?
    return AXUIElementCopyParameterizedAttributeNames(e, &v) == .success ? (v as? [String] ?? []) : []
}
func actions(_ e: AXUIElement) -> [String] {
    var v: CFArray?
    return AXUIElementCopyActionNames(e, &v) == .success ? (v as? [String] ?? []) : []
}
func settable(_ e: AXUIElement, _ n: String) -> Bool {
    var b: DarwinBoolean = false
    return AXUIElementIsAttributeSettable(e, n as CFString, &b) == .success && b.boolValue
}
func describe(_ v: AnyObject?) -> Any {
    guard let v = v else { return NSNull() }
    if let s = v as? String { return s.count > 120 ? String(s.prefix(120)) + "…" : s }
    if let n = v as? NSNumber { return n }
    if CFGetTypeID(v) == AXValueGetTypeID() {
        let ax = v as! AXValue
        switch AXValueGetType(ax) {
        case .cgPoint: var p = CGPoint.zero; AXValueGetValue(ax, .cgPoint, &p); return "point(\(Int(p.x)),\(Int(p.y)))"
        case .cgSize: var s = CGSize.zero; AXValueGetValue(ax, .cgSize, &s); return "size(\(Int(s.width)),\(Int(s.height)))"
        case .cgRect: var r = CGRect.zero; AXValueGetValue(ax, .cgRect, &r); return "rect(\(Int(r.origin.x)),\(Int(r.origin.y)),\(Int(r.width)),\(Int(r.height)))"
        case .cfRange: var r = CFRange(); AXValueGetValue(ax, .cfRange, &r); return "range(\(r.location),\(r.length))"
        default: return "axvalue"
        }
    }
    if let a = v as? [AnyObject] { return "array(\(a.count))" }
    if CFGetTypeID(v) == AXUIElementGetTypeID() { return "element" }
    if let a = v as? NSAttributedString { return "attributed(\(a.string.prefix(60)))" }
    return String(describing: type(of: v))
}

var lines: [String] = []
var records: [[String: Any]] = []
func walk(_ e: AXUIElement, _ depth: Int) {
    let role = attr(e, "AXRole") as? String ?? ""
    if role == "AXMenuBar" { return }
    var rec: [String: Any] = ["depth": depth]
    var attrs: [String: Any] = [:]
    for n in names(e) where !["AXChildren", "AXParent", "AXWindow", "AXTopLevelUIElement", "AXChildrenInNavigationOrder", "AXVisibleChildren"].contains(n) {
        attrs[n] = describe(attr(e, n))
    }
    rec["attributes"] = attrs
    rec["settable"] = names(e).filter { settable(e, $0) }
    rec["parameterized"] = paramNames(e)
    rec["actions"] = actions(e)
    let kids = attr(e, "AXChildren") as? [AXUIElement] ?? []
    rec["children"] = kids.count
    // Sample the text parameterised attributes on text roles.
    if role == "AXTextField" || role == "AXTextArea" {
        var samples: [String: Any] = [:]
        var r = CFRange(location: 0, length: 3)
        let rv = AXValueCreate(.cfRange, &r)!
        for p in ["AXStringForRange", "AXBoundsForRange", "AXAttributedStringForRange"] where paramNames(e).contains(p) {
            var out: AnyObject?
            let err = AXUIElementCopyParameterizedAttributeValue(e, p as CFString, rv, &out)
            samples[p] = err == .success ? describe(out) : "error \(err.rawValue)"
        }
        for p in ["AXLineForIndex", "AXRangeForLine"] where paramNames(e).contains(p) {
            var out: AnyObject?
            let err = AXUIElementCopyParameterizedAttributeValue(e, p as CFString, NSNumber(value: 0), &out)
            samples[p] = err == .success ? describe(out) : "error \(err.rawValue)"
        }
        rec["text_samples"] = samples
    }
    records.append(rec)
    func s(_ k: String) -> String { if let v = attrs[k], !(v is NSNull) { return "\(v)" } else { return "" } }
    var line = String(repeating: "  ", count: depth) + role
    if !s("AXSubrole").isEmpty { line += "/" + s("AXSubrole") }
    for (k, l) in [("AXIdentifier", "id"), ("AXTitle", "title"), ("AXDescription", "desc"), ("AXValue", "value")] where !s(k).isEmpty {
        line += " \(l)=\"\(s(k).prefix(50))\""
    }
    let acts = actions(e).map { $0.replacingOccurrences(of: "AX", with: "") }
    if !acts.isEmpty { line += " actions=[\(acts.joined(separator: ","))]" }
    let set = (rec["settable"] as! [String]).map { $0.replacingOccurrences(of: "AX", with: "") }
    if !set.isEmpty { line += " settable=[\(set.joined(separator: ","))]" }
    let np = (rec["parameterized"] as! [String]).count
    if np > 0 { line += " params=\(np)" }
    if let ts = rec["text_samples"] { line += " samples=\(ts)" }
    lines.append(line)
    if depth < maxDepth { for k in kids.prefix(80) { walk(k, depth + 1) } }
    if kids.count > 80 { lines.append(String(repeating: "  ", count: depth + 1) + "… \(kids.count - 80) more children") }
}
var wins = attr(app, "AXWindows") as? [AXUIElement] ?? []
// Windows on another Space are not in AXWindows; the app's children still list them (the menu
// bar is skipped: it lists the user's recent items).
if wins.isEmpty {
    wins = (attr(app, "AXChildren") as? [AXUIElement] ?? []).filter { (attr($0, "AXRole") as? String) == "AXWindow" }
}
lines.append("windows: \(wins.count) (AXWindows: \((attr(app, "AXWindows") as? [AXUIElement] ?? []).count))")
for w in wins { walk(w, 0) }
if let f = attr(app, "AXFocusedUIElement") {
    let fe = f as! AXUIElement
    lines.append("focused: \(attr(fe, "AXRole") as? String ?? "") id=\(attr(fe, "AXIdentifier") as? String ?? "")")
}
print(lines.joined(separator: "\n"))
if let data = try? JSONSerialization.data(withJSONObject: records, options: [.prettyPrinted]) {
    let fh = FileHandle(fileDescriptor: 3, closeOnDealloc: false)
    _ = try? fh.write(contentsOf: data)
}
