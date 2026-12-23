// The lock screen's clock (T205): the time in large white figures of equal width over the date. Two
// sizes: 96 pt over 20 pt (with the users on the same screen) and 128 pt over 24 pt (the clock
// alone, before a key). Semibold: at these sizes a lighter weight thins out over a busy background.
// Read as one text, "10:24, Tuesday, March 3". The time is an animated number (T310): when the
// minute changes, the digits that change roll up with a blur fade. When what draws it changes (the
// gold's light, or the interface over a wallpaper), it crosses with a blur fade, the date staying.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Column, CrossFade, Row } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Constants.
//

/** The prototype's time, in minutes since midnight: 10:24. */
export const LOCK_MINUTES = 10 * 60 + 24;

/** Hours and minutes written as the animated number's m:ss of a count of minutes. */
const HOURS_MINUTES = { kind: "clock", pattern: "m:ss" } as const;

//
// Props.
//

interface LockClockProps {
  /** The time's id: a scene drawn around the clock names it (lockScreen.tsx). A new id crosses from
   *  the old time to the new one. */
  readonly timeID: string;
  /** How long that crossing takes, in milliseconds: the background's own. */
  readonly fadeLength?: 300 | 600;
  /** The time, in minutes since midnight. */
  readonly minutes: number;
  readonly isLarge?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-1
`;

// The time's box reaches a line above and below its text, taking no room for it: over the gold,
// the scene draws the time from a picture of this box, and a digit rolling beyond the line must be
// in it (T310, the owner, 2026-12-22: "The animated numbers still crop").
const Time = tiwi(Row)`
  text-white
  font-semibold
  tabular-nums

  ${{
    size: {
      large: `
        text-[128px]
        leading-[155px]
        tracking-[-0.02em]
        py-[155px]
        -my-[155px]
      `,
      medium: `
        text-[96px]
        leading-[116px]
        tracking-[-0.02em]
        py-[116px]
        -my-[116px]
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
  const { timeID, fadeLength = 600, minutes, isLarge } = props;
  const time = strings.time(minutes);
  const size = isLarge ? "large" : "medium";

  return (
    <Layout role="group" aria-label={`${time}, ${strings.date}`} testID="lock-clock">
      <CrossFade contentKey={timeID} duration={fadeLength} blurFade={12} resize="instant">
        <Time role="none" testID={timeID} $size={size}>
          <AnimatedNumber value={minutes % (24 * 60)} format={HOURS_MINUTES} direction="up" hasSteadyWidth testID={`${timeID}-number`} />
        </Time>
      </CrossFade>
      <Day role="none" $size={size}>{strings.date}</Day>
    </Layout>
  );
};
