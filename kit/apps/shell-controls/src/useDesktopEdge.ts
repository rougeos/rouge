// The desktop's end edge and the column behind it: the controller of the column and of the clock
// that opens it (kit/docs/app-structure.md). Both read one state for the process.
//
// The compositor moves the edge and says when it has (@rouge-kit/shell-feed, `area`; T1731). The
// program asks: in, or back. The compositor also gives it back by itself, at a press beside the
// column, a system key, the lock. Under a compositor that says no `area` there is no column, and the
// clock opens nothing.
import { useCallback, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { askForDesktopEdge, watchDesktopArea, type DesktopArea } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface DesktopEdgeController {
  /** The compositor can move the edge. */
  readonly isAvailable: boolean;
  /** The column is asked for and not given back: what the clock says is open. */
  readonly isWanted: boolean;
  /** The edge is in, or on its way: the column's content shows. */
  readonly isIn: boolean;
  readonly toggle: () => void;
  readonly close: () => void;
}

interface Edge {
  readonly isAvailable: boolean;
  readonly isWanted: boolean;
  readonly isIn: boolean;
}

//
// Constants.
//

/** The column's width in points (design/notifications.md, section 15). */
export const COLUMN_WIDTH = 392;

//
// The state, one for the process.
//

const listeners = new Set<() => void>();
let edge: Edge = { isAvailable: false, isWanted: false, isIn: false };
let backs = 0;
let isWatching = false;

function publish(next: Edge): void {
  if (next.isAvailable === edge.isAvailable && next.isWanted === edge.isWanted && next.isIn === edge.isIn) {
    return;
  }
  edge = next;
  listeners.forEach((listener) => listener());
}

function see(area: DesktopArea | undefined): void {
  if (area === undefined) {
    publish({ isAvailable: false, isWanted: false, isIn: false });
    return;
  }
  const isIn = area.end > 0;
  // An ask that is over with the edge not in: it was given back, or refused. But for the program's
  // own `back`: one of those that is told after the next `in` was asked says nothing of that one.
  const isGivenBack = !isIn && area.backs !== backs && area.why !== "asked";
  backs = area.backs;
  publish({ isAvailable: true, isWanted: isGivenBack ? false : edge.isWanted, isIn });
}

function ask(isWanted: boolean): void {
  if (!edge.isAvailable || isWanted === edge.isWanted) {
    return;
  }
  publish({ ...edge, isWanted });
  askForDesktopEdge(isWanted ? COLUMN_WIDTH : undefined);
}

function subscribe(listener: () => void): () => void {
  if (!isWatching) {
    isWatching = true;
    const { now } = watchDesktopArea(see);
    backs = now?.backs ?? 0;
    see(now);
  }
  listeners.add(listener);
  return () => listeners.delete(listener);
}

const snapshot = () => edge;

//
// Controller.
//

export const useDesktopEdge = controller(function useDesktopEdge(): DesktopEdgeController {
  const { isAvailable, isWanted, isIn } = useSyncExternalStore(subscribe, snapshot);
  const toggle = useCallback(() => ask(!edge.isWanted), []);
  const close = useCallback(() => ask(false), []);

  return { isAvailable, isWanted, isIn, toggle, close };
});
