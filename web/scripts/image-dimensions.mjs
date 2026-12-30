// Pure-Node PNG and WebP image dimension reader (zero third-party dependencies).
import {readFileSync} from "node:fs";

const PNG_SIGNATURE = Buffer.from([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
]);

/**
 * Reads exact pixel dimensions from a PNG or WebP binary header.
 * Throws when the file is truncated or uses an unsupported format.
 */
export function readImageDimensions(filePath) {
  const buf = readFileSync(filePath);
  if (buf.length < 30) {
    throw new Error(`image file too small (${buf.length} bytes): ${filePath}`);
  }

  // PNG: 8-byte signature + IHDR chunk (width at 16, height at 20).
  if (buf.subarray(0, 8).equals(PNG_SIGNATURE)) {
    const chunk = buf.subarray(12, 16).toString("ascii");
    if (chunk !== "IHDR") {
      throw new Error(`invalid PNG (expected IHDR, got ${chunk}): ${filePath}`);
    }
    return {
      format: "png",
      width: buf.readUInt32BE(16),
      height: buf.readUInt32BE(20),
      bytes: buf.length,
    };
  }

  // WebP: RIFF....WEBP container (VP8X, VP8L, or VP8 ).
  if (
    buf.subarray(0, 4).toString("ascii") === "RIFF" &&
    buf.subarray(8, 12).toString("ascii") === "WEBP"
  ) {
    const fourcc = buf.subarray(12, 16).toString("ascii");
    if (fourcc === "VP8X") {
      const width = 1 + (buf[24] | (buf[25] << 8) | (buf[26] << 16));
      const height = 1 + (buf[27] | (buf[28] << 8) | (buf[29] << 16));
      return {format: "webp", width, height, bytes: buf.length};
    }
    if (fourcc === "VP8L") {
      if (buf[20] !== 0x2f) {
        throw new Error(`invalid VP8L signature in WebP: ${filePath}`);
      }
      const bits = buf.readUInt32LE(21);
      const width = (bits & 0x3fff) + 1;
      const height = ((bits >> 14) & 0x3fff) + 1;
      return {format: "webp", width, height, bytes: buf.length};
    }
    if (fourcc === "VP8 ") {
      if (buf[23] !== 0x9d || buf[24] !== 0x01 || buf[25] !== 0x2a) {
        throw new Error(`invalid VP8 keyframe start code in WebP: ${filePath}`);
      }
      const width = buf.readUInt16LE(26) & 0x3fff;
      const height = buf.readUInt16LE(28) & 0x3fff;
      return {format: "webp", width, height, bytes: buf.length};
    }
    throw new Error(`unsupported WebP chunk (${fourcc}): ${filePath}`);
  }

  throw new Error(
    `unsupported image format (expected PNG or WebP): ${filePath}`
  );
}
