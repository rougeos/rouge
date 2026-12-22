// What an entry file declares. An entry file is any `*.canvas.tsx`; each named export made with
// `entry()` is one entry in the canvas: a title, a render function with fixed props and fake
// data, and optional settings for the stage.
import type { ReactNode } from "react";
import type { Fixture } from "./fake.ts";

/** Stage sizes by name, in points: [width, height]. `free` fills the stage; `content` makes the
 *  stage the entry's own size plus the padding, so nothing in it is clipped. */
export const STAGE_SIZES = {
  free: null,
  content: null,
  popup: [320, 240],
  phone: [390, 780],
  "800x600": [800, 600],
  "1280x800": [1280, 800],
  "1920x1080": [1920, 1080],
} as const satisfies Record<string, readonly [number, number] | null>;

export type StageSizeName = keyof typeof STAGE_SIZES;
export type StageSize = StageSizeName | readonly [number, number];

/**
 * What the stage shows behind an entry. `window`: the main surface; `sunken`: a well cut into a
 * surface; `checker`: a checkerboard, for translucent things; `image`: a colourful backdrop, for
 * frosted surfaces.
 */
export type Background = "window" | "sunken" | "checker" | "image";

export interface EntrySettings {
  /** Where the entry sits in the sidebar, as a path: `Components/Button`. Default: the file's
   *  name (without `.canvas.tsx`), under its folder when entries come from several folders. */
  group?: string;
  /** The preferred stage size: a name or [width, height]. Default: `free`. */
  size?: StageSize;
  /** The preferred background. Default: `window`. */
  background?: Background;
  /** Space between the stage's edge and the entry, in points. Default: 24 (0 for a screen
   *  that sets a size of 800x600 or more). */
  padding?: number;
  /** Centre the entry in the stage. Default: true when the size is `free` or `popup`. */
  center?: boolean;
  /** A throwaway SQLite database for the entry, made from this fixture each time the entry
   *  is opened: SQL text, or a function given the database. Live queries read it. */
  db?: Fixture;
  /** The fixed time the entry sees through `useNow()` (ISO text, a Date or milliseconds).
   *  Default: 2026-01-15T09:30:00Z. */
  now?: string | number | Date;
  /** What moves on purpose while the entry is otherwise still: the ids of elements that do (a
   *  caret, a spinner), or `true` when the entry plays by itself. The check that an entry's
   *  first frame is its settled frame (D70) leaves these out. Default: nothing moves. */
  moving?: true | readonly string[];
  /** A fixture that a check opens, not a page: left out of the sidebar, its filter and the arrow
   *  keys unless the canvas's "Show hidden" setting is on. The control API still lists it (with
   *  `hidden: true`) and opens it, and `snapshot` still draws it. Default: false. */
  hidden?: boolean;
  /** Other words the sidebar's filter finds the entry by, besides its group and title (the
   *  owner's "dropdown" for the menus and selects, T337). Default: none. */
  keywords?: readonly string[];
}

export interface Entry extends EntrySettings {
  readonly kind: "canvas-entry";
  title: string;
  /** Called inside the stage on each render; put state in components, not here. */
  render: () => ReactNode;
  /** Declaration order (a module's exports are listed alphabetically, not in source order). */
  readonly seq: number;
}

let seq = 0;

/** Declares an entry: `export const Primary = entry("Primary", () => <Button primary />, { group: "Components/Button" })`. */
export function entry(title: string, render: () => ReactNode, settings: EntrySettings = {}): Entry {
  return { ...settings, kind: "canvas-entry", title, render, seq: seq++ };
}

export function isEntry(v: unknown): v is Entry {
  return !!v && typeof v === "object" && (v as Entry).kind === "canvas-entry" && typeof (v as Entry).render === "function";
}

/** The size in points an entry asks for, or null for `free`. */
export function sizeOf(size: StageSize | undefined): readonly [number, number] | null {
  if (!size) return null;
  if (Array.isArray(size)) return size as readonly [number, number];
  return STAGE_SIZES[size as StageSizeName] ?? null;
}
