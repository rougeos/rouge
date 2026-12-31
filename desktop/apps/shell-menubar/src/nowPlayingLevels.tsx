// The level of what plays, beside it in the bar (T555): four rounded bars about their middle
// line, low frequencies to high. Silence is a row of dots. Where the numbers come from, and when,
// is its controller's (useNowPlayingLevels). A bar steps to each reading and nothing is drawn in
// between, so that the bar draws no more often than it is told of a sound (T1614: music plays for
// hours). A reading renders these bars and nothing else of the bar.
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useNowPlayingLevels } from "./useNowPlayingLevels.ts";

//
// Constants.
//

/** A bar's height at 0, its width, and at 1. */
const LOW = 3;
const HIGH = 14;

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

  return (
    <Bars role="none" style={{ h: HIGH }}>
      {levels.map((level, i) => {
        const h = Math.round(LOW + (HIGH - LOW) * Math.min(1, Math.max(0, level)));
        // Another height is another element, so it lands at once: kept, it would move on the item's
        // spring (core/src/motion.rs `flow`: a child without a curve follows its parent's).
        return <Bar key={`${i}-${h}`} role="none" style={{ h }} />;
      })}
    </Bars>
  );
};
