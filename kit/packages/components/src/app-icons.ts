// The decoded icons of installed apps: one store for the whole app, so that an icon shown in two
// places is decoded once, and one that comes back is there in its first frame.
//
// An icon is a file that another app made. It is opened only if it is a regular file, and the base's
// confined helper decodes it (`readPicture`), never this process.
import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { openRegularFile } from "@rouge-kit/fs";
import { readPicture } from "@rouge-kit/pictures";
import type { DecodedImage } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

/** Gives an icon's picture for a place `side` pixels wide, or undefined where it has none. */
export type ReadIcon = (icon: AppIconFile, side: number) => Promise<DecodedImage | undefined>;

interface Kept {
  readonly icon: AppIconFile;
  readonly side: number;
  /** What to call once it is read, one for each place that shows it. */
  readonly shown: Set<() => void>;
  state: "waiting" | "reading" | "read";
  image: DecodedImage | undefined;
}

//
// Constants.
//

/** How many are decoded at once, as `readPicture` asks of its callers. */
const AT_ONCE = 2;

/** What is kept of icons that nothing shows, in bytes: 256 of them at 64 points and a scale of 2, so
 *  that a launcher opens again with its icons in place. */
const MAX_UNSHOWN = 16 * 1024 * 1024;

//
// The store.
//

export class AppIcons {
  readonly #read: ReadIcon;
  readonly #maxUnshown: number;
  /** Those that nothing shows are in the order in which they were let go. */
  readonly #kept = new Map<string, Kept>();

  constructor(read: ReadIcon, maxUnshown = MAX_UNSHOWN) {
    this.#read = read;
    this.#maxUnshown = maxUnshown;
  }

  /** The icon's picture, if it is decoded. */
  image(icon: AppIconFile, side: number): DecodedImage | undefined {
    return this.#kept.get(iconKey(icon, side))?.image;
  }

  /** Has an icon read, if it is not, and keeps it until the returned function is called; `onRead` is
   *  called once it is read, if it was not. */
  show(icon: AppIconFile, side: number, onRead: () => void): () => void {
    const key = iconKey(icon, side);
    const kept: Kept = this.#kept.get(key) ?? { icon, side, shown: new Set(), state: "waiting", image: undefined };
    // Its own function: the same one may be given for two places.
    const call = () => onRead();
    this.#kept.set(key, kept);
    kept.shown.add(call);
    this.#readNext();
    return () => {
      kept.shown.delete(call);
      // A render that shows it elsewhere leaves it first: it is let go only once that is over.
      queueMicrotask(() => this.#leave(key, kept));
    };
  }

  /** Lets go of an icon if nothing shows it any more. One that is being read goes on, and is kept
   *  once it is read. */
  #leave(key: string, kept: Kept): void {
    if (kept.shown.size > 0 || kept.state === "reading" || this.#kept.get(key) !== kept) {
      return;
    }
    this.#kept.delete(key);
    // One with no picture is forgotten: the next time it is shown, it is tried again.
    if (kept.image) {
      this.#kept.set(key, kept);
      this.#letGo();
    }
  }

  #readNext(): void {
    const all = [...this.#kept];
    const free = AT_ONCE - all.filter(([, kept]) => kept.state === "reading").length;
    all.filter(([, kept]) => kept.state === "waiting").slice(0, free).forEach(([key, kept]) => void this.#readOne(key, kept));
  }

  async #readOne(key: string, kept: Kept): Promise<void> {
    kept.state = "reading";
    try {
      kept.image = await this.#read(kept.icon, kept.side);
    } catch (error) {
      // An app's icon is no reason for the desktop to end.
      log(`[components] no icon from ${kept.icon.file}: ${error}`);
    }
    kept.state = "read";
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
  const directory = await open(icon.folder, constants.O_DIRECTORY | constants.O_RDONLY);
  try {
    const opened = await openRegularFile(directory, icon.file);
    if (opened.kind !== "opened") {
      return undefined;
    }
    try {
      const result = await readPicture({
        file: opened.file,
        size: { width: side, height: side },
        fit: "contain",
        formats: ["svg", "png"],
        isBackground: true,
        // Never given up: an icon takes a moment, and is kept for the next time.
        signal: new AbortController().signal,
      });
      return result.kind === "picture" ? result.image : undefined;
    } finally {
      await opened.file.close();
    }
  } finally {
    await directory.close();
  }
});

/** One that was drawn anew has another stamp, and so another key. No path has a NUL. */
export function iconKey(icon: AppIconFile, side: number): string {
  return [icon.folder, icon.file, icon.stamp, side].join("\0");
}

function bytesOf(image: DecodedImage | undefined): number {
  return image ? image.width * image.height * 4 : 0;
}
