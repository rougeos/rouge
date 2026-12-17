// caret: where AppKit draws the text insertion point, against the font's ascent and descent, for
// the fonts and sizes of our text fields and text area (kit/docs/caret.md).
//   swiftc caret.swift -o caret && ./caret [path to Inter-Regular.ttf]
// A window with a focused NSTextField per font and size, and NSTextViews with and without a fixed
// paragraph line height (as our text area sets one). For each it finds the insertion indicator
// view (NSTextInsertionIndicator) and prints its frame against the first line's baseline, in
// points: the caret's top above the baseline and its bottom below it, beside the font's ascender,
// descender, leading and default line height, and the line fragment's height.
import AppKit
import CoreText

if CommandLine.arguments.count > 1 {
  let url = URL(fileURLWithPath: CommandLine.arguments[1]) as CFURL
  var err: Unmanaged<CFError>?
  if !CTFontManagerRegisterFontsForURL(url, .process, &err) { print("could not register", CommandLine.arguments[1]) }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
print("backingScale", NSScreen.main?.backingScaleFactor ?? -1)

func font(_ family: String, _ size: CGFloat) -> NSFont {
  family == "system" ? .systemFont(ofSize: size) : (NSFont(name: family, size: size) ?? .systemFont(ofSize: size))
}

func indicator(in v: NSView) -> NSView? {
  if String(describing: type(of: v)).contains("InsertionIndicator") { return v }
  for s in v.subviews { if let f = indicator(in: s) { return f } }
  return nil
}

/// The first line's baseline in `tv`'s coordinates (TextKit 2, so the view is not switched to 1).
func baseline(_ tv: NSTextView) -> (y: CGFloat, fragH: CGFloat)? {
  guard let tlm = tv.textLayoutManager else { return nil }
  tlm.ensureLayout(for: tlm.documentRange)
  var out: (CGFloat, CGFloat)?
  tlm.enumerateTextLayoutFragments(from: tlm.documentRange.location, options: [.ensuresLayout]) { frag in
    if let line = frag.textLineFragments.first {
      let origin = frag.layoutFragmentFrame.origin
      let y = origin.y + line.typographicBounds.minY + line.glyphOrigin.y
      out = (y + tv.textContainerOrigin.y, line.typographicBounds.height)
    }
    return false
  }
  return out
}

let win = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 520, height: 640), styleMask: [.titled], backing: .buffered, defer: false)
win.title = "caret probe"
let root = NSView(frame: win.contentView!.bounds)
root.wantsLayer = true
win.contentView = root

struct Case { let name: String; let make: () -> (NSView, NSFont) }
var cases: [Case] = []
for fam in ["Inter", "system", "Menlo-Regular"] {
  for size: CGFloat in [11, 12, 13, 14, 18, 24, 36] {
    cases.append(Case(name: "field \(fam) \(Int(size))") {
      let f = NSTextField(string: "Hxgy")
      f.font = font(fam, size)
      f.frame = NSRect(x: 0, y: 0, width: 200, height: 24)
      return (f, f.font!)
    })
  }
  for lh: CGFloat in [0, 18] {
    cases.append(Case(name: "textview \(fam) 13 lh \(Int(lh))") {
      let tv = NSTextView(frame: NSRect(x: 0, y: 0, width: 200, height: 60))
      let fnt = font(fam, 13)
      let p = NSMutableParagraphStyle()
      if lh > 0 { p.minimumLineHeight = lh; p.maximumLineHeight = lh }
      tv.typingAttributes = [.font: fnt, .paragraphStyle: p]
      tv.textStorage?.setAttributedString(NSAttributedString(string: "Hxgy", attributes: [.font: fnt, .paragraphStyle: p]))
      tv.font = fnt
      return (tv, fnt)
    })
  }
}

var results: [String] = []
var i = 0
func next() {
  guard i < cases.count else {
    for r in results { print(r) }
    app.terminate(nil)
    return
  }
  let c = cases[i]; i += 1
  root.subviews.forEach { $0.removeFromSuperview() }
  let (v, fnt) = c.make()
  v.setFrameOrigin(NSPoint(x: 40, y: 300))
  root.addSubview(v)
  win.makeFirstResponder(v is NSTextField ? v : v)
  if let tv = v as? NSTextView { tv.setSelectedRange(NSRange(location: 2, length: 0)) }
  if let f = v as? NSTextField, let ed = f.currentEditor() as? NSTextView { ed.setSelectedRange(NSRange(location: 2, length: 0)) }
  DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) {
    let tv: NSTextView? = (v as? NSTextView) ?? ((v as? NSTextField)?.currentEditor() as? NSTextView)
    guard let tv, let ind = indicator(in: tv) ?? indicator(in: v), let b = baseline(tv) else {
      results.append("\(c.name): no indicator or baseline"); next(); return
    }
    // Both in the text view's coordinates (flipped: y grows down).
    let r = tv.convert(ind.frame, from: ind.superview)
    let top = b.y - r.minY, bottom = r.maxY - b.y
    let asc = fnt.ascender, desc = -fnt.descender, lead = fnt.leading
    let line = NSLayoutManager().defaultLineHeight(for: fnt)
    results.append(String(format: "%@: caret w %.2f h %.2f, top %.2f above baseline, bottom %.2f below | font ascender %.2f descender %.2f leading %.2f default line %.2f | fragment %.2f | caret x %.2f",
      c.name, r.width, r.height, top, bottom, asc, desc, lead, line, b.fragH, r.minX))
    // The ink: the indicator's layers drawn into a bitmap at 1x and 2x, in the indicator's
    // own coordinates (a margin around its frame), rows and columns with alpha above 10%.
    if let ind = ind as? NSTextInsertionIndicator { ind.displayMode = .visible }
    func dump(_ l: CALayer, _ d: Int) {
      results.append(String(repeating: "  ", count: d + 1) + "layer \(type(of: l)) frame \(l.frame) bounds \(l.bounds) radius \(l.cornerRadius) bg \(l.backgroundColor.map { "\($0)" } ?? "-") contents \(l.contents != nil)")
      for s in l.sublayers ?? [] { dump(s, d + 1) }
    }
    if let l = ind.layer { dump(l, 0) }
    for scale: CGFloat in [1, 2] {
      let m: CGFloat = 8, fw = ind.bounds.width + 2 * m, fh = ind.bounds.height + 2 * m
      let w = Int(fw * scale), h = Int(fh * scale)
      guard let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { continue }
      // Flip so y grows down, as the indicator (inside a flipped text view) has it.
      ctx.translateBy(x: 0, y: CGFloat(h)); ctx.scaleBy(x: scale, y: -scale)
      ctx.translateBy(x: m, y: m)
      ind.layer?.render(in: ctx)
      let p = ctx.data!.assumingMemoryBound(to: UInt8.self)
      var rows: [Int] = [], cols = Set<Int>()
      for y in 0..<h { for x in 0..<w where p[(y * w + x) * 4 + 3] > 25 { rows.append(y); cols.insert(x) } }
      // Row 0 of the bitmap is the top after the flip above (CGContext memory is top row first).
      if let a = rows.min(), let z = rows.max(), let c0 = cols.min(), let c1 = cols.max() {
        let topIn = CGFloat(a) / scale - m, botIn = CGFloat(z + 1) / scale - m
        // In the text view: the indicator's top plus these.
        results.append(String(format: "  ink @%.0fx: x %.2f..%.2f (w %.2f), y %.2f..%.2f in the indicator (h %.2f): top %.2f above baseline, bottom %.2f below",
          scale, CGFloat(c0) / scale - m, CGFloat(c1 + 1) / scale - m, CGFloat(c1 - c0 + 1) / scale, topIn, botIn, botIn - topIn,
          b.y - (r.minY + topIn), (r.minY + botIn) - b.y))
        var line = "  alpha column @\(Int(scale))x:"
        let cx = (c0 + c1) / 2
        for y in max(0, a - 2)...min(h - 1, z + 2) { line += " \(Int(p[(y * w + cx) * 4 + 3]) * 9 / 255)" }
        results.append(line)
      } else { results.append("  ink @\(Int(scale))x: none") }
    }
    next()
  }
}

win.makeKeyAndOrderFront(nil)
app.activate(ignoringOtherApps: true)
DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { next() }
app.run()
