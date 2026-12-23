// The helper's side of `readPicture`: its arguments, its process and its answer, of which nothing is
// believed before it is checked (os/docs/picture-helper.md, "What a caller must do"). It gives plain
// pixels and needs Node alone: test/realHelper.mjs runs this file by itself on the base's image.
import type { DecodedPixels } from "@rouge-kit/react";
import { spawn, type ChildProcessByStdio } from "node:child_process";
import type { Readable } from "node:stream";
import type { PictureFacts, PictureFormat, PictureRequest, PictureResult } from "./readPicture.ts";

/** As `PictureResult`, with the checked pixels where that has a picture made of them. */
export type PixelsResult =
  | (PictureFacts & { readonly kind: "pixels"; readonly pixels: DecodedPixels })
  | Exclude<PictureResult, { readonly kind: "picture" | "noRoom" }>;

/** What was asked, as whole numbers the helper takes. */
interface Asked {
  readonly width: number;
  readonly height: number;
  readonly isExact: boolean;
  readonly page: number;
  readonly formats: readonly PictureFormat[];
}

/** What the helper sent: pixels, the facts alone if only they were asked for, one of its error
 *  words, or something that is not an answer. */
type Answer =
  | { readonly kind: "facts"; readonly facts: PictureFacts }
  | { readonly kind: "pixels"; readonly facts: PictureFacts; readonly pixels: DecodedPixels }
  | { readonly kind: "word"; readonly word: unknown; readonly pages: unknown; readonly detail: unknown }
  | { readonly kind: "broken"; readonly why: string };

const PROTOCOL = 1;
const MAX_LINE = 1024;
const MAX_SIDE = 8192;
const MAX_BYTES = 128 * 1024 * 1024;

/** When a helper that has not ended is given up. It ends itself 10 s after its start at the latest,
 *  the last byte taken included; the rest is for a machine too busy to start or to end it in time.
 *  Only a fault of the helper's own comes this far. */
const GIVEN_UP_MS = 15_000;

/** Reads with the helper at `path`. `onFailed` is told why an answer is `failed`; the words never
 *  name the file, which nobody has told the helper or this. `givenUpMs` is for the tests. */
export async function readPixels(
  path: string, request: PictureRequest, onFailed: (why: string) => void, givenUpMs = GIVEN_UP_MS,
): Promise<PixelsResult> {
  const asked = askedOf(request);
  const { signal, onFacts } = request;
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  const answer = onFacts
    ? await runWithFacts(path, request, asked, onFacts, givenUpMs)
    : await run(path, request, asked, "picture", signal, givenUpMs);
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  switch (answer.kind) {
    case "facts":
      onFailed("it sent no pixels");
      return { kind: "failed" };
    case "broken":
      onFailed(answer.why);
      return { kind: "failed" };
    case "word":
      return resultOf(answer, onFailed);
    case "pixels":
      return { kind: "pixels", ...answer.facts, pixels: answer.pixels };
  }
}

/**
 * The picture, and a second helper beside it for the facts alone. The helper writes nothing before
 * its picture is finished, which takes up to a third of a second for a large photo; the facts come
 * in 4 to 8 ms, and cost the picture 1 to 3 (T912). A second helper that fails says nothing: the
 * picture's answer tells why.
 */
async function runWithFacts(
  path: string, request: PictureRequest, asked: Asked, onFacts: (facts: PictureFacts) => void, givenUpMs: number,
): Promise<Answer> {
  const { signal } = request;
  // Once the picture has answered, or `onFacts` has thrown, nothing more is wanted of either.
  const over = new AbortController();
  const ends = AbortSignal.any([signal, over.signal]);
  const mistakes: unknown[] = [];
  let isTold = false;
  const read = async (wanted: "picture" | "facts") => {
    const answer = await run(path, request, asked, wanted, ends, givenUpMs);
    if ((answer.kind === "facts" || answer.kind === "pixels") && !isTold && !signal.aborted) {
      isTold = true;
      try {
        onFacts(answer.facts);
      } catch (error) {
        mistakes.push(error);
        over.abort();
      }
    }
    if (wanted === "picture") {
      over.abort();
    }
    return answer;
  };
  const [answer] = await Promise.all([read("picture"), read("facts")]);
  if (mistakes.length > 0) {
    // The caller's own, so the call rejects with it; both helpers have gone.
    throw mistakes[0];
  }
  return answer;
}

/** Starts the helper and reads its answer. Settles once it has gone, and its output with it; or when
 *  it is given up, so that no fault of the helper's leaves a caller waiting for good. */
function run(
  path: string, request: PictureRequest, asked: Asked, wanted: "picture" | "facts", signal: AbortSignal, givenUpMs: number,
): Promise<Answer> {
  const { file, isBackground } = request;
  const size = [asked.isExact ? "--fill" : "--fit", `${asked.width}x${asked.height}`];
  const args = [
    ...(wanted === "facts" ? ["--facts"] : size),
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
      clearTimeout(limit);
      signal.removeEventListener("abort", end);
      resolve(answer);
    };
    const limit = setTimeout(() => {
      // Not waiting for its end, which may be what does not come.
      end();
      child.stdout.destroy();
      settle({ kind: "broken", why: `it had not ended after ${givenUpMs / 1000} s` });
    }, givenUpMs);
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
  const original = said.original as Partial<PictureFacts["original"]> | undefined;
  if (!format) {
    return broken("it answered with a format that was not asked for");
  }
  if (!isCount(pages) || page !== asked.page || asked.page > pages) {
    return broken("its page is not the one that was asked for");
  }
  if (!original || !isLength(original.width) || !isLength(original.height) || original.unit !== (format === "pdf" ? "points" : "pixels")) {
    return broken("it does not say the file's own size");
  }
  const facts = { format, original: { width: original.width, height: original.height, unit: original.unit }, page: asked.page, pages };
  if (width === undefined && height === undefined) {
    return { kind: "facts", facts };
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
  return { kind: "pixels", facts, pixels: { width, height, rgba: new Uint8Array(width * height * 4) } };
}

/** What an error word of the helper's means for the caller. */
function resultOf(answer: Extract<Answer, { kind: "word" }>, onFailed: (why: string) => void): PixelsResult {
  const { word, pages, detail } = answer;
  switch (word) {
    case "unsupported":
    case "damaged":
    case "locked":
    case "tooLarge":
    case "outOfTime":
      return { kind: word };
    case "noSuchPage":
      if (isCount(pages)) {
        return { kind: word, pages };
      }
      onFailed("it does not say how many pages there are");
      return { kind: "failed" };
    case "cannotConfine":
    case "badRequest":
    case "failed": {
      // The detail can repeat a part of the file's content, so it is for a developer only.
      const more = process.env.NODE_ENV !== "production" && typeof detail === "string" ? `: ${JSON.stringify(detail.slice(0, 200))}` : "";
      onFailed(`it answered ${word}${more}`);
      return { kind: "failed" };
    }
    default:
      onFailed("it answered with a word that is not known");
      return { kind: "failed" };
  }
}

/** The request as the helper takes it, or an error for a mistake in the caller's code. */
export function askedOf(request: PictureRequest): Asked {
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
