// The helper's side of `readPicture`: its arguments, its process and its answer, of which nothing is
// believed before it is checked (os/docs/picture-helper.md, "What a caller must do"). What is logged
// never names the file: the helper is not told its name, and the caller's is not asked for.
import { decodedImage, type DecodedPixels } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import { spawn, type ChildProcessByStdio } from "node:child_process";
import type { Readable } from "node:stream";
import type { PictureFormat, PictureRequest, PictureResult } from "./readPicture.ts";

/** What was asked, as whole numbers the helper takes. */
interface Asked {
  readonly width: number;
  readonly height: number;
  readonly isExact: boolean;
  readonly page: number;
  readonly formats: readonly PictureFormat[];
}

interface Facts {
  readonly format: PictureFormat;
  readonly original: { readonly width: number; readonly height: number; readonly unit: "pixels" | "points" };
  readonly page: number;
  readonly pages: number;
}

/** What the helper sent: pixels, one of its error words, or something that is not an answer. */
type Answer =
  | { readonly kind: "pixels"; readonly facts: Facts; readonly pixels: DecodedPixels }
  | { readonly kind: "word"; readonly word: unknown; readonly pages: unknown; readonly detail: unknown }
  | { readonly kind: "broken"; readonly why: string };

const PROTOCOL = 1;
const MAX_LINE = 1024;
const MAX_SIDE = 8192;
const MAX_BYTES = 128 * 1024 * 1024;

/** Reads with the helper at `path`; with none, there is no decoder on this system. The path is a
 *  parameter for the tests alone, which put a program of theirs there: nothing outside this package
 *  chooses which program decodes. */
export async function readWith(path: string | undefined, request: PictureRequest): Promise<PictureResult> {
  const asked = askedOf(request);
  const { signal } = request;
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  if (path === undefined) {
    return { kind: "unsupported" };
  }
  const answer = await run(path, request, asked);
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  switch (answer.kind) {
    case "broken":
      return failed(answer.why);
    case "word":
      return resultOf(answer.word, answer.pages, answer.detail);
    case "pixels": {
      const made = decodedImage(answer.pixels);
      if (made.kind === "decoded") {
        return { kind: "picture", image: made.image, ...answer.facts };
      }
      // The size was checked against the limits of one picture, so only the total is left.
      return made.kind === "tooLarge" ? { kind: "noRoom" } : failed("its pixels are refused");
    }
  }
}

/** Starts the helper and reads its answer. Settles once it has gone, and its output with it. */
function run(path: string, request: PictureRequest, asked: Asked): Promise<Answer> {
  const { file, signal, isBackground } = request;
  const args = [
    asked.isExact ? "--fill" : "--fit", `${asked.width}x${asked.height}`,
    "--page", String(asked.page),
    "--kinds", asked.formats.join(","),
    ...(isBackground ? ["--background"] : []),
  ];
  return new Promise(resolve => {
    let child: ChildProcessByStdio<null, Readable, null>;
    try {
      child = spawn(path, args, { stdio: [file.fd, "pipe", "inherit"] }) as ChildProcessByStdio<null, Readable, null>;
    } catch (error) {
      resolve({ kind: "broken", why: `it could not be started (${codeOf(error)})` });
      return;
    }
    const end = () => {
      child.kill("SIGKILL");
    };
    const settle = (answer: Answer) => {
      signal.removeEventListener("abort", end);
      resolve(answer);
    };
    const reader = answerReader(asked);
    signal.addEventListener("abort", end, { once: true });
    child.on("error", error => {
      // Only a start that failed has no `close` to wait for.
      if (child.pid === undefined) {
        settle({ kind: "broken", why: `it could not be started (${codeOf(error)})` });
      }
    });
    child.stdout.on("error", () => {});
    child.stdout.on("data", (piece: Buffer) => {
      if (!reader.take(piece)) {
        end();
      }
    });
    child.on("close", status => settle(reader.finish(status)));
  });
}

/** Takes the output piece by piece. Nothing here grows with what is sent: the line has a limit, and
 *  the pixels one buffer of the size the line said, which is no larger than what was asked. */
function answerReader(asked: Asked) {
  const line = Buffer.alloc(MAX_LINE);
  let lineLength = 0;
  let head: Answer | undefined;
  let filled = 0;

  /** False once there is nothing more to wait for: the rest would not be believed. */
  const take = (piece: Buffer): boolean => {
    let rest = piece;
    if (!head) {
      const newline = piece.indexOf(10);
      const length = newline < 0 ? piece.length : newline;
      // The newline counts.
      if (lineLength + length >= MAX_LINE) {
        head = { kind: "broken", why: "its first line is too long" };
        return false;
      }
      piece.copy(line, lineLength, 0, length);
      lineLength += length;
      if (newline < 0) {
        return true;
      }
      head = readLine(line.toString("utf8", 0, lineLength), asked);
      rest = piece.subarray(newline + 1);
    }
    if (head.kind === "broken") {
      return false;
    }
    const room = head.kind === "pixels" ? head.pixels.rgba.length - filled : 0;
    if (rest.length > room) {
      head = { kind: "broken", why: "it sent more than it said" };
      return false;
    }
    if (head.kind === "pixels") {
      head.pixels.rgba.set(rest, filled);
      filled += rest.length;
    }
    return true;
  };

  const finish = (status: number | null): Answer => {
    if (!head) {
      return { kind: "broken", why: `it ended with no answer (status ${status})` };
    }
    if (head.kind === "pixels" && filled < head.pixels.rgba.length) {
      return { kind: "broken", why: "it ended before its last pixel" };
    }
    if (head.kind === "pixels" && status !== 0) {
      return { kind: "broken", why: `it sent a picture and ended with status ${status}` };
    }
    return head;
  };

  return { take, finish };
}

/** The answer's first line. A picture's buffer is made here, once its size is believed. */
function readLine(text: string, asked: Asked): Answer {
  const broken = (why: string): Answer => ({ kind: "broken", why });
  let said: Record<string, unknown>;
  try {
    said = JSON.parse(text) as Record<string, unknown>;
  } catch {
    return broken("its first line is no JSON");
  }
  if (typeof said !== "object" || said === null || said.protocol !== PROTOCOL) {
    return broken(`it does not speak protocol ${PROTOCOL}`);
  }
  if ("error" in said) {
    return { kind: "word", word: said.error, pages: said.pages, detail: said.detail };
  }
  const { width, height, color, page, pages } = said;
  const format = asked.formats.find(name => name === said.kind);
  const original = said.original as Partial<Facts["original"]> | undefined;
  if (!format) {
    return broken("it answered with a format that was not asked for");
  }
  if (!isCount(width) || !isCount(height) || width > asked.width || height > asked.height || width * height * 4 > MAX_BYTES) {
    return broken("its size is not one that was asked for");
  }
  if (asked.isExact && (width !== asked.width || height !== asked.height)) {
    return broken("its size is not the one that was asked for");
  }
  if (color !== "srgb") {
    return broken("its colors are not sRGB");
  }
  if (!isCount(pages) || page !== asked.page || asked.page > pages) {
    return broken("its page is not the one that was asked for");
  }
  if (!original || !isLength(original.width) || !isLength(original.height) || original.unit !== (format === "pdf" ? "points" : "pixels")) {
    return broken("it does not say the file's own size");
  }
  return {
    kind: "pixels",
    facts: { format, original: { width: original.width, height: original.height, unit: original.unit }, page: asked.page, pages },
    pixels: { width, height, rgba: new Uint8Array(width * height * 4) },
  };
}

/** What an error word of the helper's means for the caller. */
function resultOf(word: unknown, pages: unknown, detail: unknown): PictureResult {
  switch (word) {
    case "unsupported":
    case "damaged":
    case "locked":
    case "tooLarge":
    case "outOfTime":
      return { kind: word };
    case "noSuchPage":
      return isCount(pages) ? { kind: word, pages } : failed("it does not say how many pages there are");
    case "cannotConfine":
    case "badRequest":
    case "failed":
      return failed(`it answered ${word}`, detail);
    default:
      return failed("it answered with a word that is not known");
  }
}

/** Logged without the file. What the decoder said may repeat a part of the file's content, so it is
 *  for a developer only. */
function failed(why: string, detail?: unknown): PictureResult {
  const more = process.env.NODE_ENV !== "production" && typeof detail === "string" ? `: ${JSON.stringify(detail.slice(0, 200))}` : "";
  log(`[pictures] no picture from the picture helper: ${why}${more}`);
  return { kind: "failed" };
}

/** The request as the helper takes it, or an error for a mistake in the caller's code. */
function askedOf(request: PictureRequest): Asked {
  const { file, size, fit, page = 1, formats } = request;
  if (!Number.isInteger(file.fd) || file.fd < 0) {
    throw new TypeError("readPicture: the file is closed");
  }
  if (!isLength(size.width) || !isLength(size.height)) {
    throw new RangeError("readPicture: a size is above 0, in display pixels");
  }
  if (!isCount(page)) {
    throw new RangeError("readPicture: pages are counted from 1");
  }
  if (formats.length === 0) {
    throw new TypeError("readPicture: name the formats taken; PICTURE_FORMATS is all of them");
  }
  const [width, height] = [wholePixels(size.width), wholePixels(size.height)];
  if (fit === "cover") {
    if (width > MAX_SIDE || height > MAX_SIDE || width * height * 4 > MAX_BYTES) {
      throw new RangeError(`readPicture: a picture that covers its box has at most ${MAX_SIDE} pixels a side and 128 MiB`);
    }
    return { width, height, isExact: true, page, formats };
  }
  return { width: Math.min(width, MAX_SIDE), height: Math.min(height, MAX_SIDE), isExact: false, page, formats };
}

/** Rounded up, but for what a multiplication by the scale leaves behind (100 × 1.1 is not 111). */
function wholePixels(side: number): number {
  return Math.max(1, Math.ceil(side - 0.001));
}

function isLength(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value) && value > 0;
}

function isCount(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) > 0;
}

function codeOf(error: unknown): string {
  return (error as NodeJS.ErrnoException).code ?? "unknown";
}
