// The level of what plays, beside it in the bar (T555): four rounded bars about their middle
// line, low frequencies to high. Silence is a row of dots. Where the numbers come from, and when,
// is its controller's (useNowPlayingLevels). A bar glides from one reading to the next without
// passing it, quicker up than down (T2911). Music plays for hours, so it is drawn no more than 30
// times a second, only when a bar's height changes by a point, and not at all at rest or
// unseen (T1614). With Reduce Motion nothing glides. This renders these bars and nothing else of
// the bar.
import { useEffect, useRef, useState, type FC } from "react";
import { Row } from "@rouge-kit/components";
import { useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useLevelsGlide, useNowPlayingLevels, type LevelsGlide } from "./useNowPlayingLevels.ts";

//
// Constants.
//

/** A bar's height at 0, its width, and at 1. */
const LOW = 3;
const HIGH = 14;
/** Between two drawings of a glide, in milliseconds: 30 a second. */
const STEP = 1000 / 30;

//
// Props.
//

interface NowPlayingLevelsProps {
  readonly isPlaying: boolean;
  /** The bars are on the screen: the item in the bar, not faded out. */
  readonly isSeen: boolean;
}

//
// Style.
//

const Bars = tiwi(Row)`
  items-center
  gap-0.5
  shrink-0
`;

const Bar = tiwi.view`
  w-[3px]
  rounded-full
  bg-white/90
`;

//
// Component.
//

export const NowPlayingLevels: FC<NowPlayingLevelsProps> = props => {
  const { isPlaying, isSeen } = props;
  const levels = useNowPlayingLevels(isPlaying, isSeen);
  const glide = useLevelsGlide();
  const isMotionReduced = useIsMotionReduced();
  const heights = useGlidedHeights(
    levels.map(level => LOW + (HIGH - LOW) * Math.min(1, Math.max(0, level))),
    isSeen && !isMotionReduced ? glide : undefined,
  );

  return (
    <Bars role="none" style={{ h: HIGH }}>
      {heights.map((h, i) => (
        // Another height is another element, so it lands at once: kept, it would move on the item's
        // spring (core/src/motion.rs `flow`: a child without a curve follows its parent's).
        <Bar key={`${i}-${h}`} role="none" style={{ h }} />
      ))}
    </Bars>
  );
};

/** The heights to draw now: on the way to `targets`, or, with no glide, `targets`; whole points both ways, so that a glide draws only what can be seen to move. */
function useGlidedHeights(targets: readonly number[], glide: LevelsGlide | undefined): readonly number[] {
  const latest = useRef(targets);
  latest.current = targets;
  const exact = useRef(targets);
  const timer = useRef<ReturnType<typeof setInterval>>(undefined);
  const [drawn, setDrawn] = useState(() => targets.map(Math.round));
  const stop = () => {
    clearInterval(timer.current);
    timer.current = undefined;
  };
  useEffect(() => stop, []);
  // One timer for as long as some bar is on its way: a new reading only moves where it goes.
  useEffect(() => {
    if (!glide) {
      stop();
      exact.current = latest.current;
      setDrawn(latest.current.map(Math.round));
      return;
    }
    if (timer.current !== undefined || latest.current.every((h, i) => h === exact.current[i])) {
      return;
    }
    let then = performance.now();
    timer.current = setInterval(() => {
      const now = performance.now();
      const passed = now - then;
      then = now;
      exact.current = exact.current.map((from, i) => {
        const to = latest.current[i] ?? from;
        const next = from + (to - from) * (1 - Math.exp(-passed / (to > from ? glide.rise : glide.fall)));
        return Math.abs(to - next) < 0.25 ? to : next;
      });
      setDrawn(before => {
        const after = exact.current.map(Math.round);
        return after.every((h, i) => h === before[i]) ? before : after;
      });
      if (latest.current.every((h, i) => h === exact.current[i])) {
        stop();
      }
    }, STEP);
  }, [targets.join(), glide]);

  return glide ? drawn : targets.map(Math.round);
}
