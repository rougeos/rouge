// Reads macOS's own cursors through AppKit's public API (each NSCursor's image and hot spot) and
// writes them as PNG files at 1x, 1.5x and 2x, with an index.json, into the folder given as the
// first argument. Used by the cursor review (kit/design/cursors.md) to show the system's set
// beside the open ones, on the owner's Mac only.
//
// Apple's artwork: the files this writes must never enter a tracked file, a commit, a branch or a
// CI artifact. Write them under the gitignored build/ folder only.
//
// Only public class properties of NSCursor are read. Kinds AppKit has no public cursor for
// (wait, progress, help, move, cell, all-scroll, the one-way and diagonal resizes before
// macOS 15) are listed in index.json as missing. No screen capture, no input, no settings.
//
//   DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
//     xcrun swiftc -O kit/design/cursors/macos-cursors.swift -o build/cursors/macos-cursors
//   build/cursors/macos-cursors build/cursors/macos
import AppKit

// Some system cursors (the arrow, the I-beam) are only loaded once the app object exists.
_ = NSApplication.shared

let out = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "macos-cursors")
try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)

// Our kind names (CSS's) and the public AppKit cursor for each.
var kinds: [(String, NSCursor?)] = [
  ("default", NSCursor.arrow),
  ("pointer", NSCursor.pointingHand),
  ("text", NSCursor.iBeam),
  ("vertical-text", NSCursor.iBeamCursorForVerticalLayout),
  ("crosshair", NSCursor.crosshair),
  ("grab", NSCursor.openHand),
  ("grabbing", NSCursor.closedHand),
  ("not-allowed", NSCursor.operationNotAllowed),
  ("no-drop", NSCursor.operationNotAllowed),
  ("copy", NSCursor.dragCopy),
  ("alias", NSCursor.dragLink),
  ("context-menu", NSCursor.contextualMenu),
  ("ew-resize", NSCursor.resizeLeftRight),
  ("ns-resize", NSCursor.resizeUpDown),
  ("n-resize", NSCursor.resizeUp),
  ("s-resize", NSCursor.resizeDown),
  ("e-resize", NSCursor.resizeRight),
  ("w-resize", NSCursor.resizeLeft),
]
if #available(macOS 15.0, *) {
  kinds += [
    ("col-resize", NSCursor.columnResize),
    ("row-resize", NSCursor.rowResize),
    ("zoom-in", NSCursor.zoomIn),
    ("zoom-out", NSCursor.zoomOut),
    ("nwse-resize", NSCursor.frameResize(position: .topLeft, directions: .all)),
    ("nesw-resize", NSCursor.frameResize(position: .topRight, directions: .all)),
    // macOS 15's frame cursors for the sides, which are what a window edge shows today.
    ("ew-resize-frame", NSCursor.frameResize(position: .right, directions: .all)),
    ("ns-resize-frame", NSCursor.frameResize(position: .top, directions: .all)),
  ]
}
let wanted = ["default", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text",
  "vertical-text", "alias", "copy", "move", "no-drop", "not-allowed", "grab", "grabbing", "all-scroll",
  "col-resize", "row-resize", "n-resize", "e-resize", "s-resize", "w-resize", "ne-resize", "nw-resize",
  "se-resize", "sw-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "zoom-in", "zoom-out"]

func png(_ image: NSImage, scale: CGFloat) -> (Data, Int, Int)? {
  let w = Int((image.size.width * scale).rounded(.up)), h = Int((image.size.height * scale).rounded(.up))
  guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8,
    samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
  else { return nil }
  rep.size = image.size
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  image.draw(in: NSRect(origin: .zero, size: image.size), from: .zero, operation: .copy, fraction: 1)
  NSGraphicsContext.restoreGraphicsState()
  guard let data = rep.representation(using: .png, properties: [:]) else { return nil }
  return (data, w, h)
}

var entries: [[String: Any]] = []
for (name, cursor) in kinds {
  guard let c = cursor else { continue }
  let img = c.image
  var e: [String: Any] = ["kind": name, "pt": [img.size.width, img.size.height], "hot": [c.hotSpot.x, c.hotSpot.y]]
  var files: [String: Any] = [:]
  for (label, s) in [("1x", 1.0), ("1.5x", 1.5), ("2x", 2.0)] as [(String, CGFloat)] {
    if let (data, w, h) = png(img, scale: s) {
      let file = "\(name)@\(label).png"
      try data.write(to: out.appendingPathComponent(file))
      files[label] = ["file": file, "px": [w, h]]
    }
  }
  e["files"] = files
  entries.append(e)
}
let have = Set(entries.map { $0["kind"] as! String })
let index: [String: Any] = [
  "os": ProcessInfo.processInfo.operatingSystemVersionString,
  "cursors": entries,
  "missing": wanted.filter { !have.contains($0) },
]
try JSONSerialization.data(withJSONObject: index, options: [.prettyPrinted, .sortedKeys])
  .write(to: out.appendingPathComponent("index.json"))
print("wrote \(entries.count) cursors to \(out.path); no public AppKit cursor for: \((index["missing"] as! [String]).joined(separator: " "))")
