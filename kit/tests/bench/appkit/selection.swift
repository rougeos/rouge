// selection: where AppKit paints the text selection's highlight against the insertion point and
// the line's baseline, in a text field (one line) and in text views (several lines, at the font's
// own line height and at taller fixed line heights) (kit/docs/caret.md, "Selection").
//   swiftc selection.swift -o selection && ./selection [path to Inter-Regular.ttf]
// For each case it prints the caret's top and bottom about the baseline (the insertion indicator's
// frame, as caret.swift does), then selects text and reads the window's pixels (screencapture of
// the window) down a column through a selected space, and prints each run of highlight rows in
// points about the nearest line's baseline, so a stripe between two lines shows as two runs.
import AppKit
import CoreText

if CommandLine.arguments.count > 1 {
  let url = URL(fileURLWithPath: CommandLine.arguments[1]) as CFURL
  var err: Unmanaged<CFError>?
  if !CTFontManagerRegisterFontsForURL(url, .process, &err) { print("could not register", CommandLine.arguments[1]) }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let scale = NSScreen.main?.backingScaleFactor ?? 1
print("backingScale", scale)

func font(_ family: String, _ size: CGFloat) -> NSFont {
  family == "system" ? .systemFont(ofSize: size) : (NSFont(name: family, size: size) ?? .systemFont(ofSize: size))
}

func indicator(in v: NSView) -> NSView? {
  if String(describing: type(of: v)).contains("InsertionIndicator") { return v }
  for s in v.subviews { if let f = indicator(in: s) { return f } }
  return nil
}

func describeTree(_ v: NSView, _ tv: NSView, _ d: Int, _ out: inout [String]) {
  let n = String(describing: type(of: v))
  if d > 0 && (n.contains("Selection") || n.contains("Highlight") || n.contains("Background")) {
    let r = tv.convert(v.frame, from: v.superview)
    out.append(String(format: "    view %@ y %.2f..%.2f x %.2f..%.2f", n, r.minY, r.maxY, r.minX, r.maxX))
  }
  for s in v.subviews { describeTree(s, tv, d + 1, &out) }
}

/// Each line's baseline, top and bottom of its fragment, in `tv`'s coordinates (flipped).
func lines(_ tv: NSTextView) -> [(base: CGFloat, top: CGFloat, bottom: CGFloat)] {
  guard let tlm = tv.textLayoutManager else { return [] }
  tlm.ensureLayout(for: tlm.documentRange)
  var out: [(CGFloat, CGFloat, CGFloat)] = []
  tlm.enumerateTextLayoutFragments(from: tlm.documentRange.location, options: [.ensuresLayout]) { frag in
    let o = frag.layoutFragmentFrame.origin
    for line in frag.textLineFragments {
      let y0 = o.y + line.typographicBounds.minY + tv.textContainerOrigin.y
      out.append((y0 + line.glyphOrigin.y, y0, y0 + line.typographicBounds.height))
    }
    return true
  }
  return out
}

let win = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 420, height: 260), styleMask: [.titled], backing: .buffered, defer: false)
win.title = "selection probe"
let root = NSView(frame: win.contentView!.bounds)
win.contentView = root

struct Case { let name: String; let text: String; let caretAt: [Int]; let sel: NSRange; let probe: Int; let make: () -> (NSView, NSFont) }
var cases: [Case] = []
for (fam, sizes) in [("system", [11, 13]), ("Inter", [12, 13, 14])] as [(String, [CGFloat])] {
  for size in sizes {
    cases.append(Case(name: "field \(fam) \(Int(size))", text: "Hxgy Hxgy", caretAt: [2], sel: NSRange(location: 1, length: 6), probe: 4) {
      let f = NSTextField(string: "Hxgy Hxgy")
      f.font = font(fam, size)
      f.frame = NSRect(x: 0, y: 0, width: 220, height: size + 10)
      return (f, f.font!)
    })
  }
}
let para = "Hxgy Hxgy one\nHxgy Hxgy two\n\nHxgy Hxgy four"
for fam in ["system", "Inter"] {
  for lh: CGFloat in [0, 18, 24] {
    cases.append(Case(name: "textview \(fam) 13 lh \(Int(lh))", text: para, caretAt: [2, 16, 28, 30], sel: NSRange(location: 2, length: 38), probe: 4) {
      let tv = NSTextView(frame: NSRect(x: 0, y: 0, width: 220, height: 120))
      let fnt = font(fam, 13)
      let p = NSMutableParagraphStyle()
      if lh > 0 { p.minimumLineHeight = lh; p.maximumLineHeight = lh }
      tv.typingAttributes = [.font: fnt, .paragraphStyle: p]
      tv.textStorage?.setAttributedString(NSAttributedString(string: para, attributes: [.font: fnt, .paragraphStyle: p]))
      tv.font = fnt
      return (tv, fnt)
    })
  }
}

var results: [String] = []
var i = 0
let dir = FileManager.default.currentDirectoryPath

func capture() -> NSBitmapImageRep? {
  let path = "\(dir)/sel-\(i).png"
  let p = Process()
  p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
  p.arguments = ["-x", "-o", "-l", "\(win.windowNumber)", path]
  try? p.run(); p.waitUntilExit()
  guard let d = FileManager.default.contents(atPath: path) else { return nil }
  return NSBitmapImageRep(data: d)
}

func next() {
  guard i < cases.count else {
    for r in results { print(r) }
    app.terminate(nil)
    return
  }
  let c = cases[i]; i += 1
  root.subviews.forEach { $0.removeFromSuperview() }
  let (v, fnt) = c.make()
  v.setFrameOrigin(NSPoint(x: 40, y: 60))
  root.addSubview(v)
  win.makeFirstResponder(v)
  let tvOf: () -> NSTextView? = { (v as? NSTextView) ?? ((v as? NSTextField)?.currentEditor() as? NSTextView) }
  results.append(String(format: "%@: font ascender %.2f descender %.2f leading %.2f", c.name, fnt.ascender, -fnt.descender, fnt.leading))
  var k = 0
  func caretStep() {
    guard let tv = tvOf() else { results.append("  no text view"); next(); return }
    if k < c.caretAt.count {
      tv.setSelectedRange(NSRange(location: c.caretAt[k], length: 0)); k += 1
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
        let ls = lines(tv)
        if let ind = indicator(in: tv) ?? indicator(in: v) {
          let r = tv.convert(ind.frame, from: ind.superview)
          let mid = (r.minY + r.maxY) / 2
          if let (n, l) = ls.enumerated().min(by: { abs($0.1.base - mid) < abs($1.1.base - mid) }) {
            results.append(String(format: "  caret at %d: line %d, top %.2f above baseline, bottom %.2f below (line box %.2f above, %.2f below; y %.2f..%.2f)",
              c.caretAt[k - 1], n, l.base - r.minY, r.maxY - l.base, l.base - l.top, l.bottom - l.base, r.minY, r.maxY))
          }
        } else { results.append("  caret at \(c.caretAt[k - 1]): no indicator") }
        caretStep()
      }
      return
    }
    tv.setSelectedRange(c.sel)
    DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) {
      var tree: [String] = []
      describeTree(tv, tv, 0, &tree)
      results.append(contentsOf: tree)
      let ls = lines(tv)
      guard let img = capture() else { results.append("  no capture"); next(); return }
      // Column: the middle of the probe character (a space) on the first line, in window pixels.
      var probeX: CGFloat = 0
      if let tlm = tv.textLayoutManager, let start = tlm.location(tlm.documentRange.location, offsetBy: c.probe),
         let end = tlm.location(start, offsetBy: 1), let range = NSTextRange(location: start, end: end) {
        tlm.enumerateTextSegments(in: range, type: .standard, options: []) { _, rect, _, _ in probeX = rect.midX; return false }
      }
      let toWin = { (y: CGFloat) -> CGFloat in tv.convert(NSPoint(x: probeX + tv.textContainerOrigin.x, y: y), to: nil).y }
      let px = Int((tv.convert(NSPoint(x: probeX + tv.textContainerOrigin.x, y: 0), to: nil).x) * scale)
      let H = CGFloat(img.pixelsHigh) / scale
      // Background: the pixel well below the text.
      let bgY = Int((H - toWin(-8)) * scale)
      let bg = img.colorAt(x: px, y: max(0, min(img.pixelsHigh - 1, bgY)))
      func far(_ a: NSColor?, _ b: NSColor?) -> Bool {
        guard let a = a?.usingColorSpace(.sRGB), let b = b?.usingColorSpace(.sRGB) else { return false }
        return abs(a.redComponent - b.redComponent) + abs(a.greenComponent - b.greenComponent) + abs(a.blueComponent - b.blueComponent) > 0.08
      }
      var runs: [(Int, Int)] = []
      var start: Int? = nil
      let y0 = max(0, Int((H - toWin(-6)) * scale)), y1 = min(img.pixelsHigh - 1, Int((H - toWin(tv.bounds.height)) * scale))
      for y in min(y0, y1)...max(y0, y1) {
        let on = far(img.colorAt(x: px, y: y), bg)
        if on && start == nil { start = y }
        if !on, let s = start { runs.append((s, y)); start = nil }
      }
      if let s = start { runs.append((s, max(y0, y1) + 1)) }
      // Window pixel rows to text view y: window y (from the bottom) = H - row/scale.
      let tvY = { (row: Int) -> CGFloat in tv.convert(NSPoint(x: 0, y: H - CGFloat(row) / scale), from: nil).y }
      results.append(String(format: "  selection %d+%d, column at x %.1f, background %@", c.sel.location, c.sel.length, probeX, bg?.description ?? "-"))
      for (a, b) in runs {
        let ta = tvY(a), tb = tvY(b)
        if let (n, l) = ls.enumerated().min(by: { abs($0.1.base - (ta + tb) / 2) < abs($1.1.base - (ta + tb) / 2) }) {
          results.append(String(format: "    highlight y %.2f..%.2f (%.2f tall): near line %d, top %.2f above its baseline, bottom %.2f below (line box %.2f..%.2f)",
            ta, tb, tb - ta, n, l.base - ta, tb - l.base, l.top, l.bottom))
        }
      }
      for (n, l) in ls.enumerated() { results.append(String(format: "    line %d: box %.2f..%.2f baseline %.2f", n, l.top, l.bottom, l.base)) }
      next()
    }
  }
  DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { caretStep() }
}

win.makeKeyAndOrderFront(nil)
app.activate(ignoringOtherApps: true)
DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { next() }
app.run()
