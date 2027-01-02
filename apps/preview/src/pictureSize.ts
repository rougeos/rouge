import { read } from "node:fs";
import { promisify } from "node:util";

// A window takes the picture's size before it is first shown, and the helper's answer can come after
// that (T3150): its two sandboxes take longer than a window waits on a busy machine. The size of a
// JPEG or a PNG is written in front of its pixels, so it is read here, a few bytes at a time. Nothing
// is decoded, and the numbers size the window and nothing else: what is drawn, and the size it is
// drawn by, are still the helper's.

export interface PictureSize {
  readonly width: number;
  readonly height: number;
}

// The helper's own limits on a picture. A larger one is not shown, and sizes no window.
const MAX_SIDE = 32_768;
const MAX_PIXELS = 200_000_000;
/** More parts than this in front of the pixels, and the size is the helper's to find. */
const MAX_PARTS = 256;
/** A camera's notes in a PNG that are longer than this are not read. */
const MAX_NOTES = 65_536;

const readAt = promisify(read);

/** The upright size of a JPEG or PNG open as `fd`; undefined for another or a faulty file. The
 *  place in the file does not move. */
export async function pictureSize(fd: number): Promise<PictureSize | undefined> {
  const bytes = async (at: number, length: number) => {
    const buffer = Buffer.alloc(length);
    let filled = 0;
    while (filled < length) {
      // A file system of another program may give less than was asked for.
      const { bytesRead } = await readAt(fd, buffer, filled, length - filled, at + filled);
      if (bytesRead === 0) {
        return undefined;
      }
      filled += bytesRead;
    }
    return buffer;
  };
  const start = await bytes(0, 8);
  if (!start) {
    return undefined;
  }
  let size: PictureSize | undefined;
  let orientation = 1;

  if (start.toString("latin1") === "\x89PNG\r\n\x1a\n") {
    const header = await bytes(8, 16);
    if (!header || header.toString("latin1", 4, 8) !== "IHDR") {
      return undefined;
    }
    size = { width: header.readUInt32BE(8), height: header.readUInt32BE(12) };
    // The camera's orientation, where there is one, stands before the pixels.
    for (let at = 8, parts = 0; parts < MAX_PARTS; parts++) {
      const part = await bytes(at, 8);
      const name = part?.toString("latin1", 4, 8);
      if (!part || name === "IDAT" || name === "IEND") {
        break;
      }
      const length = part.readUInt32BE(0);
      if (name === "eXIf" && length <= MAX_NOTES) {
        const notes = await bytes(at + 8, length);
        orientation = (notes && orientationOf(notes)) ?? orientation;
      }
      at += 12 + length;
    }
  } else if (start[0] === 0xff && start[1] === 0xd8) {
    // The parts up to the first pass over the pixels, as the helper's decoder reads them.
    for (let at = 2, parts = 0; parts < MAX_PARTS; parts++) {
      const part = await bytes(at, 4);
      if (!part || part[0] !== 0xff) {
        break;
      }
      const marker = part[1];
      if (marker === 0xff) {
        at++; // Padding.
        continue;
      }
      const length = part.readUInt16BE(2);
      if (marker === 0xda || length < 2) {
        break;
      }
      // A frame's header, whatever its kind: C4, C8 and CC are tables.
      if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc) {
        const frame = await bytes(at + 4, 5);
        size = frame && { height: frame.readUInt16BE(1), width: frame.readUInt16BE(3) };
      } else if (marker === 0xe1) {
        const body = await bytes(at + 4, length - 2);
        if (body?.toString("latin1", 0, 6) === "Exif\0\0") {
          orientation = orientationOf(body.subarray(6)) ?? orientation;
        }
      }
      at += 2 + length;
    }
  }

  if (!size || size.width < 1 || size.height < 1 || size.width > MAX_SIDE || size.height > MAX_SIDE
    || size.width * size.height > MAX_PIXELS) {
    return undefined;
  }
  // From 5 on, the picture lies on its side.
  return orientation >= 5 ? { width: size.height, height: size.width } : size;
}

/** The orientation in the first folder of a camera's notes, which have a TIFF's form. */
function orientationOf(notes: Buffer): number | undefined {
  const isLittle = notes.toString("latin1", 0, 2) === "II";
  const two = (at: number) => at + 2 <= notes.length
    ? isLittle ? notes.readUInt16LE(at) : notes.readUInt16BE(at)
    : undefined;
  const folder = notes.length >= 8 ? isLittle ? notes.readUInt32LE(4) : notes.readUInt32BE(4) : undefined;
  const count = folder === undefined ? undefined : two(folder);
  for (let i = 0; folder !== undefined && count !== undefined && i < count; i++) {
    const entry = folder + 2 + i * 12;
    const name = two(entry);
    if (name === undefined) {
      break;
    }
    if (name === 0x0112) {
      const value = two(entry + 8);
      return value !== undefined && value >= 1 && value <= 8 ? value : undefined;
    }
  }
  return undefined;
}
