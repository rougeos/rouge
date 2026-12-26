// The helper's side of `readPicture`: its arguments, its process and its answer, of which nothing is
// believed before it is checked (os/docs/picture-helper.md, "What a caller must do"). It gives plain
// pixels and needs Node alone: test/realHelper.mjs runs this file by itself on the base's image.
import type { DecodedPixels } from "@rouge-kit/react";
import { spawn, type ChildProcess } from "node:child_process";
import { open, type FileHandle } from "node:fs/promises";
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
  /** Flatpak's portal starts it, so it is no child of this process: what ends is the program that
   *  asked the portal. */
  readonly isInFlatpak: boolean;
}

/** Why an answer is `failed`, for the log. Fixed sentences, so that nothing of a file can be in one, and
 *  a log that says each once cannot grow. */
export type Why =
  | "its file could not be opened again"
  | "it could not be started"
  | "it had not ended in time"
  | "it ended with no answer"
  | "its output failed"
  | "its first line is too long"
  | "its first line is no JSON"
  | "it does not speak protocol 1"
  | "it sent more than it said"
  | "it ended before its last pixel"
  | "its status is not that of its answer"
  | "it sent no pixels"
  | "it sent pixels where the facts alone were asked for"
  | "it answered with a format that was not asked for"
  | "its page is not the one that was asked for"
  | "it does not say the file's own size"
  | "its size is not one that was asked for"
  | "its colors are not sRGB"
  | "it does not say how many pages there are"
  | "it answered cannotConfine"
  | "it answered badRequest"
  | "it answered failed"
  | "it answered with a word that is not known";

/** Told of each `failed`. `aside` is for a developer alone, and never there in production: words of the
 *  helper's own, which can repeat a part of the file, in plain characters. */
export type OnFailed = (why: Why, aside: string) => void;

/** What the helper sent: pixels, the facts alone if only they were asked for, one of its error
 *  words, or something that is not an answer. */
type Answer =
  | { readonly kind: "facts"; readonly facts: PictureFacts }
  | { readonly kind: "pixels"; readonly facts: PictureFacts; readonly pixels: DecodedPixels }
  | { readonly kind: "word"; readonly word: unknown; readonly pages: unknown; readonly aside: string }
  | Broken;

interface Broken {
  readonly kind: "broken";
  readonly why: Why;
  readonly aside: string;
}

const broken = (why: Why, aside = ""): Broken => ({ kind: "broken", why, aside });

const PROTOCOL = 1;
const MAX_LINE = 1024;
const MAX_SIDE = 8192;
const MAX_BYTES = 128 * 1024 * 1024;
/** The limits on the file's own size: a picture's, in pixels, and those of a PDF's page, in points. */
const MAX_ORIGINAL_SIDE = 32_768;
const MAX_ORIGINAL_PIXELS = 200_000_000;
const MAX_POINTS = 1e9;
/** How much of the helper's own words a developer is shown. */
const MAX_ASIDE = 200;

/** When a helper that has not ended is given up. It ends itself 10 s after its start at the latest,
 *  the last byte taken included; the rest is for a machine too busy to start or to end it in time.
 *  Only a fault of the helper's own comes this far. */
const GIVEN_UP_MS = 15_000;
/** The part of that time after which one in a Flatpak is sent a signal. */
const WARNED_AT = 0.9;

/**
 * The helper at `path` in our framework's Flatpak extension (os/docs/picture-helper.md, "Our own apps
 * in a Flatpak"). Flatpak's portal starts it, for this one file, in a sandbox inside the app's: with
 * nothing of the app's files and no network, which must be asked for. The helper refuses to decode in
 * any other. `flatpak-spawn` is the platform's own caller of that portal: it hands on the open file
 * and the output, and ends with the helper's status. A cancel sends the helper no signal, `--watch-bus`
 * included: one that comes while its sandbox is made can leave that behind for good.
 */
export function helperInFlatpak(path: string): Helper {
  // From the root: the app's own folder may not be there in the new sandbox, and the start then fails.
  const spawn = ["--sandbox", "--no-network", "--directory=/"];
  return { command: ["/usr/bin/flatpak-spawn", ...spawn, path, "--in-flatpak"], isInFlatpak: true };
}

/** Reads with `helper`. `givenUpMs` is for the tests. */
export async function askHelper(
  helper: Helper, request: PictureRequest, onFailed: OnFailed, givenUpMs = GIVEN_UP_MS,
): Promise<PixelsResult> {
  const asked = askedOf(request);
  const { file, signal, onFacts } = request;
  if (signal.aborted) {
    return { kind: "canceled" };
  }
  // In a Flatpak a read may wait for its turn: what it reads is settled now, by the caller's open file.
  const [picture, facts] = [openAgain(file.fd), onFacts && openAgain(file.fd)];
  const start = () => onFacts && facts
    ? runWithFacts(helper, request, asked, [picture, facts], onFacts, givenUpMs)
    : run(helper, request, asked, "picture", picture, signal, givenUpMs);
  const answer = await (helper.isInFlatpak ? inLine(facts ? 2 : 1, signal, start) : start());
  if (!answer) {
    // Canceled in line, where no helper has taken them.
    letGo(picture);
    if (facts) {
      letGo(facts);
    }
  }
  if (!answer || signal.aborted) {
    return { kind: "canceled" };
  }
  switch (answer.kind) {
    case "facts":
      return failedFor(broken("it sent no pixels"), onFailed);
    case "broken":
      return failedFor(answer, onFailed);
    case "word":
      return resultOf(answer, asked, onFailed);
    case "pixels":
      return { kind: "pixels", ...answer.facts, pixels: answer.pixels };
  }
}

function failedFor({ why, aside }: Broken, onFailed: OnFailed): PixelsResult {
  onFailed(why, aside);
  return { kind: "failed" };
}

/** Where the system has this process's open files. Elsewhere than on Linux is for the tests alone. */
const OPEN_FILES = process.platform === "linux" ? "/proc/self/fd" : "/dev/fd";

/** The open file `fd`, opened again for one helper and for reading only. The place in it, its flags and its
 *  locks are then no one else's, whatever a decoder does with them, and a file that is open for
 *  writing gives no helper that right. The helper opens it so once more, so this refuses no file that
 *  it would take. */
function openAgain(fd: number): Promise<FileHandle> {
  const opening = open(`${OPEN_FILES}/${fd}`, "r");
  // Whoever takes it is told of an error, and one that nobody takes any more is none.
  opening.catch(() => {});
  return opening;
}

/** Closes the file, once it is open. */
function letGo(opening: Promise<FileHandle>) {
  opening.then(file => file.close()).catch(() => {});
}

//
// The line, in a Flatpak. A helper that is canceled there goes only once its sandbox has started, so
// where an arrow key is held they would pile up, each start slowing the ones before it.
//

/** How many helpers run at once, those that are leaving included: enough for the picture being looked
 *  at, with its facts, and two thumbnails. */
const PLACES = 4;
let freePlaces = PLACES;

interface Waiting {
  readonly places: number;
  /** Takes the places, in the step that found them free. */
  readonly start: () => void;
}
const line: Waiting[] = [];

/** Lets the first in line start, and the next ones, as far as there are places. */
function letIn() {
  for (let next = line[0]; next && next.places <= freePlaces; next = line[0]) {
    line.shift();
    next.start();
  }
}

/** Starts once there are places and every earlier read has started; undefined when `signal` ends the
 *  wait. Each helper gives its own place back (`run`). */
function inLine<T>(places: number, signal: AbortSignal, start: () => Promise<T>): Promise<T | undefined> {
  return new Promise((resolve, reject) => {
    const leave = () => {
      line.splice(line.indexOf(waiting), 1);
      resolve(undefined);
      // It may have been the first, wanting more places than the next one does.
      letIn();
    };
    const waiting: Waiting = {
      places,
      start: () => {
        signal.removeEventListener("abort", leave);
        // One signal can end several reads, and let this one in before it is told itself.
        if (signal.aborted) {
          resolve(undefined);
          return;
        }
        freePlaces -= places;
        start().then(resolve, reject);
      },
    };
    line.push(waiting);
    letIn();
    if (line.includes(waiting)) {
      signal.addEventListener("abort", leave, { once: true });
    }
  });
}

//
// The helper.
//

/**
 * The picture, and a second helper beside it for the facts alone. The helper writes nothing before
 * its picture is finished, which takes up to a third of a second for a large photo; the facts come
 * in 4 to 8 ms, and cost the picture 1 to 3 (T912). A second helper that fails says nothing: the
 * picture's answer tells why.
 */
async function runWithFacts(
  helper: Helper, request: PictureRequest, asked: Asked, files: readonly [Promise<FileHandle>, Promise<FileHandle>],
  onFacts: (facts: PictureFacts) => void, givenUpMs: number,
): Promise<Answer> {
  const { signal } = request;
  // Also once the picture has answered, or `onFacts` has thrown: nothing more is wanted of either.
  const over = new AbortController();
  const end = () => over.abort();
  signal.addEventListener("abort", end, { once: true });
  const mistakes: unknown[] = [];
  let isTold = false;
  const read = async (wanted: "picture" | "facts", file: Promise<FileHandle>) => {
    const answer = await run(helper, request, asked, wanted, file, over.signal, givenUpMs);
    const isRight = wanted === "facts" ? answer.kind === "facts" : answer.kind === "pixels";
    if (isRight && (answer.kind === "facts" || answer.kind === "pixels") && !isTold && !signal.aborted) {
      isTold = true;
      try {
        onFacts(answer.facts);
      } catch (error) {
        mistakes.push(error);
        end();
      }
    }
    if (wanted === "picture") {
      end();
    }
    return answer;
  };
  const [answer] = await Promise.all([read("picture", files[0]), read("facts", files[1])]);
  signal.removeEventListener("abort", end);
  if (mistakes.length > 0) {
    // The caller's own, so the call rejects with it; both helpers have gone.
    throw mistakes[0];
  }
  return answer;
}

/** Starts the helper on `file`, which it lets go of, and reads its answer. Settles once it has gone, and
 *  its output with it; or when it is given up, so that no fault of the helper's leaves a caller waiting for
 *  good, nor a disk that does not open the file. */
function run(
  helper: Helper, request: PictureRequest, asked: Asked, wanted: "picture" | "facts", file: Promise<FileHandle>, signal: AbortSignal, givenUpMs: number,
): Promise<Answer> {
  const size = [asked.isExact ? "--fill" : "--fit", `${asked.width}x${asked.height}`];
  const [program, ...before] = helper.command;
  const args = [
    ...before,
    ...(wanted === "facts" ? ["--facts"] : size),
    "--page", String(asked.page),
    "--kinds", asked.formats.join(","),
    ...(request.isBackground ? ["--background"] : []),
  ];
  return new Promise(resolve => {
    let child: ChildProcess | undefined;
    let isLate = false;
    let isSettled = false;
    // In a Flatpak the helper is not this process's child, and a signal through the portal does not end
    // it in time (docs/proposals/pictures.md, section 5). It ends itself once nobody reads its output.
    // `close` still waits for it: it holds the other pipe, of its errors, to its end.
    const end = () => {
      if (!child) {
        // Its file is still being opened.
        settle(broken("its file could not be opened again"));
      } else if (helper.isInFlatpak) {
        child.stdout?.destroy();
      } else {
        child.kill("SIGKILL");
      }
    };
    const settle = (answer: Answer) => {
      if (isSettled) {
        return;
      }
      isSettled = true;
      clearTimeout(warning);
      clearTimeout(limit);
      signal.removeEventListener("abort", end);
      if (helper.isInFlatpak) {
        freePlaces++;
        letIn();
      }
      resolve(answer);
    };
    // One that should have ended itself and has not. The portal hands this signal on to all of its sandbox;
    // of any other, only the sandbox's outermost process hears, and leaves the helper behind.
    const warning = helper.isInFlatpak ? setTimeout(() => {
      isLate = true;
      end();
      child?.kill("SIGINT");
    }, givenUpMs * WARNED_AT) : undefined;
    const limit = setTimeout(() => {
      // Not waiting for its end, which may be what does not come. In a Flatpak this ends only the
      // program that asked the portal.
      child?.kill("SIGKILL");
      child?.stdout?.destroy();
      child?.stderr?.destroy();
      settle(broken("it had not ended in time"));
    }, givenUpMs);
    signal.addEventListener("abort", end, { once: true });

    const notStarted = (error: unknown) => settle(broken("it could not be started", asideOf(error)));
    const startOn = ({ fd }: FileHandle) => {
      try {
        child = spawn(program, args, { stdio: [fd, "pipe", "pipe"] });
      } catch (error) {
        notStarted(error);
        return;
      }
      child.on("error", error => {
        // Only a start that failed has no `close` to wait for.
        if (child?.pid === undefined) {
          notStarted(error);
        }
      });
      const { stdout, stderr } = child;
      if (!stdout || !stderr) {
        // No descriptors are left. `error` comes too, and tells which limit it was.
        return;
      }
      const reader = answerReader(asked, wanted);
      let isCut = false;
      stdout.on("error", () => {
        isCut = true;
      });
      stdout.on("data", (piece: Buffer) => {
        if (!reader.take(piece)) {
          end();
        }
      });
      const words = firstWords();
      stderr.on("error", () => {});
      stderr.on("data", words.take);
      child.on("close", status => {
        const answer = isLate ? broken("it had not ended in time") : isCut ? broken("its output failed") : reader.finish(status);
        settle(answer.kind === "broken" ? { ...answer, aside: words.text() } : answer);
      });
    };
    file.then(opened => {
      if (!isSettled) {
        startOn(opened);
      }
    }, error => settle(broken("its file could not be opened again", asideOf(error))));
    // The helper has its own copy from its start.
    letGo(file);
  });
}

/** What a developer is shown, and nobody else: the words can repeat a part of the file. */
const isForDeveloper = () => process.env.NODE_ENV !== "production";

/** The first line of the helper's errors. The rest is read, so that it never waits, and dropped. */
function firstWords() {
  const kept = Buffer.alloc(isForDeveloper() ? MAX_ASIDE : 0);
  let length = 0;
  let isWhole = kept.length === 0;
  const take = (piece: Buffer) => {
    if (isWhole) {
      return;
    }
    const newline = piece.indexOf(10);
    length += piece.copy(kept, length, 0, newline < 0 ? piece.length : newline);
    isWhole = newline >= 0 || length === kept.length;
  };
  return { take, text: () => plain(kept.toString("latin1", 0, length)) };
}

/** `text` with nothing that a terminal or a log could take for more than text. */
function plain(text: string): string {
  return text.slice(0, MAX_ASIDE).replace(/[^\x20-\x7e]/g, "?");
}

function asideOf(error: unknown): string {
  return isForDeveloper() ? plain((error as NodeJS.ErrnoException).code ?? "unknown") : "";
}

/** Takes the output piece by piece. Nothing here grows with what is sent: the line has a limit, and
 *  the pixels one buffer of the size the line said, which is no larger than what was asked. */
function answerReader(asked: Asked, wanted: "picture" | "facts") {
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
        head = broken("its first line is too long");
        return false;
      }
      piece.copy(line, lineLength, 0, length);
      lineLength += length;
      if (newline < 0) {
        return true;
      }
      head = readLine(line.toString("utf8", 0, lineLength), asked, wanted);
      rest = piece.subarray(newline + 1);
    }
    if (head.kind === "broken") {
      return false;
    }
    const room = head.kind === "pixels" ? head.pixels.rgba.length - filled : 0;
    if (rest.length > room) {
      head = broken("it sent more than it said");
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
      return broken("it ended with no answer");
    }
    if (head.kind === "broken") {
      return head;
    }
    if (status !== (head.kind === "word" ? 1 : 0)) {
      return broken("its status is not that of its answer");
    }
    if (head.kind === "pixels" && filled < head.pixels.rgba.length) {
      return broken("it ended before its last pixel");
    }
    return head;
  };

  return { take, finish };
}

/** The answer's first line. A picture's buffer is made here, once its size is believed. */
function readLine(text: string, asked: Asked, wanted: "picture" | "facts"): Answer {
  let said: Record<string, unknown>;
  try {
    said = JSON.parse(text) as Record<string, unknown>;
  } catch {
    return broken("its first line is no JSON");
  }
  if (typeof said !== "object" || said === null || said.protocol !== PROTOCOL) {
    return broken("it does not speak protocol 1");
  }
  if ("error" in said) {
    return { kind: "word", word: said.error, pages: said.pages, aside: isForDeveloper() && typeof said.detail === "string" ? plain(said.detail) : "" };
  }
  const { width, height, color, page, pages } = said;
  const format = asked.formats.find(name => name === said.kind);
  const original = said.original as Partial<PictureFacts["original"]> | undefined;
  if (!format) {
    return broken("it answered with a format that was not asked for");
  }
  // Only a PDF has more than one.
  if (!isCount(pages) || page !== asked.page || asked.page > pages || (format !== "pdf" && pages !== 1)) {
    return broken("its page is not the one that was asked for");
  }
  if (!isOriginal(original, format)) {
    return broken("it does not say the file's own size");
  }
  const facts = { format, original: { width: original.width, height: original.height, unit: original.unit }, page: asked.page, pages };
  if (width === undefined && height === undefined) {
    return { kind: "facts", facts };
  }
  if (wanted === "facts") {
    return broken("it sent pixels where the facts alone were asked for");
  }
  if (!isCount(width) || !isCount(height) || width > asked.width || height > asked.height || width * height * 4 > MAX_BYTES) {
    return broken("its size is not one that was asked for");
  }
  if (asked.isExact && (width !== asked.width || height !== asked.height)) {
    return broken("its size is not one that was asked for");
  }
  if (color !== "srgb") {
    return broken("its colors are not sRGB");
  }
  return { kind: "pixels", facts, pixels: { width, height, rgba: new Uint8Array(width * height * 4) } };
}

/** Whether a file can be this large: a picture is of whole pixels, a PDF's page of points. */
function isOriginal(said: Partial<PictureFacts["original"]> | undefined, format: PictureFormat): said is PictureFacts["original"] {
  const { width, height, unit } = said ?? {};
  if (format === "pdf") {
    return unit === "points" && isLength(width) && isLength(height) && width <= MAX_POINTS && height <= MAX_POINTS;
  }
  return unit === "pixels" && isCount(width) && isCount(height) && width <= MAX_ORIGINAL_SIDE && height <= MAX_ORIGINAL_SIDE
    // An SVG has no pixels of its own to count.
    && (format === "svg" || width * height <= MAX_ORIGINAL_PIXELS);
}

/** What an error word of the helper's means for the caller. */
function resultOf({ word, pages, aside }: Extract<Answer, { kind: "word" }>, asked: Asked, onFailed: OnFailed): PixelsResult {
  switch (word) {
    case "unsupported":
    case "damaged":
    case "locked":
    case "tooLarge":
    case "outOfTime":
      return { kind: word };
    case "noSuchPage":
      if (isCount(pages) && pages < asked.page) {
        return { kind: word, pages };
      }
      return failedFor(broken("it does not say how many pages there are"), onFailed);
    case "cannotConfine":
    case "badRequest":
    case "failed":
      return failedFor(broken(`it answered ${word}`, aside), onFailed);
    default:
      return failedFor(broken("it answered with a word that is not known"), onFailed);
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
