// The frame an entry is shown in (frame.tsx): its size and its background, from the entry and
// the stage settings.
import { sizeOf, type Background } from "@rouge-kit/canvas";
import type { Item } from "./entries.ts";
import type { Settings } from "./state.ts";

/** The stage size an entry gets with these settings, or null for the whole stage. */
export function frameSize(item: Item, s: Pick<Settings, "size">): readonly [number, number] | null {
  return s.size === "preferred" ? sizeOf(item.entry.size) : sizeOf(s.size);
}

export function frameBackground(item: Item, s: Pick<Settings, "background">): Background {
  return s.background === "preferred" ? (item.entry.background ?? "window") : s.background;
}
