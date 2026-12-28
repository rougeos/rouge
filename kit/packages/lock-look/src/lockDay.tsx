// The date under the lock screen's time (T205): 20 pt under the clock of 96 pt, 24 pt under the one
// of 128 pt. Apart from the clock (lockClock.tsx) because it leaves and comes with the interface,
// while the time is drawn by the scene (T310). The clock's group reads it out with the time.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

/** Where the date's top is, from the clock's: the time's line (lockClock.tsx) and a gap of 4. */
export const dayTop = (isLarge: boolean): number => (isLarge ? 155 : 116) + 4;

//
// Props.
//

interface LockDayProps {
  readonly date: Text;
  readonly isLarge: boolean;
}

//
// Style.
//

const Day = tiwi.text`
  text-white/90
  font-medium

  ${{
    size: {
      large: `
        text-[24px]
        leading-[29px]
      `,
      medium: `
        text-[20px]
        leading-[24px]
      `,
    },
  }}
`;

//
// Component.
//

export const LockDay: FC<LockDayProps> = props => {
  const { date, isLarge } = props;

  return <Day role="none" $size={isLarge ? "large" : "medium"}>{date}</Day>;
};
