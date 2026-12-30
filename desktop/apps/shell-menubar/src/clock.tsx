// The date and the time at the bar's end, as the prototype writes them: "Thu Jan 15  4:40 PM",
// in the bar's regular weight, in the session's time zone.
//
// The date and the time are written by `formatDate` and `formatTime`: in the app's language, in the
// region of the person's formats and on their 12- or 24-hour clock.
//
// With a press to run it is a control: its box is the prototype's menu title (24 pt high, 8 pt
// around the time), lit while it is pressed and while what it opens is open. The box reaches out
// into the bar's own spacing, so the time stands where it does as text. It is named to assistive
// technology by what it opens, with the time after. With nothing to open (a compositor that cannot
// make room for the column) it is text, not a button that does nothing.
// It keeps the room of the widest time with as many figures, its words at the start of that room: the
// items before it, the date and the hour stand still as the minute turns (T2505). The room is the
// width of such times, laid out with no height under the words, so it goes with the font, the size
// of the text and the language. It changes when the hour gains or loses a figure, and with the date.
// The Do Not Disturb glyph has its place before the time, 12 pt from it as every status icon.
//
// In the bar's row of menus it is a stop of its own (T1790): the arrows bring what it opens, and go on.
import { useMemo, useRef, type FC } from "react";
import { bellOff } from "@rouge-kit/icons";
import { Column, Icon, Pressable, Row, useMenuRowStop } from "@rouge-kit/components";
import { formatDate, formatTime, t } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import type { BarRow } from "@rouge-kit/shell-controls/edge";
import { tiwi } from "@rouge-kit/style";
import { useClock } from "./useClock.ts";
import { widestTimes } from "./widestTimes.ts";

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
  /** The arrows along the bar came to it: opens it. */
  readonly onArrive?: (row: BarRow) => void;
  /** They went on from it. */
  readonly onLeave?: () => void;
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
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
`;

// The clock's place in the row, without the room its press takes beside the words.
const Stop = tiwi(Row)`
  -ms-2
  -me-2
`;

const Words = tiwi(Column)`
  items-start
`;

const Time = tiwi.text`
  text-xs
  text-white/90
`;

// Not drawn and not said: only as wide as the widest of its times.
const Room = tiwi(Column)`
  h-0
  overflow-hidden
`;

//
// Component.
//

export const Clock: FC<ClockProps> = props => {
  const { isDoNotDisturb, hasNewNotices, isOpen, onPress, onArrive, onLeave } = props;
  const { now, offset } = useClock();
  // A date whose UTC fields read as the wall clock in the session's zone.
  const wall = new Date(now + offset * 60_000);
  const date = formatDate(wall, { weekday: "short", month: "short", day: "numeric" }, "UTC");
  const time = formatTime(wall, "UTC");

  const words = t`${date}  ${time}`;
  const widest = useMemo(() => widestTimes(time), [time]);
  const room = <Room aria-hidden>{widest.map((time) => <Time key={time}>{t`${date}  ${time}`}</Time>)}</Room>;

  const box = useRef<HostNode>(null);
  const row = useMenuRowStop(box, {
    open: () => { if (row) onArrive?.({ step: row.step, place: row.place() }); },
    close: () => onLeave?.(),
  });

  return (
    <>
      {isDoNotDisturb ? <Icon icon={bellOff} label={t`Do Not Disturb is on`} testID="menu-bar-do-not-disturb" /> : null}
      {onPress ? (
        <Stop ref={box} measure role="none">
          <TimeBox label={t`Controls and Notifications`} description={hasNewNotices ? t`${words}, new notifications` : words} isOpen={isOpen} popup="dialog" testID="menu-bar-clock" onPress={onPress}>
            <Words role="none">
              <Time>{words}</Time>
              {room}
            </Words>
          </TimeBox>
        </Stop>
      ) : (
        <Words role="none">
          <Time testID="menu-bar-clock">{words}</Time>
          {room}
        </Words>
      )}
    </>
  );
};
