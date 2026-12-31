import type { ZoomViewHandle } from "@rouge-kit/components";

export const MIN_SCALE = 0.1;
export const MAX_SCALE = 3;
const STEPS = [MIN_SCALE, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, MAX_SCALE];

// Step from an unfinished command, at the precision Kit returns.
export function stepZoom<W extends "fit-width">(view: ZoomViewHandle<W> | null, step: -1 | 1, zoomTo: (next: number) => void) {
  if (!view) {
    return;
  }
  const from = Math.fround(view.target().scale);
  const next = step < 0 ? STEPS.findLast(value => Math.fround(value) < from) : STEPS.find(value => Math.fround(value) > from);
  if (next !== undefined) {
    zoomTo(next);
  }
}
