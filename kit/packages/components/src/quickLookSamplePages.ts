// The pages of a PDF, drawn in code, for the canvas's Quick Look entries (quickLook.canvas.tsx): there
// is no picture helper on macOS or in the canvas. In `readPicture`'s place: twelve pages, the fourth
// lying down, the fifth after 1.3 s, the seventh damaged. From the apps' sample (T1930).
import type { PictureFacts, PictureRequest, PictureResult } from "@rouge-kit/pictures";
import { decodedImage } from "@rouge-kit/react";

const digits = [
  "75557", "26227", "71747", "71717", "55711",
  "74717", "74757", "71111", "75757", "75717",
];

/** The page's pixels, `width` by `height`. */
export function drawSamplePage(page: number, width: number, height: number) {
  const rgba = new Uint8Array(width * height * 4).fill(255);
  const pixel = (x: number, y: number) => (Math.round(y * height) * width + Math.round(x * width)) * 4;
  const rect = (x: number, y: number, w: number, h: number, color: number[]) => {
    const stop = pixel(x + w, y);
    for (let at = pixel(x, y); at < stop; at += 4) {
      for (let dy = 0; dy < Math.round((y + h) * height) - Math.round(y * height); dy++) {
        rgba.set(color, at + dy * width * 4);
      }
    }
  };
  const ink = [31, 51, 71];
  const accent = [[37, 125, 128], [51, 96, 174], [181, 85, 55], [110, 87, 172]][(page - 1) % 4]!;
  rect(.09, .08, .82, .012, accent);
  rect(.09, .14, .47, .035, ink);
  rect(.09, .20, .29, .011, accent);
  const text = String(page);
  const unit = .055 * Math.min(width, height);
  const dx = unit / width;
  const dy = unit / height;
  const left = .5 - (text.length * 4 - 1) * dx / 2;
  for (let i = 0; i < text.length; i++) {
    const glyph = digits[Number(text[i])]!;
    for (let y = 0; y < 5; y++) {
      for (let x = 0; x < 3; x++) {
        if (Number(glyph[y]) & (4 >> x)) rect(left + (i * 4 + x) * dx, .445 + (y - 2.5) * dy, dx, dy, accent);
      }
    }
  }
  for (let line = 0; line < 6; line++) {
    rect(.09, .66 + line * .037, .5 + ((line + page) % 4) * .1, .013, [175, 186, 194]);
  }
  rect(.09, .92, .82 * page / 12, .008, accent);
  return decodedImage({width, height, rgba});
}

function waitForPage(signal: AbortSignal) {
  return new Promise<void>(resolve => {
    const done = () => {
      clearTimeout(timer);
      signal.removeEventListener("abort", done);
      resolve();
    };
    const timer = setTimeout(done, 1300);
    signal.addEventListener("abort", done, {once: true});
  });
}

export async function readLockedSample({signal}: PictureRequest): Promise<PictureResult> {
  return {kind: signal.aborted ? "canceled" : "locked"};
}

export async function readSamplePage(request: PictureRequest): Promise<PictureResult> {
  const {signal, formats, page = 1, size, fit, onFacts} = request;
  if (!Number.isSafeInteger(page) || page < 1) throw new RangeError("pages are counted from 1");
  if (signal.aborted) return {kind: "canceled"};
  if (!formats.includes("pdf")) return {kind: "unsupported"};
  if (page > 12) return {kind: "noSuchPage", pages: 12};
  if (page === 7) return {kind: "damaged"};
  const w = page === 4 ? 800 : 600;
  const h = page === 4 ? 600 : 800;
  const facts: PictureFacts = {format: "pdf", page, pages: 12, original: {width: w, height: h, unit: "points"}};
  onFacts?.(facts);
  if (signal.aborted) return {kind: "canceled"};
  if (page === 5) await waitForPage(signal);
  if (signal.aborted) return {kind: "canceled"};
  const boxW = Math.ceil(size.width);
  const boxH = Math.ceil(size.height);
  if (!(boxW > 0 && boxH > 0)) throw new RangeError("invalid size");
  const scale = Math.min(boxW / w, boxH / h, 1600 / Math.max(w,h));
  const width = fit === "contain" ? Math.max(1, Math.round(w * scale)) : boxW;
  const height = fit === "contain" ? Math.max(1, Math.round(h * scale)) : boxH;
  if (width > 1600 || height > 1600) return {kind: "tooLarge"};
  const made = drawSamplePage(page, width, height);
  if (made.kind !== "decoded") return {kind: made.kind === "tooLarge" ? "noRoom" : "failed"};
  return {kind: "picture", image: made.image, ...facts};
}
