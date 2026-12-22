// The lock screen's clock (T205): the time in large white figures of equal width over the date. Two
// sizes: 96 pt over 20 pt (with the users on the same screen) and 128 pt over 24 pt (the clock
// alone, before a key). Semibold: at these sizes a lighter weight thins out over a busy background.
// Read as one text, "10:24, Tuesday, March 3".
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface LockClockProps {
  /** The time's id: a scene drawn around the clock names it (lockScreen.tsx). */
  readonly timeID: string;
  readonly isLarge?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-1
`;

const Time = tiwi.text`
  text-white
  font-semibold
  tabular-nums

  ${{
    size: {
      large: `
        text-[128px]
        leading-[155px]
        tracking-[-0.02em]
      `,
      medium: `
        text-[96px]
        leading-[116px]
        tracking-[-0.02em]
      `,
    },
  }}
`;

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

export const LockClock: FC<LockClockProps> = props => {
  const { timeID, isLarge } = props;
  const size = isLarge ? "large" : "medium";

  return (
    <Layout role="group" aria-label={`${strings.time}, ${strings.date}`} testID="lock-clock">
      <Time role="none" testID={timeID} $size={size}>{strings.time}</Time>
      <Day role="none" $size={size}>{strings.date}</Day>
    </Layout>
  );
};
