// What the middle of the black bar holds (T194; the owner, 2026-12-22: "we will need to build this
// as a unified system with the now playing, as they are mutually exclusive"): BarCenter's
// controller (kit/docs/app-structure.md), so that the rules can move to the shell's piece as they
// are, the system's reports in place of the entry's buttons. It returns states, never words.
//
// The rules, as a small state machine (the entry's notes say the same for the owner):
//
// - Rest: nothing plays and nothing changed. The middle is empty.
// - Now playing: something plays or is paused. The middle holds the indicator.
// - Panel: the pointer brought the indicator's panel out.
// - Overlay: a system change is shown in the pill. It stays 1.5 s after the last change (2 s for
//   words), and at least 1 s at rest once out; then it goes back, into the indicator if
//   something plays then, into the bar if not.
// - In the panel: a change while the panel is out shows in the panel's lower row, in place of the
//   position, for as long as it would have stayed in the pill; or, the alternative, it waits until
//   the panel has gone back and then shows in the pill.
//
// - A change while an overlay shows: the same pill, its content changing in place (a new level
//   moves, another kind cross-fades); the time starts again. Never two pills.
// - Playback starting, stopping or changing track while an overlay shows changes nothing in the
//   middle until the overlay goes back; it then goes back into what the middle holds by then.
// - While an overlay shows, the pointer over the middle of the bar does nothing (the overlay
//   takes no pointer and no press; the panel comes out only on the pointer's next arrival).
// - The panel closing while a change shows in it ends the change with it.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { BAR_GROW, BAR_REST_MS, barStay, type BarWhilePanel, type SystemChange, type SystemReport } from "./bar-center.ts";

//
// Types.
//

/** What the middle of the bar holds. */
export type BarCenterHolds = "rest" | "nowPlaying" | "panel" | "overlay";

export interface BarCenterController {
  readonly holds: BarCenterHolds;
  /** The change the pill shows; kept while it goes back, so that its content leaves with it. */
  readonly change: SystemChange | undefined;
  readonly isOverlayShown: boolean;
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
  isPanelOpen: boolean,
  whilePanel: BarWhilePanel,
): BarCenterController {
  // A report given from the start (a picture) shows at once.
  const [change, setChange] = useState<SystemChange | undefined>(report?.change);
  const [isOverlayShown, setOverlayShown] = useState(report !== undefined);
  const [panelChange, setPanelChange] = useState<SystemChange | undefined>(undefined);
  const [heldChange, setHeldChange] = useState<SystemChange | undefined>(undefined);
  const isShownRef = useRef(isOverlayShown);
  const shownAt = useRef(Date.now());
  const seen = useRef(report?.serial);
  const hide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const panelHide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const release = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const showOverlay = (c: SystemChange) => {
    const now = Date.now();
    setChange(c);
    if (!isShownRef.current) {
      isShownRef.current = true;
      shownAt.current = now;
      setOverlayShown(true);
    }
    clearTimeout(hide.current);
    const until = Math.max(now + barStay(c), shownAt.current + BAR_GROW.duration + BAR_REST_MS);
    hide.current = setTimeout(() => {
      isShownRef.current = false;
      setOverlayShown(false);
    }, until - now);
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
      clearTimeout(hide.current);
      clearTimeout(panelHide.current);
      clearTimeout(release.current);
    },
    [],
  );

  const holds: BarCenterHolds = isOverlayShown ? "overlay" : isPanelOpen ? "panel" : hasNowPlaying ? "nowPlaying" : "rest";
  return { holds, change, isOverlayShown, panelChange, heldChange };
});
