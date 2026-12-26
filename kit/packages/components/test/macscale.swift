// The main display's scale, and another it offers, for test/display_scale_mac.py (T762).
//
// Prints one line, `<scale now> <other>`: the pixels a point of the display's mode, and those of
// the first of its modes whose scale is another (`none`: it offers one scale only). A line on
// standard input then switches the display to that mode, answered by `switched` or `refused`. The
// system puts the mode back when this program ends, however it ends: that is its rule for a mode
// set this way.
//
// It changes the display of the machine it runs on: for the workflow's machine, not a person's.
import AppKit

func scale(_ mode: CGDisplayMode) -> Double { Double(mode.pixelWidth) / Double(mode.width) }

let display = CGMainDisplayID()
guard let now = CGDisplayCopyDisplayMode(display) else {
  print("no display")
  exit(2)
}
let all = [kCGDisplayShowDuplicateLowResolutionModes: true] as CFDictionary
let modes = (CGDisplayCopyAllDisplayModes(display, all) as? [CGDisplayMode]) ?? []
// Room for the app's window and the menu bar.
let other = modes.first { scale($0) != scale(now) && $0.isUsableForDesktopGUI() && $0.width >= 640 && $0.height >= 480 }
print(scale(now), other.map { String(scale($0)) } ?? "none")
fflush(stdout)
if readLine() != nil, let other {
  print(CGDisplaySetDisplayMode(display, other, nil) == .success ? "switched" : "refused")
  fflush(stdout)
  _ = readLine()
}
