// A folder of the dock as its card shows it: the newest items, each with its name, its kind and its
// small picture (T774). It is followed all the time and not from the press on, so that the card is
// whole in its first frame.
//
// - A file that is still being written shows its kind's icon, until it has been left alone for a while:
//   no picture is made of half a file. One that had a picture keeps it meanwhile.
// - The pictures that the first frame shows are read ahead; the others while the card is open, and they
//   are let go as it closes.
import type { FileKind } from "@rouge-kit/components";
import { fileKind, isArriving, pictureFormat } from "./fileKind.ts";
import { followFolder, type FolderItem, type FolderReading } from "./folderItems.ts";
import { folderPictures, type HeldPicture, type PictureWanted } from "./folderPictures.ts";

//
// Types.
//

export interface ShownItem<P> {
  readonly id: string;
  /** Its name as text, on one line. */
  readonly label: string;
  /** The name as on disk. */
  readonly name: string | Uint8Array;
  /** Undefined for a file of no kind that we know. */
  readonly kind: FileKind | "folder" | undefined;
  readonly picture: P | undefined;
}

export type ShownFolder<P> =
  /** Not read yet. */
  | { readonly kind: "pending" }
  | { readonly kind: "missing" }
  | { readonly kind: "unreadable" }
  /** `count` is of all that is in it. */
  | { readonly kind: "read"; readonly count: number; readonly items: readonly ShownItem<P>[] };

/** An item whose picture is to be read, at most `side` pixels wide and high. */
export interface ItemPicture extends PictureWanted {
  readonly item: FolderItem;
  readonly side: number;
}

export interface FolderContents<P> {
  /** The same object until something changes. */
  readonly now: () => ShownFolder<P>;
  readonly subscribe: (onChange: () => void) => () => void;
  /** How large the pictures are, in the display's pixels. */
  readonly setSide: (side: number) => void;
  readonly setIsOpen: (isOpen: boolean) => void;
  readonly end: () => void;
}

//
// Constants.
//

/** Left alone for this long, a file is whole. */
const STILL_MS = 2000;

/** The items in the card's first frame: three lines of four, and the line that shows under them. */
const IN_SIGHT = 16;

//
// Functions.
//

export function folderContents<P extends HeldPicture>(
  path: string | Uint8Array, readPicture: (wanted: ItemPicture, signal: AbortSignal) => Promise<P | undefined>, follow = followFolder,
): FolderContents<P> {
  const listeners = new Set<() => void>();
  let reading: FolderReading | undefined;
  let shown: ShownFolder<P> = { kind: "pending" };
  let side = 0;
  let isOpen = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const show = () => {
    shown = reading?.kind !== "read" ? (reading ?? { kind: "pending" }) : {
      kind: "read",
      count: reading.count,
      items: reading.items.map(({ id, name, isFolder }) => {
        const label = labelOf(name);
        return { id, label, name, kind: isFolder ? "folder" : fileKind(label), picture: pictures.of(id) };
      }),
    };
    listeners.forEach(onChange => onChange());
  };

  const pictures = folderPictures(readPicture, show);

  /** Asks for the pictures of what is still, and again when the next file has become so. */
  const look = () => {
    clearTimeout(timer);
    const items = reading?.kind === "read" && side > 0 ? reading.items.slice(0, isOpen ? undefined : IN_SIGHT) : [];
    const now = Date.now();
    const wanted: ItemPicture[] = [];
    let next = Infinity;
    for (const item of items) {
      const { id, changedMs, isFolder } = item;
      const label = labelOf(item.name);
      if (isFolder || isArriving(label) || !pictureFormat(label)) {
        continue;
      }
      // One from a clock that is ahead of ours is not waited for.
      const left = changedMs > now ? 0 : changedMs + STILL_MS - now;
      if (left > 0) {
        next = Math.min(next, left);
      } else {
        wanted.push({ id, version: `${changedMs} ${side}`, item, side });
      }
    }
    pictures.want(new Set(items.map(({ id }) => id)), wanted);
    if (next < Infinity) {
      timer = setTimeout(look, next + 1);
    }
  };

  const followed = follow(path, told => {
    reading = told;
    look();
    show();
  });

  return {
    now: () => shown,
    subscribe: onChange => {
      listeners.add(onChange);
      return () => void listeners.delete(onChange);
    },
    setSide: to => {
      if (to !== side) {
        side = to;
        look();
      }
    },
    setIsOpen: to => {
      if (to !== isOpen) {
        isOpen = to;
        look();
      }
    },
    end: () => {
      followed.end();
      clearTimeout(timer);
      listeners.clear();
      pictures.end();
    },
  };
}

/** Bytes that are no text show as the sign for that, and what would break the line as a space. */
/** A name on one line, without the characters that turn the direction of writing: they show another name than it has. */
export const labelOf = (name: string | Uint8Array): string =>
  (typeof name === "string" ? name : Buffer.from(name).toString()).replace(/[\p{Cc}\p{Zl}\p{Zp}]/gu, " ").replace(/\p{Bidi_Control}/gu, "");
