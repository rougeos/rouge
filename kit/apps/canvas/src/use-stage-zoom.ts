// The stage's zoom (canvas.tsx).
import { useCallback, useEffect, useRef } from "react";
import { instantly, native, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import type { Settings } from "./state.ts";

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 8;
const clampZoom = (s: number) => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, s));

/**
 * The stage's zoom: pinches and Control with the wheel (`onZoom` on the stage), the zoom keys
 * and the Scale control. A zoom keeps the point under the pointer (or the stage's centre, for
 * keys) where it is, by scrolling the stage. Wheel steps and keys glide to their target over a
 * few frames; a pinch follows the fingers directly.
 */
export function useStageZoom(scale: number, set: (p: Partial<Settings>) => void, pad: number) {
  const stage = useRef<HostNode>(null); // the stage's scroll, both ways
  const offset = useRef({ x: 0, y: 0 });
  const shown = useRef(scale);
  shown.current = scale;
  const target = useRef(scale);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const at = useRef<[number, number]>([0, 0]);
  // While a zoom's scroll is being applied, the stage's own scroll reports (clamped to the old
  // size) are stale: the offset we asked for is the truth.
  const anchoring = useRef(0);

  // Show scale `s`, keeping the frame point under (px, py) in place.
  const apply = useCallback((s: number, px: number, py: number) => {
    const s0 = shown.current;
    if (s === s0) return;
    const fx = (offset.current.x + px - pad) / s0;
    const fy = (offset.current.y + py - pad) / s0;
    const p = { x: Math.max(0, fx * s + pad - px), y: Math.max(0, fy * s + pad - py) };
    offset.current = p;
    shown.current = s;
    // Each step of a zoom lands at once: the glide below and a pinch move the zoom frame by
    // frame themselves, and the entry's own transitions must not chase the magnification.
    instantly(() => set({ scale: s }));
    // A scroll asked for before the frame is laid out at its new size is clamped to the old
    // one, so ask again on the next frames until it holds.
    let tries = 0;
    const mine = ++anchoring.current;
    const scroll = () => {
      if (shown.current !== s || anchoring.current !== mine) return;
      const n = stage.current;
      if (n) native.scrollTo(n, p.x, p.y);
      const at = n ? native.scroll(n) : null;
      const held = !at || (Math.abs(at[0] - p.x) < 1 && Math.abs(at[1] - p.y) < 1);
      if (!held && ++tries < 60) setTimeout(scroll, 16);
      else setTimeout(() => { if (anchoring.current === mine) anchoring.current = 0; }, 50);
    };
    setTimeout(scroll, 0);
  }, [set, pad]);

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
  const onScroll = useCallback((p: { x: number; y: number }) => { if (!anchoring.current) offset.current = { x: p.x, y: p.y }; }, []);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  return { stage, onZoom, onScroll, zoomBy, zoomTo };
}
