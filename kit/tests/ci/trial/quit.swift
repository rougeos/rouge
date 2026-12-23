// Trial only (T1034): asks a process to quit again and again until the request is sent, and prints
// what the system said of it each time.
import AppKit
let pid = Int32(CommandLine.arguments[1])!, start = Date()
let ms = { Int(Date().timeIntervalSince(start) * 1000) }
var last = ""
while ms() < 5000 {
    let app = NSRunningApplication(processIdentifier: pid)
    let finished = app?.isFinishedLaunching, sent = app?.terminate()
    let now = "known=\(app != nil) finished=\(finished.map(String.init) ?? "-") sent=\(sent.map(String.init) ?? "-")"
    if now != last { print("\(ms())ms \(now)", terminator: "; "); last = now }
    if sent == true { break }
    RunLoop.current.run(until: Date().addingTimeInterval(0.01))
}
print()
