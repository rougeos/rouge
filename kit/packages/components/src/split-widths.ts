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
 *  here: more or fewer than one such pane, and a pane with a width between it and a pane with a share
 *  (a divider beside a share moves room between the two panes beside it, so they stand in one run). */
export function restIndex(panes: readonly PaneWidths[]): number {
  const flexible = panes.flatMap((p, i) => (p.width === undefined ? [i] : []));
  const rest = flexible.filter((i) => panes[i].share === undefined);
  if (rest.length !== 1) {
    throw new Error(`SplitView: exactly one pane has neither a width nor a share, and takes the room that is left. Here ${rest.length} have neither.`);
  }
  if (flexible[flexible.length - 1] - flexible[0] !== flexible.length - 1) {
    throw new Error("SplitView: a pane with a share has no pane with a width between it and the one that takes the room that is left: it stands beside that one, or beside another with a share.");
  }
  return rest[0];
}

/** A share that can be meant. An app's saved file may hold anything. */
const usable = (share: number | undefined) => (share !== undefined && share > 0 && Number.isFinite(share) ? share : 0);

/** How the room that the widths leave is weighed: each share as given, and for the pane that takes
 *  the rest what they leave of 1. Shares that add up to 1 or more would leave it nothing: they are
 *  scaled down together, so that it has an equal part, one of as many as there are panes that divide
 *  the room, and they keep their proportions. A share that is no number above 0 counts as 0, and its
 *  pane is drawn at its least width. A hidden pane keeps its weight out of what the others divide. */
export function weights(panes: readonly PaneWidths[]): number[] {
  const rest = restIndex(panes);
  const of = panes.map((p) => usable(p.share));
  const sum = of.reduce((all, w) => all + w, 0);
  if (sum >= 1) {
    const count = panes.filter((p) => p.share !== undefined).length;
    return of.map((w, i) => (i === rest ? 1 / (count + 1) : (w / sum) * (count / (count + 1))));
  }
  of[rest] = 1 - sum;
  return of;
}

/** Each pane's width as drawn in `room` points. The panes with a width have it, and what they leave
 *  is divided by the weights, none below its least width. Too narrow, those that divide it are the
 *  first to give way, each down to its least width; then those with a width, the last one first. */
export function drawnWidths(panes: readonly PaneWidths[], room: number): number[] {
  const rest = restIndex(panes), of = weights(panes);
  // The rest comes last, so that it has exactly what the others leave.
  let open = panes.flatMap((p, i) => (p.width === undefined && !p.isCollapsed && i !== rest ? [i] : [])).concat(rest);
  const least = open.reduce((sum, i) => sum + panes[i].minWidth, 0);
  const drawn = panes.map((p) => (p.width === undefined || p.isCollapsed ? 0 : Math.max(p.width, p.minWidth)));
  const left = () => room - drawn.reduce((sum, w) => sum + w, 0);
  for (let i = panes.length - 1; i >= 0; i--) {
    const missing = least - left();
    if (missing > 0 && drawn[i] > 0) {
      drawn[i] = Math.max(panes[i].minWidth, drawn[i] - missing);
    }
  }
  // As a flex layout does: whoever would be under its least width has that, and the others divide
  // what is then left.
  let free = Math.max(least, left());
  for (;;) {
    const total = open.reduce((sum, i) => sum + of[i], 0);
    const under = open.filter((i) => (total > 0 ? (of[i] / total) * free : 0) < panes[i].minWidth);
    if (under.length === 0 || under.length === open.length) {
      let given = 0;
      open.forEach((i, at) => {
        drawn[i] = under.length > 0 ? panes[i].minWidth : at === open.length - 1 ? free - given : (of[i] / total) * free;
        given += drawn[i];
      });
      return drawn;
    }
    under.forEach((i) => {
      drawn[i] = panes[i].minWidth;
      free -= drawn[i];
    });
    open = open.filter((i) => !under.includes(i));
  }
}

/** The pane on the other side of the divider that changes the pane at `index`: the next one shown
 *  toward the pane that takes the rest. */
export function partnerOf(panes: readonly PaneWidths[], index: number): number {
  const rest = restIndex(panes), step = index < rest ? 1 : -1;
  let i = index + step;
  while (i !== rest && panes[i].isCollapsed) {
    i += step;
  }
  return i;
}

export interface WidthLimits {
  readonly width: number;
  readonly min: number;
  readonly max: number;
}

/** The width of the pane at `index` as drawn, and between what a drag or a key may take it. A pane
 *  with a share takes only from the pane on the other side of its divider; one with a width from all
 *  that divide the room it leaves. */
export function widthLimits(panes: readonly PaneWidths[], index: number, room: number): WidthLimits {
  const drawn = drawnWidths(panes, room), pane = panes[index];
  const from = pane.share === undefined ? undefined : partnerOf(panes, index);
  const spare = panes.map((p, i) => (i === index || p.width !== undefined || p.isCollapsed || (from !== undefined && i !== from) ? 0 : drawn[i] - p.minWidth));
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
  const drawn = drawnWidths(panes, room), of = weights(panes), from = partnerOf(panes, index);
  return ((of[index] + of[from]) * Math.round(width)) / (drawn[index] + drawn[from]);
}

/** What is kept of panes, by their places. */
export type KeptSizes = Readonly<Record<number, number>>;

/** Only the shares that are not the app's own already. */
const changed = (panes: readonly PaneWidths[], shares: readonly (readonly [number, number])[]): KeptSizes =>
  Object.fromEntries(shares.filter(([i, share]) => panes[i].share !== undefined && !(Math.abs(panes[i].share! - share) < 1e-9)));

/** The other panes' shares that change when the pane at `index` is made `width` wide: the one on the
 *  other side of its divider, where that has a share. Empty for a pane with a width. */
export function otherSizes(panes: readonly PaneWidths[], index: number, room: number, width: number): KeptSizes {
  if (panes[index].share === undefined) {
    return {};
  }
  const of = weights(panes), from = partnerOf(panes, index);
  const left = of[index] + of[from] - keptSize(panes, index, room, width);
  return changed(panes, of.map((share, i) => [i, i === from ? left : share] as const).filter(([i]) => i !== index));
}

/** What is kept when the pane at `before` and the next one shown, both panes by share (the one that
 *  takes the rest among them), each get half of what the two have together, or as near as their
 *  least widths allow; the others stay. Empty when that changes nothing, and beside a pane with a
 *  width of its own. */
export function evenSizes(panes: readonly PaneWidths[], before: number, room: number): KeptSizes {
  const after = panes.findIndex((p, i) => i > before && !p.isCollapsed);
  if (after < 0 || panes[before].width !== undefined || panes[after].width !== undefined) {
    return {};
  }
  const drawn = drawnWidths(panes, room), total = drawn[before] + drawn[after];
  const width = Math.min(total - panes[after].minWidth, Math.max(panes[before].minWidth, total / 2));
  if (Math.abs(width - drawn[before]) < 0.5) {
    return {};
  }
  const of = weights(panes), pair = of[before] + of[after];
  return changed(panes, of.map((share, i) => [i, i === before ? (pair * width) / total : i === after ? (pair * (total - width)) / total : share] as const));
}
