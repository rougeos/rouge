// The lock screen's clock (T205): the time in large white figures of equal width, over the date
// (lockDay.tsx). Two sizes: 96 pt (with the users on the same screen) and 128 pt (the clock alone,
// before a key). Semibold: at these sizes a lighter weight thins out over a busy background.
// Read as one text, with the date. The time is an animated number (T310): when the
// minute changes, the digits that change roll up with a blur fade. When what draws it changes (the
// gold's light, or the interface over a wallpaper), it crosses with a blur fade, the date staying.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Column, CrossFade, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { useInk } from "./lockInk.ts";
import { LockShade } from "./lockShade.tsx";

//
// Constants.
//

/** Hours and minutes written as the animated number's m:ss of a count of minutes. */
const HOURS_MINUTES = { kind: "clock", pattern: "m:ss" } as const;

//
// Props.
//

interface LockClockProps {
  /** The time and the date, as a screen reader says them: "10:24, Tuesday, March 3". */
  readonly label: Text;
  /** The time's id: a scene drawn around the clock names it (`shapeOf`). A new id crosses from
   *  the old time to the new one. */
  readonly timeID: string;
  /** How long that crossing takes, in milliseconds: the background's own. */
  readonly fadeLength?: 300 | 600;
  /** The time, in minutes since midnight. */
  readonly minutes: number;
  /** A digit that changes rolls; else the figures change at once. No where no graphics card draws:
   *  the roll there costs the processor seconds at each minute (T2484). */
  readonly hasMoves: boolean;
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
    ink: {
      dark: "text-[#1c1c1e]",
      black: "text-black",
      white: "text-white",
    },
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

//
// Component.
//

export const LockClock: FC<LockClockProps> = props => {
  const { label, timeID, fadeLength = 600, minutes, hasMoves, isLarge } = props;
  const size = isLarge ? "large" : "medium";
  const isDark = useInk("clock")?.isDark;

  return (
    <Layout role="group" aria-label={label} testID="lock-clock">
      <CrossFade contentKey={timeID} duration={fadeLength} blurFade={12} resize="instant">
        <LockShade
          text="clock"
          copy={(
            <Time role="none" $size={size} $ink={isDark ? "white" : "black"}>
              <AnimatedNumber value={minutes % (24 * 60)} format={HOURS_MINUTES} direction="up" hasSteadyWidth isStill={!hasMoves} testID={`${timeID}-shade`} />
            </Time>
          )}
        >
          <Time role="none" testID={timeID} $size={size} $ink={isDark ? "dark" : undefined}>
            <AnimatedNumber value={minutes % (24 * 60)} format={HOURS_MINUTES} direction="up" hasSteadyWidth isStill={!hasMoves} testID={`${timeID}-number`} />
          </Time>
        </LockShade>
      </CrossFade>
    </Layout>
  );
};
