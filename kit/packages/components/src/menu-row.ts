// The walk along menus that stand side by side (menuRow.tsx): Left and Right, where the open menu has
// no use for them, close it and open the next one, round at the ends. MenuBar's titles walk the same way.
//
// The next one is found by where each is drawn: what is seen to the right is to the right, in either
// reading direction, and what is not drawn now is no stop.
import { t, type Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { createContext, useContext, useEffect, useRef } from "react";

//
// Types.
//

/** To the right, or to the left, as seen. */
export type MenuRowSide = 1 | -1;

/** One menu of the row, or another thing that opens from it. */
export interface MenuRowStop {
  /** Its element in the row, with `measure`. */
  readonly node: () => HostNode | null;
  /** The keys came to it. */
  readonly open: () => void;
  /** They went on from it. */
  readonly close: () => void;
}

export interface MenuRowWalk {
  /** Returns the way to take it out again. */
  readonly add: (stop: MenuRowStop) => () => void;
  readonly step: (from: MenuRowStop, side: MenuRowSide) => void;
  /** Its place among those that are drawn, from the one at the left; undefined where it is not. */
  readonly placeOf: (stop: MenuRowStop) => { readonly at: number; readonly of: number } | undefined;
}

/** What a stop is given by its row. */
export interface MenuRowSelf {
  /** `isHeld`: the key was held down and came again by itself. One press goes one step: the compositor
   *  gives a bar's surface one menu for each (desktop/compositor/README.md). */
  readonly step: (side: MenuRowSide, isHeld: boolean) => void;
  /** "3 of 6", for a screen reader, as it is now. */
  readonly place: () => Text | undefined;
}

//
// The walk.
//

export function menuRowWalk(rectOf: (node: HostNode) => readonly [number, number, number, number] | null): MenuRowWalk {
  const stops = new Set<MenuRowStop>();
  const seen = (): MenuRowStop[] =>
    [...stops]
      .flatMap(stop => {
        const node = stop.node();
        const rect = node && rectOf(node);
        return rect && rect[2] > 0 ? [{ stop, x: rect[0] }] : [];
      })
      .sort((a, b) => a.x - b.x)
      .map(({ stop }) => stop);

  return {
    add: stop => {
      stops.add(stop);
      return () => stops.delete(stop);
    },
    step: (from, side) => {
      const line = seen();
      const at = line.indexOf(from);
      // One that went from the row while it was open: on from the end it is left by.
      const next = at < 0 ? line.at(side > 0 ? 0 : -1) : line[(at + side + line.length) % line.length];
      if (next && next !== from) {
        from.close();
        next.open();
      }
    },
    placeOf: stop => {
      const line = seen();
      const at = line.indexOf(stop);
      return at < 0 ? undefined : { at: at + 1, of: line.length };
    },
  };
}

//
// In a row.
//

export const MenuRowContext = createContext<MenuRowWalk | undefined>(undefined);

/** Makes what opens from `box` a stop of the row it is in; undefined where it is in none. */
export function useMenuRowStop(box: { readonly current: HostNode | null }, stop: Omit<MenuRowStop, "node">): MenuRowSelf | undefined {
  const walk = useContext(MenuRowContext);
  const latest = useRef(stop);
  latest.current = stop;
  const own = useRef<MenuRowStop>(undefined);
  own.current ??= { node: () => box.current, open: () => latest.current.open(), close: () => latest.current.close() };
  const self = own.current;
  useEffect(() => walk?.add(self), [walk]);
  return walk && { step: (side, isHeld) => { if (!isHeld) walk.step(self, side); }, place: () => placeText(walk.placeOf(self)) };
}

export function placeText(place: ReturnType<MenuRowWalk["placeOf"]>): Text | undefined {
  if (!place) {
    return undefined;
  }
  const { at, of } = place;
  return t`${at} of ${of}`;
}
