// The helper's side of `readPicture`: its arguments, its process and its answer, of which nothing is
// believed before it is checked (os/docs/picture-helper.md, "What a caller must do"). It gives plain
// pixels and needs Node alone: test/realHelper.mjs runs this file by itself on the base's image.
import type { DecodedPixels } from "@rouge-kit/react";
import { spawn, type ChildProcessByStdio } from "node:child_process";
import type { Readable } from "node:stream";
import type { PictureFacts, PictureFormat, PictureRequest, PixelsResult } from "./readPicture.ts";

/** What was asked, as whole numbers the helper takes. */
interface Asked {
  readonly width: number;
  readonly height: number;
  readonly isExact: boolean;
  readonly page: number;
  readonly formats: readonly PictureFormat[];
}

/** How the helper is started on this system. */
export interface Helper {
  /** The program, and the arguments that come before those of the request. */
  readonly command: readonly [string, ...string[]];
  /** Flatpak's portal starts it, through a program that ends with status 1 and no answer when the
   *  portal does not. The helper itself never ends so: it says why. */
  readonly isInFlatpak: boolean;
}

/** What the helper sent: pixels, the facts alone if only they were asked for, one of its error
 *  words, or something that is not an answer. `notStarted`: it never ran. */
type Answer =
  | { readonly kind: "facts"; readonly facts: PictureFacts }
  | { readonly kind: "pixels"; readonly facts: PictureFacts; readonly pixels: DecodedPixels }
  | { readonly kind: "word"; readonly word: unknown; readonly pages: unknown; readonly detail: unknown }
  | { readonly kind: "broken"; readonly why: string }
  | { readonly kind: "notStarted"; readonly why: string };

const PROTOCOL = 1;
const MAX_LINE = 1024;
const MAX_SIDE = 8192;
const MAX_BYTES = 128 * 1024 * 1024;

/** When a helper that has not ended is given up. It ends itself 10 s after its start at the latest,
 *  the last byte taken included; the rest is for a machine too busy to start or to end it in time.
 *  Only a fault of the helper's own comes this far. */
const GIVEN_UP_MS = 15_000;

/**
 * The helper at `path` in our framework's Flatpak extension (os/docs/picture-helper.md, "Our own apps
 * in a Flatpak"). Flatpak's portal starts it, for this one file, in a sandbox inside the app's: with
 * nothing of the app's files and no network, which must be asked for. The helper refuses to decode in
 * any other. `flatpak-spawn` is the platform's own caller of that portal: it hands on the open file
 * and the output, and ends with the helper's status. Nothing sends the helper a signal, `--watch-bus`
 * included: one that comes while its sandbox is made can leave that behind for good.
 */
export function helperInFlatpak(path: string): Helper {
  // From the root: the app's own folder may not be there in the new sandbox, and the start then fails.
  const spawn = ["--sandbox", "--no-network", "--directory=/"];
  return { command: ["/usr/bin/flatpak-spawn", ...spawn, path, "--in-flatpak"], isInFlatpak: true };
}

/** Reads with `helper`. `onFailed` is told why an answer is `failed`, or `unsupported` because the
 *  helper could not be started in a Flatpak; the words never name the file, which nobody has told
 *  the helper or this. `givenUpMs` is for the tests. */
export async function askHelper(
  helper: Helper, request: PictureRequest, onFailed: (why: string) => void, givenUpMs = GIVEN_UP_MS,
): Promise<PixelsResult> {
  const asked = askedOf(request);
  const { signal, onFacts } = request;
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  if (helper.isInFlatpak) {
    await roomToStart(signal);
    if (signal.aborted) {
      return { kind: "canceled" };
    }
  }
  const reading = onFacts
    ? runWithFacts(helper, request, asked, onFacts, givenUpMs)
    : run(helper, request, asked, "picture", signal, givenUpMs);
  if (helper.isInFlatpak) {
    signal.addEventListener("abort", () => leave(reading), { once: true });
  }
  const answer = await reading;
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
    case "notStarted":
      onFailed(answer.why);
      return { kind: "unsupported" };
    case "word":
      return resultOf(answer, onFailed);
    case "pixels":
      return { kind: "pixels", ...answer.facts, pixels: answer.pixels };
  }
}

/** The reads in a Flatpak that are canceled and not gone: each ends once its sandbox has started. */
const leaving = new Set<Promise<unknown>>();
const MAX_LEAVING = 2;

function leave(reading: Promise<unknown>) {
  leaving.add(reading);
  const isGone = () => leaving.delete(reading);
  reading.then(isGone, isGone);
}

/** Waits while too many canceled reads are leaving, and no longer than `signal`. Where an arrow key is
 *  held, each start would else slow the ones before it, and they would pile up. */
async function roomToStart(signal: AbortSignal) {
  const canceled = new Promise<void>(resolve => {
    signal.addEventListener("abort", () => resolve(), { once: true });
  });
  while (leaving.size >= MAX_LEAVING && !signal.aborted) {
    await Promise.race([...leaving, canceled]).catch(() => {});
  }
}

/**
 * The picture, and a second helper beside it for the facts alone. The helper writes nothing before
 * its picture is finished, which takes up to a third of a second for a large photo; the facts come
 * in 4 to 8 ms, and cost the picture 1 to 3 (T912). A second helper that fails says nothing: the
 * picture's answer tells why.
 */
async function runWithFacts(
  helper: Helper, request: PictureRequest, asked: Asked, onFacts: (facts: PictureFacts) => void, givenUpMs: number,
): Promise<Answer> {
  const { signal } = request;
  // Once the picture has answered, or `onFacts` has thrown, nothing more is wanted of either.
  const over = new AbortController();
  const ends = AbortSignal.any([signal, over.signal]);
  const mistakes: unknown[] = [];
  let isTold = false;
  const read = async (wanted: "picture" | "facts") => {
    const answer = await run(helper, request, asked, wanted, ends, givenUpMs);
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
  helper: Helper, request: PictureRequest, asked: Asked, wanted: "picture" | "facts", signal: AbortSignal, givenUpMs: number,
): Promise<Answer> {
  const { file, isBackground } = request;
  const size = [asked.isExact ? "--fill" : "--fit", `${asked.width}x${asked.height}`];
  const [program, ...before] = helper.command;
  const args = [
    ...before,
    ...(wanted === "facts" ? ["--facts"] : size),
    "--page", String(asked.page),
    "--kinds", asked.formats.join(","),
    ...(isBackground ? ["--background"] : []),
  ];
  return new Promise(resolve => {
    const failed = (error: unknown): Answer => ({ kind: helper.isInFlatpak ? "notStarted" : "broken", why: `it could not be started (${codeOf(error)})` });
    let child: ChildProcessByStdio<null, Readable, Readable | null>;
    try {
      child = spawn(program, args, { stdio: [file.fd, "pipe", helper.isInFlatpak ? "pipe" : "inherit"] }) as typeof child;
    } catch (error) {
      resolve(failed(error));
      return;
    }
    // In a Flatpak the helper is not this process's child, and a signal through the portal does not end
    // it in time (docs/proposals/pictures.md, section 5). It ends itself once nobody reads its output.
    // `close` still waits for it: it holds the other pipe, of its errors, to its end.
    const end = () => {
      if (helper.isInFlatpak) {
        child.stdout.destroy();
      } else {
        child.kill("SIGKILL");
      }
    };
    const settle = (answer: Answer) => {
      clearTimeout(limit);
      signal.removeEventListener("abort", end);
      resolve(answer);
    };
    const limit = setTimeout(() => {
      // Not waiting for its end, which may be what does not come.
      child.kill("SIGKILL");
      child.stdout.destroy();
      child.stderr?.destroy();
      settle({ kind: "broken", why: `it had not ended after ${givenUpMs / 1000} s` });
    }, givenUpMs);
    const reader = answerReader(asked);
    signal.addEventListener("abort", end, { once: true });
    child.on("error", error => {
      // Only a start that failed has no `close` to wait for.
      if (child.pid === undefined) {
        settle(failed(error));
      }
    });
    child.stdout.on("error", () => {});
    child.stdout.on("data", (piece: Buffer) => {
      if (!reader.take(piece)) {
        end();
      }
    });
    // Why the portal did not start it. Each start would say so again: the log has it once.
    let portalWords = "";
    child.stderr?.on("error", () => {});
    child.stderr?.on("data", (piece: Buffer) => {
      portalWords = (portalWords + piece.toString()).slice(0, MAX_LINE);
    });
    child.on("close", status => {
      const isRefused = helper.isInFlatpak && status === 1 && reader.isEmpty();
      settle(isRefused ? { kind: "notStarted", why: `Flatpak's portal did not start it: ${JSON.stringify(portalWords.trim())}` } : reader.finish(status));
    });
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

  const isEmpty = () => !head && lineLength === 0;

  return { take, finish, isEmpty };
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
    throw new TypeError("pictures: the file is closed");
  }
  if (!isLength(size.width) || !isLength(size.height)) {
    throw new RangeError("pictures: a size is above 0, in display pixels");
  }
  if (!isCount(page)) {
    throw new RangeError("pictures: pages are counted from 1");
  }
  if (formats.length === 0) {
    throw new TypeError("pictures: name the formats taken; PICTURE_FORMATS is all of them");
  }
  const [width, height] = [wholePixels(size.width), wholePixels(size.height)];
  if (fit === "cover") {
    if (width > MAX_SIDE || height > MAX_SIDE || width * height * 4 > MAX_BYTES) {
      throw new RangeError(`pictures: a picture that covers its box has at most ${MAX_SIDE} pixels a side and 128 MiB`);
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
