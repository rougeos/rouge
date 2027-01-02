// A press on a list's or a grid's empty ground that sweeps: the rows under it are selected as the
// pointer moves (selection.ts, `swept`), and the list scrolls while the pointer is held at its top or
// bottom, or past them. Shift adds to what was selected, Command turns each row swept the other way,
// Escape gives back what was selected before. A press that does not travel clears the selection,
// unless Shift or Command is held.
//
// The press is followed by the element's `track` event, on the box around the list. Where the sweep
// started is kept in the list's content, so that it stays on its row as the list scrolls.
import { native, type HostNode, type TrackEvent } from "@rouge-kit/react";
import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { EMPTY, swept, type Mods, type Rows, type SelectionState } from "./selection.ts";

/** The travel that makes a press a sweep, in points: a press's own slop. */
const TRAVEL = 4;
/** How near the list's top or bottom the pointer makes it scroll, in points, and how fast at the
 *  edge and past it, in points a second; as a list's rows dragged into another order. */
const ZONE = 28;
const SPEED = 600;
const TICK_MS = 16;

/** A box: from its start edge and top, its width and height, in points. */
export type SweepBox = readonly [x: number, y: number, width: number, height: number];

export interface SweepOptions {
  readonly rows: Rows;
  /** The selection as drawn now. */
  readonly state: SelectionState;
  /** What takes the keyboard as a sweep starts. */
  readonly holder: RefObject<HostNode | null>;
  /** The list, for its scroll. */
  readonly listRef: RefObject<HostNode | null>;
  /** The height of the list's content, its insets with it. */
  readonly contentHeight: () => number;
  /** The keys under `box`, which is in the list's content, in display order. `width` is the list's. */
  readonly hit: (box: SweepBox, width: number) => readonly string[];
  /** A press that nothing is to be done with yet: a name is being edited. */
  readonly isHeld: () => boolean;
  /** useSelectable's. */
  readonly sweep: (next: SelectionState, before: SelectionState, told: readonly string[] | undefined, isFinal: boolean) => readonly string[] | undefined;
  /** useSelectable's: a press that did not travel, on a name's edit that the app ended. */
  readonly pressEmpty: (mods: Mods) => void;
}

interface Gesture {
  readonly mods: Mods;
  readonly before: SelectionState;
  /** Pressed while a name was edited: no sweep of it. */
  readonly isIdle: boolean;
  readonly press: readonly [number, number];
  at: readonly [number, number];
  size: readonly [number, number];
  /** The list's scroll: at the press, and now. */
  from: number;
  scroll: number;
  isMoving: boolean;
  told: readonly string[] | undefined;
  timer: ReturnType<typeof setInterval> | undefined;
  ticked: number;
}

/** How fast the list scrolls with the pointer at `y` in a box `height` high: none in the middle. */
export function edgeSpeed(y: number, height: number): number {
  const zone = Math.min(ZONE, height / 4);
  if (y < zone) {
    return -SPEED * Math.min(1, (zone - y) / zone);
  }
  return y > height - zone ? SPEED * Math.min(1, (y - height + zone) / zone) : 0;
}

export function useSweep(options: SweepOptions) {
  // The press's handler and the timer reach what is drawn now through this.
  const now = useRef(options);
  now.current = options;
  const gesture = useRef<Gesture | undefined>(undefined);
  // What is drawn of it: the box from where it started to the pointer, cut to the list's own.
  const [box, setBox] = useState<SweepBox | undefined>(undefined);
  // Where the list goes with the change being drawn, so that both are of one frame.
  const pending = useRef<number | undefined>(undefined);
  useLayoutEffect(() => {
    const y = pending.current;
    pending.current = undefined;
    const list = now.current.listRef.current;
    if (y !== undefined && list) {
      native.scrollTo(list, 0, y);
    }
  });

  const draw = (g: Gesture, isFinal: boolean) => {
    const { rows, hit, sweep } = now.current;
    const [width, height] = g.size;
    const x = Math.min(width, Math.max(0, g.at[0])), y = Math.min(height, Math.max(0, g.at[1]));
    // The start, in the content; the pointer, in the content.
    const x0 = g.press[0], y0 = g.press[1] + g.from, y1 = y + g.scroll;
    const under = hit([Math.min(x0, x), Math.min(y0, y1), Math.abs(x - x0), Math.abs(y1 - y0)], width);
    g.told = sweep(swept(g.before, rows, under, g.mods, y1 < y0), g.before, g.told, isFinal);
    if (!isFinal) {
      const top = Math.min(height, Math.max(0, y0 - g.scroll));
      setBox([Math.min(x0, x), Math.min(top, y), Math.abs(x - x0), Math.abs(y - top)]);
    }
  };

  const end = () => {
    const g = gesture.current;
    gesture.current = undefined;
    if (g?.timer !== undefined) {
      clearInterval(g.timer);
    }
    setBox(undefined);
  };
  useEffect(() => end, []);

  const tick = () => {
    const g = gesture.current, list = now.current.listRef.current;
    if (!g || !list) {
      return;
    }
    const at = performance.now();
    const passed = Math.min(50, at - g.ticked) / 1000;
    g.ticked = at;
    const speed = edgeSpeed(g.at[1], g.size[1]);
    let scroll = g.scroll;
    if (speed !== 0) {
      scroll = Math.min(Math.max(0, now.current.contentHeight() - g.size[1]), Math.max(0, scroll + speed * passed));
      if (scroll !== g.scroll) {
        pending.current = scroll;
      }
    } else {
      // The wheel and the scroll bar move the list under a sweep too.
      scroll = native.scroll(list)?.[1] ?? scroll;
    }
    if (scroll !== g.scroll) {
      g.scroll = scroll;
      draw(g, false);
    }
  };

  const onTrack = (e: TrackEvent) => {
    const { isHeld, state, sweep, pressEmpty, listRef } = now.current;
    const mods: Mods = { shift: e.shift, cmd: e.cmd };
    if (e.phase === "down") {
      end();
      const g: Gesture = {
        mods, before: state, isIdle: isHeld(), press: [e.x, e.y], at: [e.x, e.y], size: [e.w, e.h],
        from: 0, scroll: 0, isMoving: false, told: undefined, timer: undefined, ticked: 0,
      };
      gesture.current = g;
      if (!g.isIdle && !mods.shift && !mods.cmd) {
        g.told = sweep(EMPTY, g.before, undefined, false);
      }
      const list = listRef.current;
      // A press on a row that sweeps never reached the row.
      if (!g.isIdle && now.current.holder.current) {
        native.focus(now.current.holder.current);
      }
      g.from = g.scroll = (list && native.scroll(list)?.[1]) || 0;
      return;
    }
    const g = gesture.current;
    if (!g) {
      return;
    }
    g.at = [e.x, e.y];
    g.size = [e.w, e.h];
    g.isMoving ||= Math.abs(e.dx) > TRAVEL || Math.abs(e.dy) > TRAVEL;
    if (e.phase === "move") {
      if (g.isMoving && !g.isIdle) {
        if (g.timer === undefined) {
          g.ticked = performance.now();
          g.timer = setInterval(tick, TICK_MS);
        }
        draw(g, false);
      }
      return;
    }
    if (g.isIdle) {
      // The press that left a name's field, where the app ended the edit.
      if (!g.isMoving && !isHeld()) {
        pressEmpty(g.mods);
      }
    } else if (e.canceled) {
      sweep(g.before, g.before, g.told, true);
    } else if (g.isMoving) {
      draw(g, true);
    } else {
      // Nothing was swept: what the press itself did stands.
      sweep(g.mods.shift || g.mods.cmd ? g.before : EMPTY, g.before, g.told, true);
    }
    end();
  };

  return { onTrack, box };
}
