// macpicture: a picture of one process's own windows as they stand on the screen, with nothing
// else in it (no other app's window, no desktop), for overlay_surfaces_mac.py. macOS 14 and later;
// the session must allow screen capture, and the reason is printed when it does not.
//   macpicture PID OUT.png             the on-screen windows of PID, menus included, 24 points
//                                      round them; prints the picture's size
//   macpicture PID OUT.png X Y W H     prints as well how light that rect of the screen is in it,
//                                      from 0 (black) to 1 (white)
import AppKit
import ImageIO
import ScreenCaptureKit

struct Refused: Error { let why: String }

let pid = Int32(CommandLine.arguments[1])!
let out = URL(fileURLWithPath: CommandLine.arguments[2])

/// The picture, and the rect of the screen it shows.
func picture() async throws -> (CGImage, CGRect) {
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
    return (try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config), around)
}

/// The mean lightness of the rect `r` of the screen in `image`, a picture of the rect `around`.
func lightness(_ image: CGImage, _ around: CGRect, _ r: CGRect) throws -> Double {
    let scale = CGFloat(image.width) / around.width
    let pixels = CGRect(x: (r.minX - around.minX) * scale, y: (r.minY - around.minY) * scale, width: r.width * scale, height: r.height * scale).integral
    guard let part = image.cropping(to: pixels),
          let gray = CGContext(data: nil, width: part.width, height: part.height, bitsPerComponent: 8, bytesPerRow: part.width,
                               space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)
    else { throw Refused(why: "\(r) is not in the picture") }
    gray.draw(part, in: CGRect(x: 0, y: 0, width: part.width, height: part.height))
    let bytes = UnsafeRawBufferPointer(start: gray.data, count: part.width * part.height)
    return Double(bytes.reduce(0) { $0 + Int($1) }) / Double(bytes.count) / 255
}

Task.detached {
    do {
        let (image, around) = try await picture()
        guard let file = CGImageDestinationCreateWithURL(out as CFURL, "public.png" as CFString, 1, nil) else { throw Refused(why: "\(out.path) cannot be written") }
        CGImageDestinationAddImage(file, image, nil)
        guard CGImageDestinationFinalize(file) else { throw Refused(why: "\(out.path) was not written") }
        var told = "\(image.width)x\(image.height)"
        let r = CommandLine.arguments.dropFirst(3).compactMap { Double($0) }
        if r.count == 4 {
            let light = try lightness(image, around, CGRect(x: r[0], y: r[1], width: r[2], height: r[3]))
            told += String(format: " %.2f", light)
        }
        print(told)
        exit(0)
    } catch {
        FileHandle.standardError.write("\(error)\n".data(using: .utf8)!)
        exit(1)
    }
}
dispatchMain()
