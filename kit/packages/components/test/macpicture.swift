// macpicture: a picture of one process's own windows as they stand on the screen, with nothing
// else in it (no other app's window, no desktop), for overlay_surfaces_mac.py. macOS 14 and later;
// the session must allow screen capture, and the reason is printed when it does not.
//   macpicture PID OUT.png     the on-screen windows of PID, menus included, 24 points round them
import AppKit
import ImageIO
import ScreenCaptureKit

struct Refused: Error { let why: String }

let pid = Int32(CommandLine.arguments[1])!
let out = URL(fileURLWithPath: CommandLine.arguments[2])

func picture() async throws -> CGImage {
    let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
    let own = content.windows.filter { $0.owningApplication?.processID == pid }
    guard let first = own.first else { throw Refused(why: "no window of \(pid) on screen") }
    guard let display = content.displays.first(where: { $0.frame.intersects(first.frame) }) else { throw Refused(why: "its window is on no display") }
    let around = own.reduce(CGRect.null) { $0.union($1.frame) }.insetBy(dx: -24, dy: -24).intersection(display.frame)
    let filter = SCContentFilter(display: display, including: own)
    let config = SCStreamConfiguration()
    config.sourceRect = around.offsetBy(dx: -display.frame.minX, dy: -display.frame.minY)
    config.width = Int(around.width * CGFloat(filter.pointPixelScale))
    config.height = Int(around.height * CGFloat(filter.pointPixelScale))
    config.showsCursor = false
    return try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
}

Task.detached {
    do {
        let image = try await picture()
        guard let file = CGImageDestinationCreateWithURL(out as CFURL, "public.png" as CFString, 1, nil) else { throw Refused(why: "\(out.path) cannot be written") }
        CGImageDestinationAddImage(file, image, nil)
        guard CGImageDestinationFinalize(file) else { throw Refused(why: "\(out.path) was not written") }
        print("\(image.width)x\(image.height)")
        exit(0)
    } catch {
        FileHandle.standardError.write("\(error)\n".data(using: .utf8)!)
        exit(1)
    }
}
dispatchMain()
