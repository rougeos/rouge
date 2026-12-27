// The level of what plays, beside it in the bar (T555): a few rounded bars about their middle
// line, one for each number from 0 to 1. Silence is a row of dots. It knows nothing of where the
// numbers come from: a still set for now (the canvas), the live spectrum later (T1614).
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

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
  readonly levels: readonly number[];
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
  const { levels } = props;

  return (
    <Bars role="none" style={{ h: HIGH }}>
      {levels.map((level, i) => (
        <Bar key={i} role="none" style={{ h: Math.round(LOW + (HIGH - LOW) * Math.min(1, Math.max(0, level))) }} />
      ))}
    </Bars>
  );
};
