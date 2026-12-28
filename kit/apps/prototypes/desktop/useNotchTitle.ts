// The stages of a new song's title under the notch (T614), as the now playing card has them
// (NowPlayingGrowth): drawn inside the notch first, where nothing of it is seen and its width is
// read; then out, coming down with the black; then back up the same way, and gone once that has
// settled. The bar's own artwork and level leave as it comes out, and show again only near the end
// of the way back (the owner, 2026-12-21, of the card: "In the same way that they're at the leading
// edge of the entrance animation, they should be on the trailing edge of the exit").
import { useEffect, useRef, useState } from "react";
import { instantly, native, type HostNode } from "@rouge-kit/react";
import type { NotchTitlePace } from "./barFillet.tsx";
import { NOTCH_TITLE_ITEM_BACK, NOTCH_TITLE_PACES } from "./notch-title-moment.ts";
import { NOW_PLAYING_START_MS } from "./nowPlayingGrowth.tsx";

//
// Hook.
//

/** `song` names what the title holds, whose width is read anew for each; a still is drawn where it
 *  is asked to be, with no stage. */
export const useNotchTitle = (isShown: boolean, isStill: boolean, song: string, pace: NotchTitlePace) => {
  const box = useRef<HostNode | null>(null);
  const [measured, setMeasured] = useState<{ readonly song: string; readonly w: number } | undefined>(undefined);
  const [isStaying, setStaying] = useState(false);
  const [isOut, setOut] = useState(false);
  const [isItemBack, setItemBack] = useState(true);
  const isDrawn = isShown || (!isStill && isStaying);
  const width = measured?.song === song ? measured.w : undefined;
  const isMeasured = width !== undefined;
  const ms = NOTCH_TITLE_PACES[pace] * 1000;

  const read = () => {
    const r = box.current ? native.rect(box.current) : undefined;
    if (r && r[2] > 0) setMeasured({ song, w: r[2] });
  };
  useEffect(() => {
    if (!isDrawn || isMeasured) return undefined;
    // At once: the start is as wide as the notch, and must not still be on its way there.
    const t = setInterval(() => instantly(read), 16);
    return () => clearInterval(t);
  }, [isDrawn, isMeasured, song]);

  useEffect(() => {
    if (isStill || (isShown && !isMeasured)) return undefined;
    if (isShown) {
      setStaying(true);
      // Drawn once at its start, at the notch's width, so that it comes from there.
      const t = setTimeout(() => setOut(true), NOW_PLAYING_START_MS);
      return () => clearTimeout(t);
    }
    // The song may have changed while it was out, and its width with it.
    read();
    setOut(false);
    // A spring settles a little after its time; it is black on the bar's black by then.
    const t = setTimeout(() => setStaying(false), ms * 2);
    return () => clearTimeout(t);
  }, [isShown, isStill, isMeasured]);

  useEffect(() => {
    if (isOut) {
      setItemBack(false);
      return undefined;
    }
    const t = setTimeout(() => setItemBack(true), ms * NOTCH_TITLE_ITEM_BACK);
    return () => clearTimeout(t);
  }, [isOut]);

  return { box, width, isDrawn, isOut: isStill ? isShown : isOut, isItemShown: isStill ? !isShown : !isOut && isItemBack };
};
