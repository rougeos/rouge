// The date and the time at the bar's end, as the prototype writes them: "Thu Jan 15  4:40 PM",
// in the bar's regular weight, in the session's time zone.
//
// Every word and the order of the parts is a message, as the Tasks app writes its times
// (apps/tasks/src/format.ts), so that a language can say it its own way. The names of days and
// months and the 12-hour clock are written here until formatting in the core (`fmt.dateTime`, the
// localization plan's stage 3) gives the session's own, its region's 24-hour clock included.
import type { FC } from "react";
import { Select, t, Tr, type Msg } from "@rouge-kit/intl";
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
// Style.
//

const Time = tiwi.text`
  text-xs
  text-white/90
`;

//
// Component.
//

export const Clock: FC = () => {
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

  return (
    <Time testID="menu-bar-clock">
      <Tr>{weekday} {month} {day}  {hour}:{minute} <Select value={half} am="AM" other="PM" /></Tr>
    </Time>
  );
};
