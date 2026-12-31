// The states of the docking round held for pictures (T2905).
import type { Rect, Screen, Side } from "./halves-geometry.ts";
import { startingWindows } from "./halvesDesktop.tsx";
import type { WindowStart } from "./halvesWindow.tsx";

export type HeldId = "left" | "right" | "filled" | "moving";

export interface Held {
  readonly windows: readonly WindowStart[];
  readonly target?: Side;
}

export function heldState(id: HeldId, screen: Screen): Held {
  const [log, files, note] = startingWindows(screen) as [WindowStart, WindowStart, WindowStart];
  const midway: Rect = [4, 80, Math.round((note.size[0] + screen.w / 2) / 2), Math.round((note.size[1] + screen.h - 120) / 2)];
  switch (id) {
    case "left": return { windows: [log, files, { ...note, at: [8, 150] }], target: "left" };
    case "right": return { windows: [log, files, { ...note, at: [screen.w - note.size[0] - 8, 170] }], target: "right" };
    case "moving": return { windows: [log, files, { ...note, midway }] };
    case "filled": return { windows: [log, { ...files, side: "right" }, { ...note, side: "left" }] };
  }
}
