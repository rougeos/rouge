// The time, to the minute, and the session's time zone: the clock's controller
// (kit/docs/app-structure.md). It changes at each minute's start (`onMinute`), and at once when the
// computer wakes in another minute than it showed.
//
// The zone is the session's as the platform reads it (TZ, else /etc/localtime), given as minutes
// east of UTC at that time, as the Tasks app gives it (tools/tasks/src/format.ts), so that a canvas
// entry shows a fixed time in a fixed zone. A change of the machine's zone while the bar runs is
// seen when it starts again: the platform reads the zone once.
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { watchWakes } from "@rouge-kit/shell-feed";
import { lookAtClock, onMinute } from "@rouge-kit/system";

//
// Types.
//

export interface ClockController {
  /** Now, in milliseconds since the epoch, at the start of its minute. */
  readonly now: number;
  /** The session's time zone at `now`, in minutes east of UTC. */
  readonly offset: number;
}

//
// Constants.
//

const MINUTE_MS = 60_000;

//
// Controller.
//

function read(): ClockController {
  const now = Math.floor(Date.now() / MINUTE_MS) * MINUTE_MS;
  return { now, offset: -new Date(now).getTimezoneOffset() };
}

export const useClock = controller(function useClock(): ClockController {
  const [clock, setClock] = useState(read);

  useEffect(() => {
    const look = () => setClock((was) => {
      const is = read();
      return is.now === was.now ? was : is;
    });
    // The minute may have turned since the first drawing read it.
    look();
    const stops = [onMinute(look), watchWakes(lookAtClock)];
    return () => stops.forEach((stop) => stop());
  }, []);

  return clock;
});
