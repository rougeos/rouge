// A plain AppKit window (a label, a button, a text field), as a control for the accessibility
// server checks: run it with the same inserted libraries and policies as the NSH demo, to tell
// what is NSH's from what is this machine's (a window behind others, a background policy).
import AppKit

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let window = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 480, height: 240),
                      styleMask: [.titled, .closable], backing: .buffered, defer: false)
window.title = "Plain AppKit"
let stack = NSStackView(views: [
    NSTextField(labelWithString: "A label"),
    NSButton(title: "A button", target: nil, action: nil),
    NSTextField(string: "A text field"),
])
stack.orientation = .vertical
stack.frame = NSRect(x: 20, y: 20, width: 440, height: 200)
window.contentView?.addSubview(stack)
window.makeKeyAndOrderFront(nil)
app.activate()
DispatchQueue.main.asyncAfter(deadline: .now() + 20) { exit(0) }
app.run()
