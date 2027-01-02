// The stage's zoom (use-stage.ts).
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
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

/** How the page is drawn over its place in the layout while a zoom glides to its scale: magnified
 *  by `scale` about the corner of the stage's content, then moved by (x, y) points. */
export interface Glide extends Offset {
  readonly scale: number;
}

/** A pinch's steps that are not drawn yet: the scale they come to, and where the fingers are. */
interface Pinched extends Offset {
  readonly scale: number;
}

const REST: Glide = { scale: 1, x: 0, y: 0 };

/** One frame of a glide covers this part of what is left of it. */
const GLIDE_STEP = 0.4;
/** What is left of a glide when its last frame lands on the scale itself. */
const GLIDE_END = 0.002;

/** The next frame of a glide. The move goes with the scale, so one point of the page stays put. */
function eased(g: Glide): Glide {
  const left = 1 - g.scale;
  if (Math.abs(left) * (1 - GLIDE_STEP) < GLIDE_END) return REST;
  return { scale: g.scale + left * GLIDE_STEP, x: g.x * (1 - GLIDE_STEP), y: g.y * (1 - GLIDE_STEP) };
}

/**
 * Along one axis, a zoom from layout scale `from` to `to`, of a page of `page` points in a stage
 * of `stage` points scrolled to `offset` and drawn with `scale` and `move` (a `Glide`'s). Returns
 * the offset that keeps what is `at` points into the stage in place, held to the range the stage
 * has at the new scale, and the move that draws the page where it is now over the new layout.
 * `isCentered`: as in `StageGeometry`.
 */
function anchored(offset: number, at: number, stage: number, page: number, pad: number, isCentered: boolean, from: number, to: number, scale: number, move: number): [number, number] {
  const start = (s: number) => pad + (isCentered ? Math.max(0, (stage - page * s) / 2) : 0);
  const drawnAt = start(from) * scale + move - offset;
  const point = (at - drawnAt) / (from * scale);
  const end = Math.max(0, page * to + 2 * pad - stage);
  const next = Math.min(end, Math.max(0, start(to) + point * to - at));
  return [next, drawnAt + next - start(to) * ((from * scale) / to)];
}

/**
 * The stage's zoom: pinches and Control with the wheel (`onZoom` on the stage), the zoom keys
 * and the Scale control. A zoom keeps the point under the pointer (or the stage's center, for
 * keys) where it is, by scrolling the stage, as far as the page's edges allow. Wheel steps and
 * keys glide to their target over a few frames; a pinch follows the fingers directly, at most one
 * step a frame: what arrives while a step is on its way to the screen is added up and drawn as the
 * next one, so a page that is slow to draw falls behind by a step and not by all of them (T3229).
 *
 * The page is laid out at the new scale and the stage scrolled once, as a zoom starts; the glide
 * is only drawn (`glide`, on the stage's content). So nothing the zoom does later moves the page
 * back under a person who scrolls while it glides (T674).
 *
 * `geometry` is called inside the zoom's own update, so what it sets is drawn with the new scale.
 * `isGliding` is true while the page may be on the screen at a glide's size and not its own.
 */
export function useStageZoom(scale: number, set: (p: Partial<Settings>) => void, stage: RefObject<HostNode | null>, geometry: () => StageGeometry | null, isGliding: RefObject<boolean>) {
  const shown = useRef(scale);
  shown.current = scale;
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const [glide, setGlide] = useState<Glide>(REST);
  const drawn = useRef<Glide>(REST);
  // The offset the zoom asked for, until it is drawn: up to then the stage's own is an older one.
  const asked = useRef<Offset | null>(null);
  const pinched = useRef<Pinched | null>(null);
  const isPinchStepShown = useRef(true);

  // Draw the page at `next`. Called inside `instantly`: the glide moves frame by frame itself, and
  // the entry's own transitions must not chase the magnification.
  const draw = useCallback((next: Glide) => {
    if (next !== REST) isGliding.current = true;
    else if (isGliding.current) {
      void notifyOnNextCommit().then(() => { if (drawn.current === REST) isGliding.current = false; });
    }
    drawn.current = next;
    setGlide(next);
  }, [isGliding]);

  // Zoom to scale `s`, keeping the page's point under (px, py) in place; `smooth` glides there.
  // Resolves once the new scale is on the screen; null when there is nothing to change.
  const apply = useCallback((s: number, px: number, py: number, smooth: boolean) => {
    const from = shown.current, was = drawn.current;
    if (s === from) return null;
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const live = stage.current ? native.scroll(stage.current) : null;
    const offset = asked.current ?? { x: live?.[0] ?? 0, y: live?.[1] ?? 0 };
    let next = offset;
    const presented = notifyOnNextCommit();
    instantly(() => {
      const g = geometry();
      let start = REST;
      if (g) {
        const [x, moveX] = anchored(offset.x, px, g.stage[0], g.page[0], g.pad, g.isCentered, from, s, was.scale, was.x);
        const [y, moveY] = anchored(offset.y, py, g.stage[1], g.page[1], g.pad, false, from, s, was.scale, was.y);
        next = { x, y };
        start = { scale: (from * was.scale) / s, x: moveX, y: moveY };
      }
      shown.current = s;
      draw(smooth ? eased(start) : REST);
      set({ scale: s });
    });
    // Sent in the same batch as the new scale, which the renderer lays out before it scrolls.
    if (stage.current) native.scrollTo(stage.current, next.x, next.y);
    asked.current = next;
    void presented.then(() => { if (asked.current === next) asked.current = null; });
    const step = () => {
      instantly(() => draw(eased(drawn.current)));
      timer.current = drawn.current === REST ? null : setTimeout(step, 16);
    };
    if (drawn.current !== REST) timer.current = setTimeout(step, 16);
    return presented;
  }, [set, stage, geometry, draw]);

  // Draws what the pinch has come to, unless a step is still on its way to the screen.
  const follow = useCallback(() => {
    const p = pinched.current;
    if (!p || !isPinchStepShown.current) return;
    pinched.current = null;
    const presented = apply(p.scale, p.x, p.y, false);
    if (!presented) return;
    isPinchStepShown.current = false;
    void presented.then(() => {
      isPinchStepShown.current = true;
      follow();
    });
  }, [apply]);

  /** Zoom by `factor` about (px, py) in the stage's points; `smooth` glides there. */
  const zoomBy = useCallback((factor: number, px: number, py: number, smooth: boolean) => {
    const from = pinched.current?.scale ?? shown.current;
    pinched.current = null;
    apply(clampZoom(from * factor), px, py, smooth);
  }, [apply]);

  const zoomTo = useCallback((s: number, px: number, py: number) => {
    pinched.current = null;
    apply(clampZoom(s), px, py, true);
  }, [apply]);

  const onZoom = useCallback((e: ZoomEvent) => {
    if (e.wheel) return zoomBy(e.scale, e.x, e.y, true);
    // Held to the limits step by step, so that fingers that turn back at a limit are followed at once.
    pinched.current = { scale: clampZoom((pinched.current?.scale ?? shown.current) * e.scale), x: e.x, y: e.y };
    follow();
  }, [zoomBy, follow]);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  return { glide: glide === REST ? null : glide, onZoom, zoomBy, zoomTo };
}
