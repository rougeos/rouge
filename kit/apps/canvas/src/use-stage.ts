// The stage's size and zoom for the shown entry (stage.tsx): the frame's size from the entry and
// the settings, the size a free entry gets once zoomed (the stage's own), the zoom by pinch,
// Control with the wheel, the zoom keys and the Scale control. Shared by the canvas window
// (canvas.tsx) and the focused canvas (focusCanvas.tsx).
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { addKeyListener, native, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import type { Item } from "./entries.ts";
import { frameSize } from "./frame-size.ts";
import type { Settings } from "./state.ts";
import { useStageZoom } from "./use-stage-zoom.ts";

/** One zoom key press multiplies or divides by this. */
const KEY_STEP = 1.25;
/** The stage's padding around a sized frame (`p-8`). */
const STAGE_PAD = 32;

export interface StageView {
  /** The frame's size from the entry and the settings; null for a free entry. */
  readonly sized: readonly [number, number] | null;
  /** The size the frame is drawn at: `sized`, or the stage's own for a zoomed free entry. */
  readonly size: readonly [number, number] | null;
  /** The entry is sized to its content. */
  readonly isFit: boolean;
  /** A free entry shown zoomed, at the stage's size. */
  readonly isFreeZoom: boolean;
  readonly freeSize: [number, number] | null;
  readonly box: RefObject<HostNode | null>;
  readonly scroll: RefObject<HostNode | null>;
  readonly onZoom: (e: ZoomEvent) => void;
  readonly onScroll: (p: { x: number; y: number }) => void;
  /** Zooms to a scale about the stage's centre (the Scale control, the control API). */
  readonly onScale: (s: number) => void;
}

export function useStage(current: Item | undefined, settings: Settings, set: (p: Partial<Settings>) => void): StageView {
  const sized = current ? frameSize(current, settings) : null;
  // A free entry fills the stage; zoomed, it gets the stage's size and is magnified like a
  // sized one, so the stage scrolls over it.
  const [freeSize, setFreeSize] = useState<[number, number] | null>(null);
  const isFreeZoom = !!current && !sized && settings.scale !== 1 && !!freeSize;
  const size = sized ?? (isFreeZoom ? freeSize : null);
  const isFit = !!current && (settings.size === "preferred" ? current.entry.size : settings.size) === "content";
  const pad = sized ? STAGE_PAD : 0;
  const zoom = useStageZoom(settings.scale, set, pad);
  const box = useRef<HostNode>(null);
  const stageCentre = useCallback((): [number, number] => {
    const r = box.current ? native.rect(box.current) : null;
    if (r && !sized) setFreeSize([Math.round(r[2]), Math.round(r[3])]);
    return r ? [r[2] / 2, r[3] / 2] : [400, 300];
  }, [sized]);
  // A free entry shown zoomed (a kept setting) needs the stage's size once it is drawn.
  useEffect(() => {
    if (current && !sized && settings.scale !== 1 && !freeSize) {
      const t = setTimeout(stageCentre, 50);
      return () => clearTimeout(t);
    }
  }, [current?.id, sized, settings.scale, freeSize, stageCentre]);
  // Before a free entry is zoomed the first time, take the stage's size.
  const onZoom = useCallback((e: ZoomEvent) => { stageCentre(); zoom.onZoom(e); }, [stageCentre, zoom.onZoom]);
  const onScale = useCallback((s: number) => { const [x, y] = stageCentre(); zoom.zoomTo(s, x, y); }, [stageCentre, zoom.zoomTo]);
  useEffect(() => addKeyListener((k) => {
    const key = k.key;
    if (k.alt) return;
    if (key === "=" || key === "+") { const [x, y] = stageCentre(); zoom.zoomBy(KEY_STEP, x, y, true); }
    else if (key === "-" || key === "_") { const [x, y] = stageCentre(); zoom.zoomBy(1 / KEY_STEP, x, y, true); }
    else if (key === "0") { const [x, y] = stageCentre(); zoom.zoomTo(1, x, y); }
  }), [stageCentre, zoom.zoomBy, zoom.zoomTo]);
  return { sized, size, isFit, isFreeZoom, freeSize, box, scroll: zoom.stage, onZoom, onScroll: zoom.onScroll, onScale };
}
