// The stage's zoom (use-stage.ts).
import { useCallback, useEffect, useRef, type RefObject } from "react";
import { instantly, native, notifyOnNextCommit, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import type { Settings } from "./state.ts";

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 8;
const clampZoom = (s: number) => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, s));

/** What a zoom needs to know of the stage, read as each step of it is made. */
export interface StageGeometry {
  readonly stage: readonly [number, number];
  /** The page's size at 100%. */
  readonly page: readonly [number, number];
  /** The stage's padding around the page. */
  readonly pad: number;
  /** The page is centered across the stage while it is narrower. */
  readonly isCentered: boolean;
}

/** An offset of the stage's scroll. */
interface Offset {
  readonly x: number;
  readonly y: number;
}

const isSame = (a: Offset, b: Offset) => Math.abs(a.x - b.x) < 1 && Math.abs(a.y - b.y) < 1;

/**
 * Along one axis, the offset that keeps in place what is `at` points into a stage of `stage`
 * points scrolled to `offset`, as a page of `page` points goes from scale `from` to `to`; held to
 * the range the stage has at the new scale. `isCentered`: as in `StageGeometry`.
 */
function anchored(offset: number, at: number, stage: number, page: number, pad: number, isCentered: boolean, from: number, to: number): number {
  const start = (s: number) => pad + (isCentered ? Math.max(0, (stage - page * s) / 2) : 0);
  const point = (offset + at - start(from)) / from;
  const end = Math.max(0, page * to + 2 * pad - stage);
  return Math.min(end, Math.max(0, start(to) + point * to - at));
}

/**
 * The stage's zoom: pinches and Control with the wheel (`onZoom` on the stage), the zoom keys
 * and the Scale control. A zoom keeps the point under the pointer (or the stage's center, for
 * keys) where it is, by scrolling the stage, as far as the page's edges allow. Wheel steps and
 * keys glide to their target over a few frames; a pinch follows the fingers directly.
 * `geometry` is called inside the zoom's own update, so what it sets is drawn with the new scale.
 */
export function useStageZoom(scale: number, set: (p: Partial<Settings>) => void, stage: RefObject<HostNode | null>, geometry: () => StageGeometry | null) {
  const shown = useRef(scale);
  shown.current = scale;
  const target = useRef(scale);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const at = useRef<[number, number]>([0, 0]);
  // The offsets the zoom asked for since the last one known to be drawn, that one first. Until the
  // latest is drawn, the stage's own offset is an earlier one's, so the next step starts from what
  // was asked; once it is, from the stage's, wherever the person has scrolled it since.
  const asked = useRef<Offset[]>([]);
  const isDrawn = useRef(true);

  // Show scale `s`, keeping the page's point under (px, py) in place.
  const apply = useCallback((s: number, px: number, py: number) => {
    const from = shown.current;
    if (s === from) return;
    if (isDrawn.current) {
      const now = stage.current ? native.scroll(stage.current) : null;
      asked.current = [{ x: now?.[0] ?? 0, y: now?.[1] ?? 0 }];
    }
    const offset = asked.current[asked.current.length - 1]!;
    shown.current = s;
    const presented = notifyOnNextCommit();
    let next = offset;
    // Each step of a zoom lands at once: the glide below and a pinch move the zoom frame by
    // frame themselves, and the entry's own transitions must not chase the magnification.
    instantly(() => {
      const g = geometry();
      if (g) {
        next = {
          x: anchored(offset.x, px, g.stage[0], g.page[0], g.pad, g.isCentered, from, s),
          y: anchored(offset.y, py, g.stage[1], g.page[1], g.pad, false, from, s),
        };
      }
      set({ scale: s });
    });
    // Sent in the same batch as the new scale, which the renderer lays out before it scrolls: one
    // request, in the frame that shows the scale, and none after it to undo what the person does.
    if (stage.current) native.scrollTo(stage.current, next.x, next.y);
    asked.current.push(next);
    isDrawn.current = false;
    void presented.then(() => {
      const i = asked.current.indexOf(next);
      if (i < 0) return;
      asked.current.splice(0, i);
      isDrawn.current = asked.current.length === 1;
    });
  }, [set, stage, geometry]);

  const glide = useCallback(() => {
    if (timer.current) return;
    const step = () => {
      const s = shown.current, t = target.current;
      const next = Math.abs(t - s) < 0.002 * t ? t : s + (t - s) * 0.4;
      apply(next, at.current[0], at.current[1]);
      timer.current = next === t ? null : setTimeout(step, 16);
    };
    step();
  }, [apply]);

  /** Zoom by `factor` about (px, py) in the stage's points; `smooth` glides there. */
  const zoomBy = useCallback((factor: number, px: number, py: number, smooth: boolean) => {
    const base = timer.current ? target.current : shown.current;
    target.current = clampZoom(base * factor);
    at.current = [px, py];
    if (smooth) glide();
    else apply(target.current, px, py);
  }, [apply, glide]);

  const zoomTo = useCallback((s: number, px: number, py: number) => {
    target.current = clampZoom(s);
    at.current = [px, py];
    glide();
  }, [glide]);

  const onZoom = useCallback((e: ZoomEvent) => zoomBy(e.scale, e.x, e.y, e.wheel), [zoomBy]);
  // An offset the zoom did not ask for is the person's: their scroll takes over from a zoom that
  // is still gliding, whose rest lands at once, so that no later step moves the page back.
  const onScroll = useCallback((p: Offset) => {
    if (timer.current && !asked.current.some((a) => isSame(a, p))) {
      clearTimeout(timer.current);
      timer.current = null;
      apply(target.current, at.current[0], at.current[1]);
    }
  }, [apply]);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  return { onZoom, onScroll, zoomBy, zoomTo };
}
