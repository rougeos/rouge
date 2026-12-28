// A moment as the locked screen writes it: on the clock and in the language of the person.
import { formatDate, formatTime, t, type Text } from "@rouge-kit/intl";

//
// Types.
//

export interface LockTime {
  /** The hour and the minute as the clock draws them, in minutes: 3:05 of the afternoon is 185 on a clock of
   *  twelve hours. */
  readonly minutes: number;
  /** With its AM or PM, for a screen reader. */
  readonly time: string;
  readonly date: Text;
}

//
// Time.
//

export function lockTimeAt(now: Date): LockTime {
  const time = formatTime(now);
  const [hour = now.getHours(), minute = now.getMinutes()] = (time.match(/\d+/g) ?? []).map(Number);
  const weekday = formatDate(now, { weekday: "long" });
  const day = formatDate(now, { month: "long", day: "numeric" });

  return { minutes: hour * 60 + minute, time, date: t`${weekday}, ${day}` };
}
