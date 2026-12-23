// How wide a split view's panes are drawn in the room there is (splitView.tsx), as its layout draws
// them: the same rule as arithmetic, for what must be said about them (a divider's value and its
// limits), without waiting for a frame.

export interface PaneWidths {
  /** The preferred width. None: the pane takes the rest. */
  readonly width?: number;
  readonly minWidth: number;
  readonly maxWidth?: number;
  readonly isCollapsed?: boolean;
}

/** Each pane's width as drawn in `room` points. Where the preferred widths leave the pane that
 *  takes the rest less than its least, the others give way, the one beside the rest first, each
 *  down to its own least width. */
export function drawnWidths(panes: readonly PaneWidths[], room: number): number[] {
  const drawn = panes.map((p) => (p.width === undefined || p.isCollapsed ? 0 : Math.max(p.width, p.minWidth)));
  const rest = panes.findIndex((p) => p.width === undefined);
  const left = () => room - drawn.reduce((sum, w) => sum + w, 0);
  for (let i = panes.length - 1; i >= 0; i--) {
    const missing = (panes[rest]?.minWidth ?? 0) - left();
    if (missing > 0 && drawn[i] > 0) {
      drawn[i] = Math.max(panes[i].minWidth, drawn[i] - missing);
    }
  }
  if (rest >= 0) {
    drawn[rest] = Math.max(panes[rest].minWidth, left());
  }
  return drawn;
}

/** Between what a drag or a key may take the pane at `index`, and its width as drawn. */
export function widthLimits(panes: readonly PaneWidths[], index: number, room: number): { width: number; min: number; max: number } {
  const drawn = drawnWidths(panes, room), pane = panes[index];
  const rest = panes.findIndex((p) => p.width === undefined);
  const free = rest >= 0 ? drawn[rest] - panes[rest].minWidth : 0;
  return { width: drawn[index], min: pane.minWidth, max: Math.max(pane.minWidth, Math.min(pane.maxWidth ?? Infinity, drawn[index] + free)) };
}
