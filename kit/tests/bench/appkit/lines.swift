// lines: AppKit's line height for a font at each size (T212, kit/design/tokens.md, "macOS's line
// heights"). For each family and size it prints, in points:
//   default   NSLayoutManager's defaultLineHeight(for:), what AppKit gives a line of that font
//   textview  the distance between baselines of a three-line NSTextView (TextKit 2) at the font's
//             own line height, and the first line fragment's height
//   field     an NSTextField's line: its cell's height for one line less the cell's own insets
//   asc/desc  the font's ascender and descender, and the leading it declares
//   swiftc lines.swift -o lines && ./lines Inter.ttf CommitMono-VF.ttf
import AppKit
import CoreText

for path in CommandLine.arguments.dropFirst() {
  var err: Unmanaged<CFError>?
  if !CTFontManagerRegisterFontsForURL(URL(fileURLWithPath: path) as CFURL, .process, &err) { print("could not register", path) }
}
_ = NSApplication.shared
print("backingScale", NSScreen.main?.backingScaleFactor ?? 0, "macOS", ProcessInfo.processInfo.operatingSystemVersionString)

func font(_ family: String, _ size: CGFloat) -> NSFont? {
  switch family {
  case "system": return .systemFont(ofSize: size)
  case "system-mono": return .monospacedSystemFont(ofSize: size, weight: .regular)
  default:
    // By family: the variable files' PostScript names are not the family's.
    let f = NSFont(descriptor: NSFontDescriptor(fontAttributes: [.family: family]), size: size)
    return f?.familyName == family ? f : nil
  }
}

func textView(_ f: NSFont) -> (pitch: CGFloat, first: CGFloat) {
  let tv = NSTextView(frame: NSRect(x: 0, y: 0, width: 400, height: 300))
  tv.font = f
  tv.string = "Hxgy one\nHxgy two\nHxgy three"
  guard let tlm = tv.textLayoutManager else { return (0, 0) }
  tlm.ensureLayout(for: tlm.documentRange)
  var bases: [CGFloat] = [], heights: [CGFloat] = []
  tlm.enumerateTextLayoutFragments(from: tlm.documentRange.location, options: [.ensuresLayout]) { frag in
    for line in frag.textLineFragments {
      bases.append(frag.layoutFragmentFrame.origin.y + line.typographicBounds.minY + line.glyphOrigin.y)
      heights.append(line.typographicBounds.height)
    }
    return true
  }
  return (bases.count > 2 ? (bases[2] - bases[0]) / 2 : 0, heights.first ?? 0)
}

func field(_ f: NSFont) -> CGFloat {
  let t = NSTextField(string: "Hxgy")
  t.font = f
  t.isBezeled = false
  t.drawsBackground = false
  return t.cell!.cellSize(forBounds: NSRect(x: 0, y: 0, width: 400, height: 1000)).height
}

let lm = NSLayoutManager()
print("family size default textview-pitch textview-first field asc desc leading")
for (family, sizes) in [
  ("Inter Variable", [10, 11, 12, 13, 14, 15, 16, 18, 20, 24, 28, 36]),
  ("system", [11, 12, 13, 14, 16, 20]),
  ("CommitMonoV143", [11, 12, 13, 14]),
  ("system-mono", [11, 12, 13, 14]),
] as [(String, [CGFloat])] {
  for size in sizes {
    guard let f = font(family, size) else { print(family, size, "not found"); continue }
    let tv = textView(f)
    print(String(format: "%@ %.0f %.3f %.3f %.3f %.3f %.3f %.3f %.3f (%@)", family, size, lm.defaultLineHeight(for: f), tv.pitch, tv.first, field(f), f.ascender, f.descender, f.leading, f.fontName))
  }
}
