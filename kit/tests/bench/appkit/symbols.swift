// symbols: how AppKit rasterises its own symbols (SF Symbols through NSImage) at 1x and 2x, for
// comparing our icons at scale 1 (kit/docs/icons-at-1x.md).
//   swiftc symbols.swift -o symbols && ./symbols
// Each symbol is drawn black into a bitmap at 13, 14 and 16 pt, at scale 1 and 2, placed on whole
// points as a control places it. For each it prints two shares:
//   crisp   of the pixels the ink touches (alpha above 10%), the share at least 90% opaque;
//   fitted  of the places along each pixel row where the coverage changes class (clear, partial,
//           opaque), the share that go straight from clear to opaque or back: a vertical edge
//           that lies on the pixel grid.
// At 1x, 14 and 16 pt it also prints the alpha as a digit map (. clear, 0 to 9 by tenths), and it
// prints the screens' backing scale, so a run says whether the display itself is at 1x.
import AppKit

let names = ["plus", "xmark", "checkmark", "folder", "folder.fill", "calendar", "square.and.arrow.up",
             "square.and.arrow.up.fill", "doc.on.doc", "doc.on.doc.fill", "trash", "star", "magnifyingglass", "sidebar.left"]
let sizes: [CGFloat] = [13, 14, 16]
print("backingScale", NSScreen.main?.backingScaleFactor ?? -1)
for s in NSScreen.screens { print("screen", s.frame, "scale", s.backingScaleFactor) }

func render(_ name: String, _ pt: CGFloat, _ scale: CGFloat) -> (w: Int, h: Int, a: [UInt8])? {
  guard let base = NSImage(systemSymbolName: name, accessibilityDescription: nil) else { return nil }
  let img = base.withSymbolConfiguration(.init(pointSize: pt, weight: .regular)) ?? base
  let box = CGFloat(ceil(pt * 1.5))
  let w = Int(box * scale), h = Int(box * scale)
  guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8,
    samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: w * 4, bitsPerPixel: 32) else { return nil }
  rep.size = NSSize(width: box, height: box)
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  let sz = img.size
  // Placed on whole points, as a control would place it.
  let r = NSRect(x: floor((box - sz.width) / 2), y: floor((box - sz.height) / 2), width: sz.width, height: sz.height)
  NSColor.black.set()
  img.isTemplate = true
  img.draw(in: r)
  NSGraphicsContext.restoreGraphicsState()
  var a = [UInt8](repeating: 0, count: w * h)
  let p = rep.bitmapData!
  for i in 0..<(w * h) { a[i] = p[i * 4 + 3] }
  return (w, h, a)
}

for name in names {
  for pt in sizes {
    for scale in [CGFloat(1), 2] {
      guard let (w, h, a) = render(name, pt, scale) else { print(name, "missing"); continue }
      var touched = 0, crisp = 0
      for v in a where v > 25 { touched += 1; if v >= 230 { crisp += 1 } }
      var edges = 0, fitted = 0
      for y in 0..<h { for x in 1..<w {
        let l = Int(a[y * w + x - 1]), c = Int(a[y * w + x])
        if (l < 25) != (c < 25) || (l >= 230) != (c >= 230) { edges += 1; if (l < 25 && c >= 230) || (l >= 230 && c < 25) { fitted += 1 } }
      } }
      print(String(format: "%@ %.0fpt @%.0fx: crisp %.2f, fitted edges %.2f (%d px touched)", name, pt, scale, Double(crisp) / Double(max(touched, 1)), Double(fitted) / Double(max(edges, 1)), touched))
      if scale == 1 && (pt == 14 || pt == 16) {
        var minX = w, maxX = 0, minY = h, maxY = 0
        for y in 0..<h { for x in 0..<w where a[y * w + x] > 0 { minX = min(minX, x); maxX = max(maxX, x); minY = min(minY, y); maxY = max(maxY, y) } }
        if minX <= maxX { for y in minY...maxY {
          var line = "  "
          for x in minX...maxX { let v = Int(a[y * w + x]); line += v == 0 ? "." : String(min(9, v * 10 / 256)) }
          print(line)
        } }
      }
    }
  }
}
print("done")
