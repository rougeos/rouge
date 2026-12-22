// What the middle of the black bar holds (T194): BarCenter's controller
// (kit/docs/app-structure.md), so that the rules can move to the shell's piece as they are, the
// system's reports in place of the entry's buttons. It returns states, never words.
//
// The owner, 2026-12-22: "we will need to build this as a unified system with the now playing, as
// they are mutually exclusive", then: "I don't want to have the now playing disappear when an
// overlay appears, and I want to keep the previous anmation of overlays starting from 50% width.
// But expanding now playing should be exclusive with the overlay." So the indicator stays in the
// bar whatever happens; what excludes each other is what comes out under the bar: the
// indicator's panel, and the overlay's pill.
//
// The rules, as a small state machine (the entry's notes say the same for the owner):
//
// - Rest: nothing under the bar. The indicator, if something plays, is in the bar.
// - Overlay: a system change shows in the pill, grown from half its size. It stays 1.5 s after
//   the last change (2 s for words), and at least 1 s at rest once out, then goes back.
// - Panel: the pointer (or a press) brought the indicator's panel out.
//
// - A change while the pill shows: the same pill, its content changing in place (a new level
//   moves, another kind cross-fades); the time starts again. Never two pills.
// - A change while the panel is out: shown in the panel's lower row, in place of the position, for
//   as long as it would have stayed in the pill (or, the alternative, held until the panel has
//   gone back, then shown in the pill). The panel closing ends it.
// - The pointer asking for the panel while the pill shows: the pill goes back at once, and the
//   panel comes out once the pill has gone (the pointer's act wins over a passing status).
// - Playback starting, stopping or changing track changes nothing under the bar; around a notch, a
//   new track's title waits for the pill to go back.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { BAR_GROW, BAR_REST_MS, barStay, type BarWhilePanel, type SystemChange, type SystemReport } from "./bar-center.ts";

//
// Types.
//

/** What is under the middle of the bar. */
export type BarCenterHolds = "rest" | "panel" | "overlay";

export interface BarCenterController {
  readonly holds: BarCenterHolds;
  /** The change the pill shows; kept while it goes back, so that its content leaves with it. */
  readonly change: SystemChange | undefined;
  readonly isOverlayShown: boolean;
  /** The panel may not come out: the pill is out, or going back. */
  readonly isPanelBlocked: boolean;
  /** The change shown in the panel's lower row while the panel is out, if any. */
  readonly panelChange: SystemChange | undefined;
  /** A change held until the panel has gone back (the alternative), if any. */
  readonly heldChange: SystemChange | undefined;
}

//
// Hook.
//

export const useBarCenter = controller(function useBarCenter(
  hasNowPlaying: boolean,
  report: SystemReport | undefined,
  isPanelWanted: boolean,
  whilePanel: BarWhilePanel,
): BarCenterController {
  // A report given from the start (a picture) shows at once.
  const [change, setChange] = useState<SystemChange | undefined>(report?.change);
  const [isOverlayShown, setOverlayShown] = useState(report !== undefined);
  const [isLeaving, setLeaving] = useState(false);
  const [panelChange, setPanelChange] = useState<SystemChange | undefined>(undefined);
  const [heldChange, setHeldChange] = useState<SystemChange | undefined>(undefined);
  const isShownRef = useRef(isOverlayShown);
  const shownAt = useRef(Date.now());
  const seen = useRef(report?.serial);
  const hide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const left = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const panelHide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const release = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const isPanelBlocked = isOverlayShown || isLeaving;
  const isPanelOpen = hasNowPlaying && isPanelWanted && !isPanelBlocked;

  // The pill goes back; the panel may come out once its way back is over.
  const hideOverlay = () => {
    clearTimeout(hide.current);
    isShownRef.current = false;
    setOverlayShown(false);
    setLeaving(true);
    clearTimeout(left.current);
    left.current = setTimeout(() => setLeaving(false), BAR_GROW.duration);
  };

  const showOverlay = (c: SystemChange) => {
    const now = Date.now();
    setChange(c);
    clearTimeout(left.current);
    setLeaving(false);
    if (!isShownRef.current) {
      isShownRef.current = true;
      shownAt.current = now;
      setOverlayShown(true);
    }
    clearTimeout(hide.current);
    const until = Math.max(now + barStay(c), shownAt.current + BAR_GROW.duration + BAR_REST_MS);
    hide.current = setTimeout(hideOverlay, until - now);
  };

  // Each new report: in the panel while it is out (or held, the alternative), in the pill if not.
  const serial = report?.serial;
  useEffect(() => {
    if (report === undefined || serial === seen.current) {
      return;
    }
    seen.current = serial;
    if (isPanelOpen && whilePanel === "inPanel") {
      setPanelChange(report.change);
      clearTimeout(panelHide.current);
      panelHide.current = setTimeout(() => setPanelChange(undefined), barStay(report.change));
      return;
    }
    if (isPanelOpen) {
      setHeldChange(report.change);
      return;
    }
    showOverlay(report.change);
  }, [serial]);

  // The pointer asks for the panel while the pill shows: the pill goes back at once.
  useEffect(() => {
    if (isPanelWanted && hasNowPlaying && isShownRef.current) {
      hideOverlay();
    }
  }, [isPanelWanted]);

  // The panel gone back: a change in it ends with it; a held one shows in the pill once the
  // panel's way back is over, so that the two shapes never cross.
  useEffect(() => {
    if (isPanelOpen) {
      return undefined;
    }
    clearTimeout(panelHide.current);
    setPanelChange(undefined);
    if (heldChange === undefined) {
      return undefined;
    }
    const held = heldChange;
    release.current = setTimeout(() => {
      setHeldChange(undefined);
      showOverlay(held);
    }, BAR_GROW.duration);
    return () => clearTimeout(release.current);
  }, [isPanelOpen, heldChange]);

  useEffect(
    () => () => {
      [hide, left, panelHide, release].forEach(t => clearTimeout(t.current));
    },
    [],
  );

  const holds: BarCenterHolds = isOverlayShown ? "overlay" : isPanelOpen ? "panel" : "rest";
  return { holds, change, isOverlayShown, isPanelBlocked, panelChange, heldChange };
});
