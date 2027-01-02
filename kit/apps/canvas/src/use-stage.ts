// The stage's size and zoom for the shown entry (stage.tsx): the frame's size from the entry and
// the settings, the size a free entry gets once zoomed (the stage's own), the zoom by pinch,
// Control with the wheel, the zoom keys and the Scale control. Shared by the canvas window
// (canvas.tsx) and the focused canvas (focusCanvas.tsx).
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { addKeyListener, instantly, native, notifyOnNextCommit, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import type { Item } from "./entries.ts";
import { frameSize, isContentFit } from "./frame-size.ts";
import type { Settings } from "./state.ts";
import { useStageZoom, type Glide, type StageGeometry } from "./use-stage-zoom.ts";

/** One zoom key press multiplies or divides by this. */
const KEY_STEP = 1.25;
/** The stage's padding around a sized frame (`p-8`). */
const STAGE_PAD = 32;

/** The drawn size of an element that publishes its rectangle (`measure`), once it is drawn. */
function drawnSize(node: HostNode | null): [number, number] | null {
  const r = node ? native.rect(node) : null;
  return r && r[2] > 0 ? [r[2], r[3]] : null;
}

export interface StageView {
  /** The frame's size from the entry and the settings; null for a free entry. */
  readonly sized: readonly [number, number] | null;
  /** The size the frame is drawn at: `sized`, or the stage's own for a zoomed free entry. */
  readonly size: readonly [number, number] | null;
  /** The entry is sized to its content. */
  readonly isFit: boolean;
  /** A free entry shown zoomed, at the stage's size. */
  readonly isFreeZoom: boolean;
  /** How the stage's content is drawn while a zoom glides; null at rest. */
  readonly glide: Glide | null;
  readonly freeSize: [number, number] | null;
  /** The box of an entry sized to its content, which the entry's own size at 100% is read from. */
  readonly fitBox: RefObject<HostNode | null>;
  /** That size, once it was needed: the room a zoomed page takes in the stage is made from it. */
  readonly fitSize: readonly [number, number] | null;
  readonly box: RefObject<HostNode | null>;
  readonly scroll: RefObject<HostNode | null>;
  readonly onZoom: (e: ZoomEvent) => void;
  readonly onScroll: () => void;
  /** Zooms to a scale about the stage's centre (the Scale control, the control API). */
  readonly onScale: (s: number) => void;
}

export function useStage(current: Item | undefined, settings: Settings, set: (p: Partial<Settings>) => void): StageView {
  const sized = current ? frameSize(current, settings) : null;
  // A free entry fills the stage; zoomed, it gets the stage's size and is magnified like a
  // sized one, so the stage scrolls over it.
  const [freeSize, setFreeSize] = useState<[number, number] | null>(null);
  const isFit = !!current && isContentFit(current, settings);
  const box = useRef<HostNode>(null);
  const scroll = useRef<HostNode>(null); // the stage's scroll, both ways
  // An entry sized to its content has its size from its layout, so it is read from the screen:
  // as a zoom starts, and as a zoomed page is scrolled, in case the entry has changed. While a
  // zoom glides it is on the screen at another size than its own, so the last one read stands.
  const fitBox = useRef<HostNode>(null);
  const [fitSize, setFitSize] = useState<readonly [number, number] | null>(null);
  const lastFitSize = useRef<readonly [number, number] | null>(null);
  const isGliding = useRef(false);
  const readFitSize = useCallback(() => {
    if (isGliding.current) return lastFitSize.current;
    const now = drawnSize(fitBox.current);
    if (now) {
      lastFitSize.current = now;
      setFitSize((was) => (was && Math.abs(was[0] - now[0]) < 0.5 && Math.abs(was[1] - now[1]) < 0.5 ? was : now));
    }
    return now;
  }, []);
  const [sizedW, sizedH] = sized ?? [];
  const geometry = useCallback((): StageGeometry | null => {
    const stage = drawnSize(box.current);
    const page = sizedW !== undefined && sizedH !== undefined ? [sizedW, sizedH] as const : isFit ? readFitSize() : stage;
    return stage && page ? { stage, page, pad: sizedW !== undefined ? STAGE_PAD : 0, isCentered: isFit } : null;
  }, [sizedW, sizedH, isFit, readFitSize]);
  const zoom = useStageZoom(settings.scale, set, scroll, geometry, isGliding);
  // Zoomed back to 100%, a free entry keeps its size until the glide has ended.
  const isFreeZoom = !!current && !sized && !isFit && (settings.scale !== 1 || !!zoom.glide) && !!freeSize;
  const size = sized ?? (isFreeZoom ? freeSize : null);
  const stageCentre = useCallback((): [number, number] => {
    const r = box.current ? native.rect(box.current) : null;
    // The same size is kept as it is: a pinch asks at each of its steps, and must not render the
    // canvas for nothing (T3229).
    if (r && !sized) {
      const w = Math.round(r[2]), h = Math.round(r[3]);
      setFreeSize((was) => (was?.[0] === w && was[1] === h ? was : [w, h]));
    }
    return r ? [r[2] / 2, r[3] / 2] : [400, 300];
  }, [sized]);
  // A free entry shown zoomed (a kept setting) needs the stage's size once it is drawn.
  useEffect(() => {
    if (current && !sized && settings.scale !== 1 && !freeSize) {
      const t = setTimeout(stageCentre, 50);
      return () => clearTimeout(t);
    }
  }, [current?.id, sized, settings.scale, freeSize, stageCentre]);
  // An entry sized to its content that opens in a stage already zoomed, or is loaded again there:
  // its size is read once the frame with it has been drawn, or once the glide it opened in ends.
  const isFitZoom = isFit && settings.scale !== 1;
  const isAtRest = !zoom.glide;
  useLayoutEffect(() => {
    if (!isFitZoom) return;
    let isShown = true;
    void notifyOnNextCommit().then(() => {
      if (isShown) {
        instantly(readFitSize);
      }
    });
    return () => { isShown = false; };
  }, [current, isFitZoom, isAtRest, readFitSize]);
  const onScroll = useCallback(() => {
    if (isFitZoom) {
      instantly(readFitSize);
    }
  }, [isFitZoom, readFitSize]);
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
  return { sized, size, isFit, isFreeZoom, glide: zoom.glide, freeSize, fitBox, fitSize, box, scroll, onZoom, onScroll, onScale };
}
