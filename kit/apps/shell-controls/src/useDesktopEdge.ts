// The desktop's end edge and the column behind it: the controller of the column and of the clock
// that opens it (kit/docs/app-structure.md). Both read one state for the process.
//
// The compositor moves the edge and says when it has (@rouge-kit/shell-feed, `area`; T1731). The
// program asks: in, or back. The compositor also gives it back by itself, at a press beside the
// column, a system key, the lock. Under a compositor that says no `area` there is no column, and the
// clock opens nothing. The key that goes to what waits opens it where nothing does.
import { useCallback, useSyncExternalStore } from "react";
import type { MenuRowSide } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import { askForDesktopEdge, watchDesktopArea, watchWaitingKey, type DesktopArea } from "@rouge-kit/shell-feed";

//
// Types.
//

/** The bar's row, for a column that the arrows along the bar came to. */
export interface BarRow {
  /** On along the bar. */
  readonly step: (side: MenuRowSide) => void;
  /** The clock's place in it, for a screen reader. */
  readonly place: Text | undefined;
}

export interface DesktopEdgeController {
  /** The compositor can move the edge. */
  readonly isAvailable: boolean;
  /** The column is asked for and not given back: what the clock says is open. */
  readonly isWanted: boolean;
  /** The edge is in, or on its way: the column's content shows. */
  readonly isIn: boolean;
  /** The arrows along the bar brought the column, not a press. */
  readonly row: BarRow | undefined;
  readonly toggle: () => void;
  readonly close: () => void;
  /** A key that came to the column and to nothing in it. */
  readonly hear: (key: { readonly key: string }) => void;
  readonly openFrom: (row: BarRow) => void;
  /** The arrows are the column's from now on. */
  readonly goIn: () => void;
  /** The arrows go on from the column to a menu of the bar, which opens now: the edge is given back once
   *  that has the keyboard (`keyboardLeft`). Given back before, the window beside would have the keyboard
   *  between, and the menu would be refused. */
  readonly leave: () => void;
  /** The column's surface lost the keyboard. */
  readonly keyboardLeft: () => void;
}

interface Edge {
  readonly isAvailable: boolean;
  readonly isWanted: boolean;
  readonly isIn: boolean;
  readonly row: BarRow | undefined;
}

//
// Constants.
//

/** The edge is given back this long after `leave` whatever the column hears: a menu that does not come
 *  must not leave the keyboard with a column that the person went away from. */
const LEAVES_WITHIN_MS = 1000;

/** The column's width in points (design/notifications.md, section 15). */
export const COLUMN_WIDTH = 392;

//
// The state, one for the process.
//

const listeners = new Set<() => void>();
const AWAY: Edge = { isAvailable: false, isWanted: false, isIn: false, row: undefined };
let edge = AWAY;
let backs = 0;
let isWatching = false;
let leaving: ReturnType<typeof setTimeout> | undefined;

function publish(next: Edge): void {
  if (next.isAvailable === edge.isAvailable && next.isWanted === edge.isWanted && next.isIn === edge.isIn && next.row === edge.row) {
    return;
  }
  if (!next.isWanted) {
    clearTimeout(leaving);
    leaving = undefined;
  }
  edge = next;
  listeners.forEach((listener) => listener());
}

function see(area: DesktopArea | undefined): void {
  if (area === undefined) {
    publish(AWAY);
    return;
  }
  const isIn = area.end > 0;
  // An ask that is over with the edge not in: it was given back, or refused. But for the program's
  // own `back`: one of those that is told after the next `in` was asked says nothing of that one.
  const isGivenBack = !isIn && area.backs !== backs && area.why !== "asked";
  backs = area.backs;
  const isWanted = !isGivenBack && edge.isWanted;
  publish({ isAvailable: true, isWanted, isIn, row: isWanted ? edge.row : undefined });
}

function ask(isWanted: boolean, row?: BarRow): void {
  if (!edge.isAvailable || isWanted === edge.isWanted) {
    return;
  }
  publish({ ...edge, isWanted, row });
  askForDesktopEdge(isWanted ? COLUMN_WIDTH : undefined);
}

function subscribe(listener: () => void): () => void {
  if (!isWatching) {
    isWatching = true;
    const { now } = watchDesktopArea(see);
    backs = now?.backs ?? 0;
    see(now);
    watchWaitingKey((place) => {
      if (place === "nothing") {
        ask(true);
      }
    });
  }
  listeners.add(listener);
  return () => listeners.delete(listener);
}

const snapshot = () => edge;

//
// Controller.
//

export const useDesktopEdge = controller(function useDesktopEdge(): DesktopEdgeController {
  const { isAvailable, isWanted, isIn, row } = useSyncExternalStore(subscribe, snapshot);
  const toggle = useCallback(() => ask(!edge.isWanted), []);
  const close = useCallback(() => ask(false), []);
  const goIn = useCallback(() => publish({ ...edge, row: undefined }), []);
  const hear = useCallback(({ key }: { readonly key: string }) => {
    if (key === "Escape") {
      close();
    } else if (key === "ArrowRight" || key === "ArrowLeft") {
      edge.row?.step(key === "ArrowRight" ? 1 : -1);
    }
  }, []);
  const openFrom = useCallback((from: BarRow) => {
    // Back to it at once, before the edge was given back.
    clearTimeout(leaving);
    leaving = undefined;
    publish({ ...edge, row: from });
    ask(true, from);
  }, []);
  const leave = useCallback(() => {
    leaving ??= setTimeout(close, LEAVES_WITHIN_MS);
  }, []);
  const keyboardLeft = useCallback(() => {
    if (leaving !== undefined) {
      close();
    }
  }, []);

  return { isAvailable, isWanted, isIn, row, toggle, close, hear, openFrom, goIn, leave, keyboardLeft };
});
