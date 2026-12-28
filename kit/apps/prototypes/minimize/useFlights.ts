// Which windows are on their way to the dock or back (T1941). A window is on its way from the very render
// that sends it, so that its first frame has its motion; one that is called back goes on from where it
// is, and its time starts again.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { DockWindow } from "../dock/useDockDesktop.ts";

//
// Types.
//

export interface Flight {
  readonly isAway: boolean;
  readonly isFlying: boolean;
  /** It wears the front window's look: it was in front when it left, or it comes back to the front. */
  readonly isActive: boolean;
  /** How many times it was sent, either way. */
  readonly count: number;
}

//
// Hook.
//

/** `lastsMs`: how long the way takes that a window is sent on now. */
export const useFlights = controller(function useFlights(windows: readonly DockWindow[], front: string | undefined, lastsMs: (isAway: boolean) => number): Readonly<Record<string, Flight>> {
  const [flights, setFlights] = useState<Readonly<Record<string, Flight>>>({});
  const timers = useRef(new Map<string, { count: number; timer: ReturnType<typeof setTimeout> }>());
  /** The front window before this render: a window that leaves is no longer it. */
  const frontBefore = useRef(front);

  const changed = windows.filter(w => flights[w.id]?.isAway !== w.isMinimized);
  const now = changed.length === 0 ? flights : {
    ...flights,
    ...Object.fromEntries(changed.map(w => {
      const before = flights[w.id];
      return [w.id, { isAway: w.isMinimized, isFlying: before != null, isActive: !w.isMinimized || frontBefore.current === w.id, count: (before?.count ?? 0) + 1 }];
    })),
  };
  if (now !== flights) {
    setFlights(now);
  }

  useEffect(() => { frontBefore.current = front; }, [front]);
  useEffect(() => {
    for (const [id, flight] of Object.entries(flights)) {
      const running = timers.current.get(id);
      if (!flight.isFlying || running?.count === flight.count) {
        continue;
      }
      clearTimeout(running?.timer);
      const timer = setTimeout(() => setFlights(all => ({ ...all, [id]: { ...all[id]!, isFlying: false } })), lastsMs(flight.isAway));
      timers.current.set(id, { count: flight.count, timer });
    }
  }, [flights]);
  useEffect(() => () => timers.current.forEach(({ timer }) => clearTimeout(timer)), []);

  return now;
});
