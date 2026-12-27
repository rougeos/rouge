// What is under the bar, and when (T555; the Desktop prototype's rules, T194): one thing at a time, a
// system change's overlay or the now-playing panel. The owner, 2026-12-22: "I don't want to have the
// now playing disappear when an overlay appears, and I want to keep the previous anmation of overlays
// starting from 50% width. But expanding now playing should be exclusive with the overlay." And
// 2026-12-23: "I don't want the special case for the volume change while the panel is out. The volume
// overlay should replace the now playing overlay. The now playing overlay can be shown again
// afterwards if the pointer is still hovering the bar." So the now-playing item stays in the bar
// whatever happens, and under the bar:
//
// - Rest: nothing.
// - A change: the overlay's pill grows out of the bar with it. It stays 1.5 s after the last
//   change of a level (the volume), 2 s after words (Caps Lock), and at least 1 s at rest once
//   out, then goes back.
// - Another change while the pill shows: the same pill, its content changing in place (a new level
//   moves, another kind cross-fades); the time starts again. Never two pills.
// - The panel: the pointer (or a press) asks for it. It comes out only while the pill is neither
//   out nor going back.
// - A change while the panel is out: the panel's shape becomes the pill, where it is, with the
//   change in it (`replacement`), for as long as any overlay stays. Then it becomes the panel again
//   if the pointer has stayed over it or the bar, and goes back into the bar if it has not.
// - The pointer asking for the panel while the pill shows: the pill goes back at once, and the
//   panel comes out once it has gone (the pointer's act wins over a passing status). The pointer
//   that was there before the change asks for nothing by staying.
// - Playback starting, stopping or changing track changes nothing under the bar, but that with
//   nothing playing there is no panel.
//
// It knows no source of changes: its controller (useBarCenter) and the canvas give them to `show`.
import { useEffect, useRef, useState } from "react";
import { OVERLAY_GROW, OVERLAY_REST_MS, overlayStay, type SystemChange } from "./overlay.ts";

//
// Types.
//

export interface CenterRules {
  /** The change the pill shows; kept while it goes back, so that its content leaves with it. */
  readonly change: SystemChange | undefined;
  readonly isOverlayShown: boolean;
  /** The panel may not come out: the pill is out, or going back. */
  readonly isPanelBlocked: boolean;
  /** The change that has taken the panel's place, in the panel's own shape, if any. */
  readonly replacement: SystemChange | undefined;
  /** A change happened. */
  readonly show: (change: SystemChange) => void;
}

//
// Hook.
//

export const useCenterRules = (hasNowPlaying: boolean, isPanelWanted: boolean): CenterRules => {
  const [change, setChange] = useState<SystemChange | undefined>(undefined);
  const [isOverlayShown, setOverlayShown] = useState(false);
  const [isLeaving, setLeaving] = useState(false);
  const [replacement, setReplacement] = useState<SystemChange | undefined>(undefined);
  const isPanelBlocked = isOverlayShown || isLeaving;
  const pill = useRef({
    isShown: false,
    shownAt: 0,
    hide: undefined as ReturnType<typeof setTimeout> | undefined,
    left: undefined as ReturnType<typeof setTimeout> | undefined,
    replaced: undefined as ReturnType<typeof setTimeout> | undefined,
    /** Until when the panel's shape is the one under the bar, once it is not the panel's own. */
    panelUntil: 0,
  });
  const isPanelOpen = useRef(false);
  isPanelOpen.current = hasNowPlaying && isPanelWanted && !isPanelBlocked;

  useEffect(
    () => () => {
      const p = pill.current;
      [p.hide, p.left, p.replaced].forEach(t => clearTimeout(t));
    },
    [],
  );

  // The pill goes back; the panel may come out once its way back is over.
  const hideOverlay = () => {
    const p = pill.current;
    clearTimeout(p.hide);
    p.isShown = false;
    setOverlayShown(false);
    setLeaving(true);
    clearTimeout(p.left);
    p.left = setTimeout(() => setLeaving(false), OVERLAY_GROW.duration);
  };

  // The change in the panel's place ends: the panel again, or the shape's way back into the bar.
  const endReplacement = () => {
    const p = pill.current;
    clearTimeout(p.replaced);
    p.panelUntil = Date.now() + OVERLAY_GROW.duration;
    setReplacement(undefined);
  };

  const show = (next: SystemChange) => {
    const p = pill.current;
    const now = Date.now();
    // In the panel's shape while it is the one out, going back included: never a second one.
    if (isPanelOpen.current || now < p.panelUntil) {
      p.panelUntil = now + overlayStay(next) + OVERLAY_GROW.duration;
      setReplacement(next);
      clearTimeout(p.replaced);
      p.replaced = setTimeout(endReplacement, overlayStay(next));
      return;
    }
    setChange(next);
    clearTimeout(p.left);
    setLeaving(false);
    if (!p.isShown) {
      p.isShown = true;
      p.shownAt = now;
      setOverlayShown(true);
    }
    clearTimeout(p.hide);
    const until = Math.max(now + overlayStay(next), p.shownAt + OVERLAY_GROW.duration + OVERLAY_REST_MS);
    p.hide = setTimeout(hideOverlay, until - now);
  };

  // The pointer asks for the panel while a change shows: the change goes at once.
  useEffect(() => {
    if (!isPanelWanted || !hasNowPlaying) {
      return;
    }
    if (pill.current.isShown) {
      hideOverlay();
    } else if (replacement !== undefined) {
      endReplacement();
    }
  }, [isPanelWanted]);

  return { change, isOverlayShown, isPanelBlocked, replacement, show };
};
