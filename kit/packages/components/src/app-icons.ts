// The decoded icons of installed apps: one store for the whole app, so that an icon shown in two
// places is decoded once, and one that comes back is there in its first frame.
//
// An icon is a file that another app made. It is opened only if it is a regular file, and the base's
// confined helper decodes it (`readPixels`), never this process. Its pixels are looked at here once,
// as it is decoded: how `<AppIcon>` gives it our tile's shape (`decodeAppIcon`).
import { constants } from "node:fs";
import { open, type FileHandle } from "node:fs/promises";
import { openRegularFile, type OpenFile } from "@rouge-kit/fs";
import { readPixels } from "@rouge-kit/pictures";
import { decodedImage, type DecodedImage, type DecodedImageResult, type DecodedPixels } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

/** Gives an icon's picture for a place `side` pixels wide, or undefined where the file is none. It
 *  rejects where the file could not be read this time, and may be another. */
export type ReadIcon = (icon: AppIconFile, side: number) => Promise<DecodedImage | undefined>;

interface Kept {
  readonly icon: AppIconFile;
  readonly side: number;
  /** What to call once it is read, one for each place that shows it. */
  readonly shown: Set<() => void>;
  state: "waiting" | "reading" | "read" | "failed";
  /** Its reading was begun ahead, before anything showed it. */
  isReadAhead: boolean;
  /** It was among those that a reader has read ahead, and is among no reader's now: it goes once nothing
   *  shows it. */
  isOutdated: boolean;
  /** How many times it was read again after it failed. */
  again: number;
  image: DecodedImage | undefined;
}

/** What one reader has read ahead. */
interface Ahead {
  /** By their keys, in the order given. */
  readonly icons: ReadonlyMap<string, Pick<Kept, "icon" | "side">>;
  readonly side: number;
  /** False once the reader has ended it. */
  isReading: boolean;
}

//
// Constants.
//

/** How many are decoded at once, as `readPicture` asks of its callers: of those that are shown, and of
 *  those ahead, which begin only while no shown one is left to read. One that never ends holds up no
 *  other for good: `readPicture` gives its helper up after a time (packages/pictures/src/helper.ts). */
const AT_ONCE = 2;

/** How many times one whose read failed is read again, while something shows it. */
const MAX_AGAIN = 3;

/** What is kept of icons that nothing shows, in bytes: 455 of them at 48 points and a scale of 2, so
 *  that a launcher has its icons in place. Reading ahead stops there. */
const MAX_UNSHOWN = 16 * 1024 * 1024;

/** Alpha from which a pixel counts as opaque. */
const OPAQUE = 250;

/** Our tile in a box of 1024 (design/app-icons.md): from 96 to 928, each corner a quarter of a
 *  superellipse that spans 260 along each edge. */
const TILE_HALF = 416, CORNER = 260, EXPONENT = 2 ** 1.5;

//
// The store.
//

export class AppIcons {
  readonly #read: ReadIcon;
  readonly #maxUnshown: number;
  /** Those that nothing shows are in the order in which they were let go. */
  readonly #kept = new Map<string, Kept>();
  /** What is read ahead, by its reader: the parts of one program share this store. */
  readonly #ahead = new Map<string, Ahead>();
  /** Those of `#ahead` that gave no picture: not read ahead again. */
  readonly #withNone = new Set<string>();

  constructor(read: ReadIcon, maxUnshown = MAX_UNSHOWN) {
    this.#read = read;
    this.#maxUnshown = maxUnshown;
  }

  /** A picture of this icon at any size, for a place to draw while its own is read. */
  anyImage(icon: AppIconFile): DecodedImage | undefined {
    const start = iconKey(icon, "");
    for (const [key, kept] of this.#kept) {
      if (kept.image && key.startsWith(start)) {
        return kept.image;
      }
    }
    return undefined;
  }

  /** The icon's picture, if it is decoded. */
  image(icon: AppIconFile, side: number): DecodedImage | undefined {
    return this.#kept.get(iconKey(icon, side))?.image;
  }

  /** Has an icon read, if it is not, and keeps it until the returned function is called; `onRead` is
   *  called once it is read, if it was not. */
  show(icon: AppIconFile, side: number, onRead: () => void): () => void {
    const key = iconKey(icon, side);
    const kept: Kept = this.#kept.get(key) ?? { icon, side, shown: new Set(), state: "waiting", isReadAhead: false, isOutdated: false, again: 0, image: undefined };
    // Its own function: the same one may be given for two places.
    const call = () => onRead();
    this.#kept.set(key, kept);
    kept.shown.add(call);
    this.#readNext();
    return () => {
      kept.shown.delete(call);
      // A render that shows it elsewhere leaves it first: it is let go only once that is over.
      queueMicrotask(() => {
        this.#leave(key, kept);
        // It may have been the one that those ahead waited for.
        this.#readNext();
      });
    };
  }

  /** Has icons read before anything shows them, in their order: while no shown one is left to read, and as
   *  far as there is room, so none is let go for another. Each is read once, also one that gives no
   *  picture. The returned function ends it; what was read stays, and a later call goes on from there.
   *
   *  `reader` is who asks, by a name of its own: each has a list of its own, and none ends another's. To be
   *  called with all that this one wants: an icon of its earlier call that is not in this one (another
   *  drawing, another size, an app that is gone) is let go as soon as nothing shows it, unless another
   *  reader has it too. */
  readAhead(reader: string, icons: readonly AppIconFile[], side: number): () => void {
    const before = this.#ahead.get(reader)?.icons;
    const ahead: Ahead = { icons: new Map(icons.map(icon => [iconKey(icon, side), { icon, side }])), side, isReading: true };
    this.#ahead.set(reader, ahead);
    for (const [key, kept] of [...this.#kept]) {
      if (ahead.icons.has(key)) {
        kept.isOutdated = false;
      } else if (before?.has(key) && !this.#isAhead(key)) {
        kept.isOutdated = true;
        this.#leave(key, kept);
      }
    }
    [...this.#withNone].filter(key => !this.#isAhead(key)).forEach(key => this.#withNone.delete(key));
    this.#readNext();
    return () => {
      ahead.isReading = false;
    };
  }

  /** To be called when the list of apps comes again: one whose read failed may be read now. One that
   *  is no picture is not tried again: another drawing has another stamp. */
  tryAgain(icon: AppIconFile, side: number): void {
    const kept = this.#kept.get(iconKey(icon, side));
    if (kept?.state === "failed" && kept.again < MAX_AGAIN) {
      kept.again++;
      kept.state = "waiting";
      this.#readNext();
    }
  }

  /** Lets go of an icon if nothing shows it any more. One that is being read goes on, and is kept
   *  once it is read. */
  #leave(key: string, kept: Kept): void {
    if (kept.shown.size > 0 || kept.state === "reading" || this.#kept.get(key) !== kept) {
      return;
    }
    this.#kept.delete(key);
    if (kept.isOutdated) {
      kept.image?.release();
      return;
    }
    // One with no picture is forgotten: the next time it is shown, it is tried again.
    if (kept.image) {
      this.#kept.set(key, kept);
      this.#letGo();
    }
  }

  /** Whether a reader wants it ahead, also one that has ended its reading for now. */
  #isAhead(key: string): boolean {
    return [...this.#ahead.values()].some(({ icons }) => icons.has(key));
  }

  #readNext(): void {
    const all = [...this.#kept];
    // One that was left a moment ago may still be here.
    const waiting = all.filter(([, kept]) => kept.state === "waiting" && kept.shown.size > 0);
    const reading = all.filter(([, kept]) => kept.state === "reading");
    const ahead = reading.filter(([, kept]) => kept.isReadAhead).length;
    // No shown one waits for a place that one ahead has.
    waiting.slice(0, AT_ONCE - (reading.length - ahead)).forEach(([key, kept]) => void this.#readOne(key, kept));
    if (waiting.length === 0 && reading.every(([, kept]) => kept.shown.size === 0)) {
      this.#beginAhead(AT_ONCE - ahead);
    }
  }

  /** Begins the next ones ahead, `places` of them at most: those of the reader with the smallest pictures
   *  first, so that most icons are there soonest, and where there is no room for all. */
  #beginAhead(places: number): void {
    let left = places;
    let room = this.#maxUnshown - [...this.#kept.values()].reduce((sum, kept) => sum + (kept.state === "reading" ? kept.side ** 2 * 4 : bytesOf(kept.image)), 0);
    const lists = [...this.#ahead.values()].filter(({ isReading }) => isReading).sort((a, b) => a.side - b.side);
    for (const [key, { icon, side }] of lists.flatMap(({ icons }) => [...icons])) {
      const size = side ** 2 * 4;
      if (left === 0 || size > room) {
        return;
      }
      if (!this.#kept.has(key) && !this.#withNone.has(key)) {
        const kept: Kept = { icon, side, shown: new Set(), state: "waiting", isReadAhead: true, isOutdated: false, again: 0, image: undefined };
        this.#kept.set(key, kept);
        void this.#readOne(key, kept);
        left--;
        room -= size;
      }
    }
  }

  async #readOne(key: string, kept: Kept): Promise<void> {
    kept.state = "reading";
    try {
      kept.image = await this.#read(kept.icon, kept.side);
      kept.state = "read";
    } catch (error) {
      // An app's icon is no reason for the desktop to end.
      log(`[components] no icon from ${kept.icon.file}: ${error}`);
      kept.state = "failed";
    }
    if (kept.image) {
      this.#withNone.delete(key);
    } else if (this.#isAhead(key)) {
      this.#withNone.add(key);
    }
    this.#leave(key, kept);
    this.#readNext();
    kept.shown.forEach(call => call());
  }

  /** Lets go of the icons that nothing shows, the first to be left first, down to what is kept. */
  #letGo(): void {
    const unshown = [...this.#kept].filter(([, kept]) => kept.shown.size === 0 && kept.image);
    let size = unshown.reduce((sum, [, { image }]) => sum + bytesOf(image), 0);
    for (const [key, { image }] of unshown) {
      if (size <= this.#maxUnshown) {
        return;
      }
      size -= bytesOf(image);
      this.#kept.delete(key);
      image?.release();
    }
  }
}

/** The app's icons. */
export const appIcons = new AppIcons(async (icon, side) => {
  const pixels = await readIconPixels(icon, side);
  return pixels && kept(decodeAppIcon(pixels));
});

/** Has the icons of many apps read before anything shows them (`AppIcons.readAhead`), for a controller
 *  whose app shows them later: `reader` is its own name among those of its program, `size` is the
 *  `<AppIcon>`'s there, in points, and `scale` the display's (`useDisplayScale`). Returns the way to stop. */
export function readAppIconsAhead(reader: string, icons: readonly AppIconFile[], size: number, scale: number): () => void {
  return appIcons.readAhead(reader, icons, decodedSide(size, scale));
}

/** The pixels, each side, that an icon drawn `size` points wide is decoded at. Places of nearly one size
 *  share one picture: up to 20 points an icon has its own, so that its lines stay sharp. */
export function decodedSide(size: number, scale: number): number {
  const decoded = size <= 20 || size > 96 ? size : size <= 48 ? 48 : 96;
  return Math.ceil(decoded * scale);
}

/** How a picture is given our tile's shape, so that every app's icon has it (T2392): `square`, one
 *  opaque into its four corners, is scaled into the tile; `tile`, one opaque over the whole tile, is
 *  cut to it, here in its pixels; `other` is shown whole on a plain tile. */
export type IconShape = "square" | "tile" | "other";

/** The picture of an app's icon from its pixels, for an app that has them from somewhere else than
 *  `apps.names` (a store's catalog) and draws them with `<AppIcon>`. */
export function decodeAppIcon(pixels: DecodedPixels): DecodedImageResult {
  const shape = shapeOf(pixels);
  const result = decodedImage(shape === "tile" ? cutToTile(pixels) : pixels);
  if (result.kind === "decoded") {
    shapes.set(result.image, shape);
  }
  return result;
}

/** The shape of a picture of `decodeAppIcon`. */
export function iconShape(image: DecodedImage): IconShape {
  return shapes.get(image) ?? "other";
}

const shapes = new WeakMap<DecodedImage, IconShape>();

function shapeOf({ width, height, rgba }: DecodedPixels): IconShape {
  if (width !== height) {
    return "other";
  }
  const isOpaque = (pixel: number) => rgba[pixel * 4 + 3]! >= OPAQUE;
  // Only the pixels that lie whole inside, at any side of the edge: a picture drawn in our shape is
  // soft where a pixel lies across it.
  for (let pixel = 0; pixel < width * height; pixel++) {
    if (!isOpaque(pixel) && outsideTile(pixel, width) <= -0.75) {
      return "other";
    }
  }
  return [0, width - 1, width * (height - 1), width * height - 1].every(isOpaque) ? "square" : "tile";
}

/** The picture without what is outside our tile. Where its own edge is ours, it is left as soft as it
 *  is, not made softer a second time. */
function cutToTile({ width, height, rgba }: DecodedPixels): DecodedPixels {
  const within = new Uint8Array(rgba);
  for (let pixel = 0; pixel < width * height; pixel++) {
    const cover = Math.min(Math.max(0.5 - outsideTile(pixel, width), 0), 1);
    within[pixel * 4 + 3] = Math.min(within[pixel * 4 + 3]!, Math.round(255 * cover));
  }
  return { width, height, rgba: within };
}

/** How far the middle of a pixel of a square picture `side` wide is outside our tile, in pixels;
 *  negative inside. */
function outsideTile(pixel: number, side: number): number {
  const unit = 1024 / side;
  const u = Math.abs((pixel % side + 0.5) * unit - 512) - (TILE_HALF - CORNER);
  const v = Math.abs((Math.floor(pixel / side) + 0.5) * unit - 512) - (TILE_HALF - CORNER);
  const out = u > 0 && v > 0 ? ((u / CORNER) ** EXPONENT + (v / CORNER) ** EXPONENT) ** (1 / EXPONENT) * CORNER : Math.max(u, v);
  return (out - CORNER) / unit;
}

/** The picture, or none where the pixels are refused. It throws where there is no room for it now. */
function kept(result: DecodedImageResult): DecodedImage | undefined {
  if (result.kind === "tooLarge") {
    throw new Error("there is no room for it now");
  }
  return result.kind === "decoded" ? result.image : undefined;
}

async function readIconPixels(icon: AppIconFile, side: number): Promise<DecodedPixels | undefined> {
  const directory = await open(icon.folder, constants.O_DIRECTORY | constants.O_RDONLY);
  try {
    const opened = await openRegularFile(directory, icon.file);
    if (opened.kind === "notRegular" || opened.kind === "invalidName") {
      return undefined;
    }
    if (opened.kind !== "opened") {
      throw new Error(`it cannot be opened (${opened.kind})`);
    }
    try {
      const result = await readPixels({
        file: opened.file,
        size: { width: side, height: side },
        fit: "contain",
        formats: ["svg", "png"],
        isBackground: true,
        // Never given up: an icon takes a moment, and is kept for the next time.
        signal: new AbortController().signal,
      });
      if (result.kind === "failed" || result.kind === "outOfTime") {
        throw new Error(`it cannot be decoded now (${result.kind})`);
      }
      return result.kind === "pixels" ? result.pixels : undefined;
    } finally {
      await close(opened.file);
    }
  } finally {
    await close(directory);
  }
}

/** One that does not close loses nothing of what was read. */
async function close(file: FileHandle | OpenFile): Promise<void> {
  try {
    await file.close();
  } catch (error) {
    log(`[components] an icon's file did not close: ${error}`);
  }
}

/** One that was drawn anew has another stamp, and so another key. No path has a NUL. */
export function iconKey(icon: AppIconFile, side: number | ""): string {
  return [icon.folder, icon.file, icon.stamp, side].join("\0");
}

function bytesOf(image: DecodedImage | undefined): number {
  return image ? image.width * image.height * 4 : 0;
}
