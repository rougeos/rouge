// The row of desktops under two fingers (desktop/compositor/docs/proposals/several-desktops.md,
// "How it moves"): it follows them, resists past its ends, and at the lift goes to the desktop it
// would reach, from the speed it has. The arrow keys and the dots go there as well.
import { useEffect, useRef, useState } from "react";
import { addKeyListener, instantly, notifyOnNextCommit, type SwipeEvent } from "@rouge-kit/react";

//
// Types.
//

export interface DesktopRow {
  /** Where the row is drawn, in desktops from the first. */
  readonly position: number;
  /** The desktop chosen: from the lift or the key on, while the row still goes there. */
  readonly chosen: number;
  /** What the last stroke was, for the entry to say. */
  readonly last: LastStroke | undefined;
  readonly onSwipe: (e: SwipeEvent) => void;
  readonly onGo: (desktop: number) => void;
}

export interface LastStroke {
  /** How far the fingers went and how fast they were at the lift, in points of scrolling. */
  readonly travel: number;
  readonly speed: number;
}

/** A spring with no bounce, from where the row was and the speed it had (desktops a second). */
interface Motion {
  readonly from: number;
  readonly speed: number;
  readonly to: number;
  readonly seconds: number;
  readonly startedAt: number;
}

//
// Constants.
//

/** The standard motions (kit/docs/motion.md): Follow after the fingers, Move for a key. */
const FOLLOW = 0.3;
const MOVE = 0.4;

/** The lift counts where the row would be this much later, in seconds. */
const AHEAD = 0.15;

/** How far the row gives past an end: never this much, in desktops, and half of it once the fingers
 *  have gone `GIVES_HALF` past. So it is stiff from the first point, five times what it is between. */
const GIVES = 0.1;
const GIVES_HALF = 0.5;

/** Closer than this, in desktops, and slower than this a second, the row is there. */
const THERE = 0.0004;

//
// Helpers.
//

const clamp = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

/** Where the row is drawn when the fingers have it at `raw`. */
function resisted(raw: number, end: number): number {
  const over = raw < 0 ? -raw : Math.max(0, raw - end);
  const gives = (GIVES * over) / (over + GIVES_HALF);
  return raw < 0 ? -gives : Math.min(raw, end) + gives;
}

/** The row's place and speed at `now` (ms). */
function during(m: Motion, now: number): [number, number] {
  const time = Math.max(0, now - m.startedAt) / 1000;
  const w = (2 * Math.PI) / m.seconds;
  const off = m.from - m.to;
  const b = m.speed + w * off;
  const left = Math.exp(-w * time);
  return [m.to + (off + b * time) * left, (m.speed - w * b * time) * left];
}

//
// Hook.
//

/** `count` desktops; `distance`: the points of scrolling that take the row one along. */
export function useDesktopRow(count: number, distance: number): DesktopRow {
  const end = count - 1;
  const [position, setPosition] = useState(0);
  const [chosen, setChosen] = useState(0);
  const [last, setLast] = useState<LastStroke>();
  const drawn = useRef(0);
  const goal = useRef(0);
  const motion = useRef<Motion | undefined>(undefined);
  // The stroke under way: where the row was as it began.
  const stroke = useRef<number | undefined>(undefined);

  const draw = (p: number) => {
    drawn.current = p;
    instantly(() => setPosition(p));
  };

  const go = async (to: number, seconds: number, speed: number) => {
    const m: Motion = { from: drawn.current, speed, to, seconds, startedAt: performance.now() };
    motion.current = m;
    goal.current = to;
    setChosen(to);
    // A step for each frame that is shown, at the place of its own time: as even at 60 as at 120 Hz.
    const frames: number[] = [];
    while (motion.current === m) {
      const [p, v] = during(m, performance.now());
      const isThere = Math.abs(p - to) < THERE && Math.abs(v) < THERE * 100;
      const shown = notifyOnNextCommit();
      draw(isThere ? to : p);
      frames.push(Math.round(performance.now() - m.startedAt));
      if (isThere) {
        motion.current = undefined;
        console.error(JSON.stringify({ event: "settled", to, frames }));
        return;
      }
      await Promise.race([shown, new Promise(r => setTimeout(r, 50))]);
    }
  };

  const onGo = (to: number) => {
    if (stroke.current !== undefined) {
      return;
    }
    const speed = motion.current ? during(motion.current, performance.now())[1] : 0;
    void go(clamp(to, 0, end), MOVE, speed);
  };
  const latest = useRef(onGo);
  latest.current = onGo;

  useEffect(() => addKeyListener(k => {
    if (k.key === "ArrowLeft" || k.key === "ArrowRight") {
      latest.current(goal.current + (k.key === "ArrowLeft" ? -1 : 1));
    }
  }), []);
  useEffect(() => () => { motion.current = undefined; }, []);

  const onSwipe = (e: SwipeEvent) => {
    if (e.phase === "begin") {
      // Fingers that come down while it settles catch it where it is.
      motion.current = undefined;
      stroke.current = drawn.current;
      return;
    }
    if (stroke.current === undefined) {
      return;
    }
    const raw = stroke.current - e.x / distance;
    const at = resisted(raw, end);
    if (e.phase === "move") {
      draw(at);
      return;
    }
    stroke.current = undefined;
    drawn.current = at;
    if (e.phase === "cancel") {
      void go(goal.current, FOLLOW, 0);
      return;
    }
    setLast({ travel: -e.x, speed: -e.speed });
    const speed = raw < 0 || raw > end ? 0 : -e.speed / distance;
    const nearest = Math.round(at);
    void go(clamp(clamp(Math.round(at + speed * AHEAD), nearest - 1, nearest + 1), 0, end), FOLLOW, speed);
  };

  return { position, chosen, last, onSwipe, onGo };
}
