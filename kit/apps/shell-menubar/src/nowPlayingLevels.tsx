// The level of what plays, beside it in the bar (T555): four rounded bars about their middle
// line, low frequencies to high. Silence is a row of dots. Where the numbers come from, and when,
// is its controller's (useNowPlayingLevels). Each reading is reached on a spring as long as the time
// to the next one (T313: "It doesn't have to be display rate, we can animate in between points").
// A reading renders these bars and nothing else of the bar.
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

/** A spring to the next reading: the time between two, in seconds, with no bounce. */
const TO_NEXT: [number, number] = [0.043, 0];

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
      {levels.map((level, i) => (
        <Bar key={i} role="none" spring={TO_NEXT} style={{ h: Math.round(LOW + (HIGH - LOW) * Math.min(1, Math.max(0, level))) }} />
      ))}
    </Bars>
  );
};
