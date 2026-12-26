// The date and the time at the bar's end, as the prototype writes them: "Thu Jan 15  4:40 PM",
// in the bar's regular weight, in the session's time zone.
//
// Every word and the order of the parts is a message, as the Tasks app writes its times
// (apps/tasks/src/format.ts), so that a language can say it its own way. The names of days and
// months and the 12-hour clock are written here until formatting in the core (`fmt.dateTime`, the
// localization plan's stage 3) gives the session's own, its region's 24-hour clock included.
//
// With a press to run it is a control: its box is the prototype's menu title (24 pt high, 8 pt
// around the time), lit while it is pressed and while what it opens is open. The box reaches out
// into the bar's own spacing, so the time stands where it does as text. It is named to assistive
// technology by what it opens, with the time after. With nothing to open (a compositor that cannot
// make room for the column) it is text, not a button that does nothing.
// The Do Not Disturb glyph has its place before the time, 12 pt from it as every status icon.
import type { FC } from "react";
import { bellOff } from "@rouge-kit/icons";
import { Icon, Pressable } from "@rouge-kit/components";
import { select, t, type Msg } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useClock } from "./useClock.ts";

//
// Constants.
//

const WEEKDAYS: readonly Msg[] = [
  t({ context: "weekday" })`Sun`, t({ context: "weekday" })`Mon`, t({ context: "weekday" })`Tue`, t({ context: "weekday" })`Wed`,
  t({ context: "weekday" })`Thu`, t({ context: "weekday" })`Fri`, t({ context: "weekday" })`Sat`,
];

const MONTHS: readonly Msg[] = [
  t({ context: "month" })`Jan`, t({ context: "month" })`Feb`, t({ context: "month" })`Mar`, t({ context: "month" })`Apr`,
  t({ context: "month" })`May`, t({ context: "month" })`Jun`, t({ context: "month" })`Jul`, t({ context: "month" })`Aug`,
  t({ context: "month" })`Sep`, t({ context: "month" })`Oct`, t({ context: "month" })`Nov`, t({ context: "month" })`Dec`,
];

//
// Props.
//

interface ClockProps {
  /** Notifications are held back: its glyph stands before the time. The bar cannot know yet. */
  readonly isDoNotDisturb?: boolean;
  /** There is a notice not yet seen: said to a screen reader, nothing is drawn. */
  readonly hasNewNotices?: boolean;
  /** What it opens is open. */
  readonly isOpen?: boolean;
  /** Opens or closes it. Without it the clock is text. */
  readonly onPress?: () => void;
}

//
// Style.
//

const TimeBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  -ms-2
  -me-2
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
`;

const Time = tiwi.text`
  text-xs
  text-white/90
`;

//
// Component.
//

export const Clock: FC<ClockProps> = props => {
  const { isDoNotDisturb, hasNewNotices, isOpen, onPress } = props;
  const { now, offset } = useClock();
  // A date whose UTC fields read as the wall clock in the session's zone.
  const wall = new Date(now + offset * 60_000);
  const weekday = String(WEEKDAYS[wall.getUTCDay()]);
  const month = String(MONTHS[wall.getUTCMonth()]);
  const day = String(wall.getUTCDate());
  const hours = wall.getUTCHours();
  const hour = String(hours % 12 === 0 ? 12 : hours % 12);
  const minute = String(wall.getUTCMinutes()).padStart(2, "0");
  const half = hours < 12 ? "am" : "pm";

  const words = t`${weekday} ${month} ${day}  ${hour}:${minute} ${select(half, { am: "AM", other: "PM" })}`;

  return (
    <>
      {isDoNotDisturb ? <Icon icon={bellOff} label={t`Do Not Disturb is on`} testID="menu-bar-do-not-disturb" /> : null}
      {onPress ? (
        <TimeBox label={t`Controls and Notifications`} description={hasNewNotices ? t`${words}, new notifications` : words} isOpen={isOpen} popup="dialog" testID="menu-bar-clock" onPress={onPress}>
          <Time>{words}</Time>
        </TimeBox>
      ) : <Time testID="menu-bar-clock">{words}</Time>}
    </>
  );
};
