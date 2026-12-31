// The heights of the bars beside what plays (T1614): the controller of NowPlayingLevels. What the
// computer plays is asked for only while it can be seen to move: the song playing and its item in
// the bar, the screen not locked (the screen going to sleep or to another console locks it too),
// motion not reduced and the output not muted. Else the helper is let go of, and records nothing.
//
// - Paused or muted: dots.
// - Playing, with numbers: the numbers (silence is dots).
// - Playing with none (not asked for, not there yet, no helper): the still bars of the design.
//
// No word on the feed says that a full-screen window covers the bar: there it goes on asking.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { useSoundOutput } from "@rouge-kit/shell-db/soundOutput";
import { watchLocked } from "@rouge-kit/shell-feed";
import { appearance, sound, useSystemValue } from "@rouge-kit/system";

//
// Constants.
//

/** How a bar goes to a new reading: the time, in milliseconds, in which it covers 63% of the way,
 *  up and down. */
export interface LevelsGlide {
  readonly rise: number;
  readonly fall: number;
}

export const GLIDE: LevelsGlide = { rise: 40, fall: 120 };

/** The design's still bars, and silence. */
const STILL: readonly number[] = [0.35, 0.8, 0.55, 0.25];
const SILENT: readonly number[] = [0, 0, 0, 0];

//
// Controller.
//

export const useNowPlayingLevels = controller(function useNowPlayingLevels(isPlaying: boolean, isSeen: boolean): readonly number[] {
  // Not said yet: taken as locked.
  const [isLocked, setLocked] = useState(true);
  useEffect(() => {
    const { now, stop } = watchLocked(setLocked);
    setLocked(now ?? true);
    return stop;
  }, []);
  const settings = useSystemValue(appearance.settings);
  const output = useSoundOutput();
  const isMotionReduced = settings.kind === "value" && settings.value.isMotionReduced === true;
  const isMuted = output.kind === "value" && output.value.isMuted === true;
  const isAsked = isPlaying && isSeen && !isLocked && !isMotionReduced && !isMuted;
  const heard = useSystemValue(isAsked ? sound.levels : undefined);

  if (!isPlaying || isMuted) {
    return SILENT;
  }
  return heard.kind === "value" && heard.value.length === STILL.length ? heard.value : STILL;
});

/** The glide of the bars; none, and they step. (A controller so that the canvas can compare.) */
export const useLevelsGlide = controller(function useLevelsGlide(): LevelsGlide | undefined {
  return GLIDE;
});
