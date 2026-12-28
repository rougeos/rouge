// How wide a split view's panes are drawn in the room there is (splitView.tsx), as its layout draws
// them: the same rule as arithmetic, for what must be said about them (a divider's value and its
// limits) and for the share a drag leaves, without waiting for a frame.

export interface PaneWidths {
  /** Keeps this width, in points. */
  readonly width?: number;
  /** Keeps this share, from 0 to 1, of the room that the widths leave. With neither, a pane takes what is left. */
  readonly share?: number;
  readonly minWidth: number;
  readonly maxWidth?: number;
  readonly isCollapsed?: boolean;
}

/** The place of the pane that takes the room that is left. What the types cannot refuse is refused
 *  here: more or fewer than one such pane, and a share anywhere but beside it (the divider between
 *  the two is then the only one that moves the share). */
export function restIndex(panes: readonly PaneWidths[]): number {
  const rest = panes.flatMap((p, i) => (p.width === undefined && p.share === undefined ? [i] : []));
  if (rest.length !== 1) {
    throw new Error(`SplitView: exactly one pane has neither a width nor a share, and takes the room that is left. Here ${rest.length} have neither.`);
  }
  const shares = panes.flatMap((p, i) => (p.share === undefined ? [] : [i]));
  if (shares.length > 1 || shares.some((i) => Math.abs(i - rest[0]) !== 1)) {
    throw new Error("SplitView: one pane at most has a share, and it stands beside the pane that takes the room that is left.");
  }
  return rest[0];
}

/** Each pane's width as drawn in `room` points. The panes with a width have it, and what they leave
 *  is divided by the share. Too narrow, the two that divide it are the first to give way, each down
 *  to its least width; then those with a width, the last one first. */
export function drawnWidths(panes: readonly PaneWidths[], room: number): number[] {
  const rest = restIndex(panes);
  const shared = panes.findIndex((p) => p.share !== undefined && !p.isCollapsed);
  const least = panes[rest].minWidth + (panes[shared]?.minWidth ?? 0);
  const drawn = panes.map((p) => (p.width === undefined || p.isCollapsed ? 0 : Math.max(p.width, p.minWidth)));
  const left = () => room - drawn.reduce((sum, w) => sum + w, 0);
  for (let i = panes.length - 1; i >= 0; i--) {
    const missing = least - left();
    if (missing > 0 && drawn[i] > 0) {
      drawn[i] = Math.max(panes[i].minWidth, drawn[i] - missing);
    }
  }
  const divided = Math.max(least, left());
  const ofShare = shared < 0 ? 0 : Math.min(divided - panes[rest].minWidth, Math.max(panes[shared].minWidth, panes[shared].share! * divided));
  return drawn.map((w, i) => (i === rest ? divided - ofShare : i === shared ? ofShare : w));
}

export interface WidthLimits {
  readonly width: number;
  readonly min: number;
  readonly max: number;
}

/** The width of the pane at `index` as drawn, and between what a drag or a key may take it: up to
 *  what the panes that take the rest can spare. */
export function widthLimits(panes: readonly PaneWidths[], index: number, room: number): WidthLimits {
  const drawn = drawnWidths(panes, room), pane = panes[index];
  const spare = panes.map((p, i) => (i === index || p.width !== undefined || p.isCollapsed ? 0 : drawn[i] - p.minWidth));
  const most = drawn[index] + spare.reduce((sum, w) => sum + w, 0);
  return { width: drawn[index], min: pane.minWidth, max: Math.max(pane.minWidth, Math.min(pane.maxWidth ?? Infinity, most)) };
}

/** What the pane at `index` keeps when it is `width` wide: its width in whole points, or the share
 *  that draws this width in this room. The share is not rounded, so that it draws the same pixel
 *  when it is given back. */
export function keptSize(panes: readonly PaneWidths[], index: number, room: number, width: number): number {
  if (panes[index].share === undefined) {
    return Math.round(width);
  }
  const drawn = drawnWidths(panes, room);
  return Math.round(width) / (drawn[index] + drawn[restIndex(panes)]);
}
