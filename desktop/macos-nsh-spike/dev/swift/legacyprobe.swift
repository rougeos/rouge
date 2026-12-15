// Does overriding the old attribute-based accessibility methods change how AppKit answers for a
// view whose accessibility was set with the new setters? NSH's NshView does exactly that: it sets
// role, label and so on with `setAccessibilityRole:` etc., and overrides
// `accessibilityAttributeNames` and `accessibilityAttributeValue:` (calling super) to add one
// attribute. This builds two views that differ only in that override and prints how each answers
// both APIs. No window is shown; nothing leaves the process.
import AppKit

class Plain: NSView {}

class Overriding: NSView {
    override func accessibilityAttributeNames() -> [NSAccessibility.Attribute] {
        return super.accessibilityAttributeNames() + [NSAccessibility.Attribute(rawValue: "AXInvalid")]
    }
    override func accessibilityAttributeValue(_ attribute: NSAccessibility.Attribute) -> Any? {
        if attribute.rawValue == "AXInvalid" { return "false" }
        return super.accessibilityAttributeValue(attribute)
    }
}

_ = NSApplication.shared
let container = NSView(frame: NSRect(x: 0, y: 0, width: 300, height: 100))
let window = NSWindow(contentRect: container.frame, styleMask: [.titled], backing: .buffered, defer: true)
window.contentView = container
for (name, view) in [("plain", Plain(frame: NSRect(x: 0, y: 0, width: 100, height: 40)) as NSView),
                     ("overriding", Overriding(frame: NSRect(x: 120, y: 0, width: 100, height: 40)) as NSView)] {
    view.setAccessibilityElement(true)
    view.setAccessibilityRole(.button)
    view.setAccessibilityLabel("Button \(name)")
    view.setAccessibilityIdentifier("id-\(name)")
    container.addSubview(view)
    let attrRole = view.accessibilityAttributeValue(.role) as? String ?? "nil"
    let attrDesc = view.accessibilityAttributeValue(.description) as? String ?? "nil"
    let attrIgnored = view.accessibilityIsIgnored()
    print("\(name): method role=\(view.accessibilityRole()?.rawValue ?? "nil") isElement=\(view.isAccessibilityElement()) | attribute API role=\(attrRole) desc=\(attrDesc) ignored=\(attrIgnored) names=\(view.accessibilityAttributeNames().count)")
}
let legacyKids = (container.accessibilityAttributeValue(.children) as? [Any]) ?? []
print("container, attribute API children: \(legacyKids.map { String(describing: type(of: $0)) })")
let methodKids = container.accessibilityChildren() ?? []
print("container, method children: \(methodKids.map { String(describing: type(of: $0)) })")
