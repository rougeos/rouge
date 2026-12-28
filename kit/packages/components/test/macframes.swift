// macframes: every picture the window server has of one process's window, as it changes, for
// app_size.py (T2309). macOS 14 and later; the session must allow screen capture, and the reason is
// printed when it does not.
//   macframes PID      one line a picture, until it is killed: the window's width and height in
//                      points, and the color (rrggbb) at its bottom right, its bottom left and near
//                      its top right, each 24 points in (the last 60 from the top)
import AppKit
import CoreMedia
import ScreenCaptureKit

setbuf(stdout, nil)
let pid = Int32(CommandLine.arguments[1])!
// Larger than any window of the check: a picture is never scaled to fit.
let (wide, high) = (1024, 768)

final class Pictures: NSObject, SCStreamOutput, SCStreamDelegate {
    func stream(_ stream: SCStream, didOutputSampleBuffer sample: CMSampleBuffer, of type: SCStreamOutputType) {
        guard let all = CMSampleBufferGetSampleAttachmentsArray(sample, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let info = all.first, let raw = info[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete,
              let dictionary = info[.contentRect] as! CFDictionary?, let rect = CGRect(dictionaryRepresentation: dictionary),
              let buffer = sample.imageBuffer else { return }
        let scale = info[.scaleFactor] as? CGFloat ?? 1
        let content = info[.contentScale] as? CGFloat ?? 1
        CVPixelBufferLockBaseAddress(buffer, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(buffer, .readOnly) }
        let base = CVPixelBufferGetBaseAddress(buffer)!.assumingMemoryBound(to: UInt8.self)
        let stride = CVPixelBufferGetBytesPerRow(buffer)
        let at = { (x: CGFloat, y: CGFloat) -> String in
            let px = min(max(Int((rect.minX + x * content) * scale), 0), CVPixelBufferGetWidth(buffer) - 1)
            let py = min(max(Int((rect.minY + y * content) * scale), 0), CVPixelBufferGetHeight(buffer) - 1)
            let p = base + py * stride + px * 4
            return String(format: "%02x%02x%02x", p[2], p[1], p[0])
        }
        let (w, h) = (rect.width / content, rect.height / content)
        // How far the picture's color goes, whatever the rect says: down a column, and along a row,
        // that nothing of the app's is drawn on.
        let first = at(w - 24, 60)
        var (painted, across) = (CGFloat(60), CGFloat(24))
        while painted < CGFloat(high) && at(min(w, 440) - 24, painted) == first { painted += 1 }
        while across < CGFloat(wide) && at(across, 60 + 0) != "000000" { across += 1 }
        print("\(Int(w.rounded())) \(Int(h.rounded())) \(at(w - 24, h - 24)) \(at(24, h - 24)) \(at(w - 24, 60)) \(Int(painted)) \(Int(across))")
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        print("refused \(error.localizedDescription)")
        exit(1)
    }
}

let pictures = Pictures()
let queue = DispatchQueue(label: "macframes")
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
        config.width = Int(Float(wide) * filter.pointPixelScale)
        config.height = Int(Float(high) * filter.pointPixelScale)
        config.scalesToFit = false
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
