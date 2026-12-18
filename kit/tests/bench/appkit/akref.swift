// akref: a plain AppKit NSScrollView (overlay scroller) for comparing scrolling frame by frame.
//   akref OUT.jsonl [--rows N] [--horizontal] [--nested] [--x X --y Y --w W --h H] [--seconds S] [--light | --dark]
//         [--font PT] [--title T] [--beside] [--both [--free] [--startx X] [--cw W --ch H] [--elastic auto]
//         [--grow-at T --gw W --gh H] [--resize-at T --rw W --rh H]]
// --both: one view that scrolls both ways over a grid of 100-point cells, N by N (--rows), both scrollers,
// stretching at every edge; locked to a gesture's dominant axis (AppKit's default, usesPredominantAxisScrolling)
// unless --free. --cw and --ch: the document's size in points instead (a document smaller than the
// view on an axis); --elastic auto: both elasticities left automatic, AppKit's default, instead of allowed.
// --grow-at: the document takes the size --gw by --gh T seconds after the window opens; --resize-at: the
// window's content takes --rw by --rh.
// The frame lines of --both also carry the horizontal scroller's knob ("hknob", "himp").
// --beside: for a person to feel it next to another window (kit/apps/canvas/dev/open-appkit-ref): the window
// floats above the others, can be closed, and does not take the keyboard when it opens.
// Writes JSON lines on the system-uptime clock (the clock of NSEvent.timestamp):
//   {"k":"ev","t":arrival,"hw":event timestamp,"dx","dy","precise","phase","momentum"}  every scroll event
//   {"k":"fr","t":frame time,"target":target present time,"x","y","knob":[x,y,w,h,alpha],"imp":[knobAlpha,trackAlpha,expanded]}
//     at every display-link frame where the offset or the scroller changed
// The window sits at X,Y (top-left, global points) and prints {"ready": ...} with its frame.
import AppKit
import QuartzCore

setvbuf(stdout, nil, _IOLBF, 0)
var argv = Array(CommandLine.arguments.dropFirst())
let outPath = argv.removeFirst()
func opt(_ n: String, _ d: Double) -> Double { if let i = argv.firstIndex(of: n), i + 1 < argv.count { return Double(argv[i + 1])! }; return d }
let rows = Int(opt("--rows", 300)), horizontal = argv.contains("--horizontal"), nested = argv.contains("--nested")
let both = argv.contains("--both"), free = argv.contains("--free")
let W = opt("--w", 400), H = opt("--h", 600), X = opt("--x", 100), Y = opt("--y", 100), seconds = opt("--seconds", 600)
let fontSize = CGFloat(opt("--font", 13)), beside = argv.contains("--beside")
let title: String = { if let i = argv.firstIndex(of: "--title"), i + 1 < argv.count { return argv[i + 1] }; return "akref" }()
let out = FileHandle(forWritingAtPath: { FileManager.default.createFile(atPath: outPath, contents: nil); return outPath }())!
func emit(_ d: [String: Any]) { out.write(try! JSONSerialization.data(withJSONObject: d)); out.write("\n".data(using: .utf8)!) }
func up() -> Double { ProcessInfo.processInfo.systemUptime }

final class Flipped: NSView { override var isFlipped: Bool { true } }
final class Recording: NSScrollView {
    var tag_ = "outer"
    override func scrollWheel(with e: NSEvent) {
        emit(["k": "ev", "sv": tag_, "t": up(), "hw": e.timestamp, "dx": Double(e.scrollingDeltaX), "dy": Double(e.scrollingDeltaY),
              "precise": e.hasPreciseScrollingDeltas, "phase": Int(e.phase.rawValue), "momentum": Int(e.momentumPhase.rawValue)])
        super.scrollWheel(with: e)
    }
}

// --beside follows the system's appearance (the measurements keep their fixed light rows).
func darkRows() -> Bool { beside && NSApplication.shared.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua }
func list(_ frame: NSRect, _ n: Int, _ horiz: Bool, _ tag: String) -> Recording {
    let dark = darkRows()
    let sv = Recording(frame: frame); sv.tag_ = tag
    sv.scrollerStyle = .overlay
    sv.hasVerticalScroller = !horiz; sv.hasHorizontalScroller = horiz
    sv.verticalScrollElasticity = horiz ? .none : .allowed
    sv.horizontalScrollElasticity = horiz ? .allowed : .none
    sv.drawsBackground = true; sv.backgroundColor = dark ? NSColor(white: 0.12, alpha: 1) : .white
    let len = CGFloat(n) * 28
    let doc = Flipped(frame: horiz ? NSRect(x: 0, y: 0, width: len, height: frame.height) : NSRect(x: 0, y: 0, width: frame.width, height: len))
    for i in 0..<n {
        let r = horiz ? NSRect(x: CGFloat(i) * 28, y: 0, width: 28, height: frame.height) : NSRect(x: 0, y: CGFloat(i) * 28, width: frame.width, height: 28)
        let v = NSView(frame: r); v.wantsLayer = true
        v.layer?.backgroundColor = (i % 2 == 0 ? NSColor(white: dark ? 0.17 : 0.93, alpha: 1) : (dark ? NSColor(white: 0.12, alpha: 1) : NSColor.white)).cgColor
        if !horiz {
            let l = NSTextField(labelWithString: "Row \(i + 1)"); l.font = .systemFont(ofSize: fontSize); l.frame = NSRect(x: 12, y: 5, width: 200, height: 18)
            v.addSubview(l)
        }
        doc.addSubview(v)
    }
    sv.documentView = doc
    return sv
}

// A view that scrolls both ways: n by n cells of 100 points, a checkerboard labelled with each cell's column and row.
func grid(_ frame: NSRect, _ n: Int) -> Recording {
    let sv = Recording(frame: frame)
    sv.scrollerStyle = .overlay
    sv.hasVerticalScroller = true; sv.hasHorizontalScroller = true
    let elastic: NSScrollView.Elasticity = argv.firstIndex(of: "--elastic").map { argv[$0 + 1] } == "auto" ? .automatic : .allowed
    sv.verticalScrollElasticity = elastic; sv.horizontalScrollElasticity = elastic
    sv.usesPredominantAxisScrolling = !free
    sv.drawsBackground = true; sv.backgroundColor = .white
    let cw = opt("--cw", Double(n) * 100), ch = opt("--ch", Double(n) * 100)
    let doc = Flipped(frame: NSRect(x: 0, y: 0, width: cw, height: ch))
    for c in 0..<Int((cw / 100).rounded(.up)) { for r in 0..<Int((ch / 100).rounded(.up)) {
        let v = NSView(frame: NSRect(x: CGFloat(c) * 100, y: CGFloat(r) * 100, width: 100, height: 100)); v.wantsLayer = true
        v.layer?.backgroundColor = ((c + r) % 2 == 0 ? NSColor(white: 0.93, alpha: 1) : NSColor.white).cgColor
        let l = NSTextField(labelWithString: "\(c),\(r)"); l.font = .systemFont(ofSize: fontSize); l.frame = NSRect(x: 8, y: 8, width: 80, height: 18)
        v.addSubview(l); doc.addSubview(v)
    } }
    sv.documentView = doc
    return sv
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
// --light or --dark: this app's appearance, whatever the system's.
if argv.contains("--light") { app.appearance = NSAppearance(named: .aqua) }
if argv.contains("--dark") { app.appearance = NSAppearance(named: .darkAqua) }
let sh = NSScreen.screens[0].frame.height
let win = NSWindow(contentRect: NSRect(x: X, y: sh - Y - H, width: W, height: H), styleMask: beside ? [.titled, .closable] : [.titled], backing: .buffered, defer: false)
win.title = title
if beside { win.level = .floating; win.isReleasedWhenClosed = false }
let outer = both ? grid(win.contentView!.bounds, rows) : list(win.contentView!.bounds, rows, horizontal, "outer")
outer.autoresizingMask = [.width, .height]
win.contentView!.addSubview(outer)
var inner: Recording? = nil
if nested {
    // A horizontal strip inside the vertical list, at rows 4..9 (y 112..280).
    let strip = list(NSRect(x: 0, y: 112, width: W, height: 168), 60, true, "inner")
    outer.documentView!.addSubview(strip); inner = strip
}
if beside { win.orderFrontRegardless() } else { win.makeKeyAndOrderFront(nil); app.activate(ignoringOtherApps: true) }
let startAt = opt("--start", 0)
let startX = opt("--startx", 0)
if startAt != 0 || startX != 0 {
    outer.contentView.scroll(to: both ? NSPoint(x: startX, y: startAt) : horizontal ? NSPoint(x: startAt, y: 0) : NSPoint(x: 0, y: startAt))
    outer.reflectScrolledClipView(outer.contentView)
}

var last: [Double] = []
func knob(_ s: NSScroller?) -> [Double] {
    guard let s, !s.isHidden else { return [] }
    let r = s.convert(s.rect(for: .knob), to: nil)
    return [Double(r.minX), Double(r.minY), Double(r.width), Double(r.height), Double(s.alphaValue)]
}
// The overlay scroller's fade lives in its implementation object (NSScrollerImp), not in the
// view's alphaValue: knobAlpha, trackAlpha and whether it is expanded (the pointer over it).
func imp(_ s: NSScroller?) -> [Double] {
    guard let s, s.responds(to: NSSelectorFromString("scrollerImp")),
          let i = s.perform(NSSelectorFromString("scrollerImp"))?.takeUnretainedValue() as? NSObject else { return [] }
    var v: [Double] = []
    for k in ["knobAlpha", "trackAlpha"] {
        if i.responds(to: NSSelectorFromString(k)), let n = i.value(forKey: k) as? NSNumber { v.append(n.doubleValue) } else { v.append(-1) }
    }
    if i.responds(to: NSSelectorFromString("isExpanded")), let n = i.value(forKey: "expanded") as? NSNumber { v.append(n.doubleValue) } else { v.append(-1) }
    return v
}
final class Tick: NSObject {
    @objc func tick(_ l: CADisplayLink) {
        let o = outer.contentView.bounds.origin
        let s = horizontal ? outer.horizontalScroller : outer.verticalScroller
        var v = [Double(o.x), Double(o.y)] + knob(s) + imp(s)
        var d: [String: Any] = ["k": "fr", "t": up(), "ts": l.timestamp, "target": l.targetTimestamp, "x": Double(o.x), "y": Double(o.y), "knob": knob(s), "imp": imp(s)]
        if both { d["hknob"] = knob(outer.horizontalScroller); d["himp"] = imp(outer.horizontalScroller); v += knob(outer.horizontalScroller) + imp(outer.horizontalScroller) }
        if let i = inner { let io = i.contentView.bounds.origin; d["ix"] = Double(io.x); v.append(Double(io.x)) }
        if v != last { emit(d); last = v }
    }
}
final class Closer: NSObject, NSWindowDelegate { func windowWillClose(_ n: Notification) { out.synchronizeFile(); app.terminate(nil) } }
let closer = Closer()
if beside { win.delegate = closer }
let tick = Tick()
let link = win.contentView!.displayLink(target: tick, selector: #selector(Tick.tick(_:)))
link.add(to: .main, forMode: .common)
if both, opt("--grow-at", 0) > 0 {
    DispatchQueue.main.asyncAfter(deadline: .now() + opt("--grow-at", 0)) {
        outer.documentView!.setFrameSize(NSSize(width: opt("--gw", 1000), height: opt("--gh", 1000)))
        emit(["k": "grow", "t": up()])
    }
}
if opt("--resize-at", 0) > 0 {
    DispatchQueue.main.asyncAfter(deadline: .now() + opt("--resize-at", 0)) {
        win.setContentSize(NSSize(width: opt("--rw", W), height: opt("--rh", H)))
        emit(["k": "resize", "t": up()])
    }
}
let f = win.frame
print("{\"ready\": true, \"x\": \(f.minX), \"y\": \(sh - f.maxY), \"w\": \(f.width), \"h\": \(f.height), \"content_top\": \(sh - f.maxY + (f.height - H))}")
DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { app.terminate(nil) }
signal(SIGTERM, SIG_IGN)
let term = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
term.setEventHandler { out.synchronizeFile(); app.terminate(nil) }
term.resume()
app.run()
