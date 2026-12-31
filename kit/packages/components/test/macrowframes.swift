// macrowframes: the color at one point of a process's window in every picture the window server has
// of it, as it changes, for row_menu_mac.py (T2863). macOS 14 and later; needs screen capture.
//   macrowframes PID X Y     X Y in points from the window's top left, title bar included. One line a
//                            picture until killed: wall-clock ms and rrggbb. A menu the system shows
//                            is another window and is not in the picture.
import AppKit
import CoreMedia
import ScreenCaptureKit

setbuf(stdout, nil)
let pid = Int32(CommandLine.arguments[1])!
let (atX, atY) = (Double(CommandLine.arguments[2])!, Double(CommandLine.arguments[3])!)

final class Pictures: NSObject, SCStreamOutput, SCStreamDelegate {
    func stream(_ stream: SCStream, didOutputSampleBuffer sample: CMSampleBuffer, of type: SCStreamOutputType) {
        guard let all = CMSampleBufferGetSampleAttachmentsArray(sample, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let info = all.first, let raw = info[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete,
              let buffer = sample.imageBuffer else { return }
        let scale = Double(info[.scaleFactor] as? CGFloat ?? 1) * Double(info[.contentScale] as? CGFloat ?? 1)
        CVPixelBufferLockBaseAddress(buffer, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(buffer, .readOnly) }
        let base = CVPixelBufferGetBaseAddress(buffer)!.assumingMemoryBound(to: UInt8.self)
        let px = min(max(Int(atX * scale), 0), CVPixelBufferGetWidth(buffer) - 1)
        let py = min(max(Int(atY * scale), 0), CVPixelBufferGetHeight(buffer) - 1)
        let p = base + py * CVPixelBufferGetBytesPerRow(buffer) + px * 4
        print(String(format: "%.1f %02x%02x%02x", Date().timeIntervalSince1970 * 1000, p[2], p[1], p[0]))
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        print("refused \(error.localizedDescription)")
        exit(1)
    }
}

let pictures = Pictures()
let queue = DispatchQueue(label: "macrowframes")
var kept: SCStream?

_ = NSApplication.shared
Task {
    do {
        let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        guard let window = content.windows.filter({ $0.owningApplication?.processID == pid && $0.windowLayer == 0 })
            .max(by: { $0.frame.width * $0.frame.height < $1.frame.width * $1.frame.height }) else {
            print("refused no window of \(pid) on screen")
            exit(1)
        }
        let filter = SCContentFilter(desktopIndependentWindow: window)
        let config = SCStreamConfiguration()
        config.width = Int(Float(window.frame.width) * filter.pointPixelScale)
        config.height = Int(Float(window.frame.height) * filter.pointPixelScale)
        config.showsCursor = false
        config.ignoreShadowsSingleWindow = true
        config.pixelFormat = kCVPixelFormatType_32BGRA
        config.colorSpaceName = CGColorSpace.sRGB
        config.minimumFrameInterval = .zero
        config.queueDepth = 8
        let stream = SCStream(filter: filter, configuration: config, delegate: pictures)
        try stream.addStreamOutput(pictures, type: .screen, sampleHandlerQueue: queue)
        try await stream.startCapture()
        kept = stream
        print("ready")
    } catch {
        print("refused \(error.localizedDescription)")
        exit(1)
    }
}
NSApplication.shared.run()
