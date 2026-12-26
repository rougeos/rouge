// The row of desktops under two fingers (desktop/compositor/docs/proposals/several-desktops.md,
// "How it moves"): it follows them, and at the lift goes to the desktop it would reach, from the
// speed it has. One stroke takes it one desktop along at most: past that it resists, as past its
// ends. The arrow keys and the dots go there as well.
import { useEffect, useRef, useState } from "react";
import { addKeyListener, instantly, type SwipeEvent } from "@rouge-kit/react";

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

/** How far the row gives past an end, or past the desktop next to the one a stroke began at: never this much, in desktops, and half of it once the fingers
 *  have gone `GIVES_HALF` past. So it is stiff from the first point, five times what it is between. */
const GIVES = 0.1;
const GIVES_HALF = 0.5;

/** How often a motion gives the row its place, in ms: twice for each frame at 120 Hz. It does not
 *  wait to hear that a frame was shown: some displays never say, and the motion then stutters. */
const STEP = 4;

/** Closer than this, in desktops, and slower than this a second, the row is there. */
const THERE = 0.0004;

//
// Helpers.
//

const clamp = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

/** Where the row is drawn when the fingers have it at `raw`: free between `low` and `high`. */
function resisted(raw: number, low: number, high: number): number {
  const free = clamp(raw, low, high);
  const over = Math.abs(raw - free);
  return free + Math.sign(raw - free) * (GIVES * over) / (over + GIVES_HALF);
}

/** The other way: where the fingers have a row that is drawn at `at`. */
function pulled(at: number, low: number, high: number): number {
  const free = clamp(at, low, high);
  const gives = Math.min(Math.abs(at - free), GIVES * 0.9);
  return free + Math.sign(at - free) * (GIVES_HALF * gives) / (GIVES - gives);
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

/** `count` desktops; `distance`: the points of scrolling that take the row one along; `ahead`: the
 *  lift counts where the row would be this much later at its speed, in seconds. */
export function useDesktopRow(count: number, distance: number, ahead: number): DesktopRow {
  const end = count - 1;
  const [position, setPosition] = useState(0);
  const [chosen, setChosen] = useState(0);
  const [last, setLast] = useState<LastStroke>();
  const drawn = useRef(0);
  const goal = useRef(0);
  const motion = useRef<Motion | undefined>(undefined);
  // The stroke under way: where the fingers had the row as it began, and the desktops it may reach.
  const stroke = useRef<{ readonly from: number; readonly low: number; readonly high: number } | undefined>(undefined);

  const draw = (p: number) => {
    drawn.current = p;
    instantly(() => setPosition(p));
  };

  const go = async (to: number, seconds: number, speed: number) => {
    const m: Motion = { from: drawn.current, speed, to, seconds, startedAt: performance.now() };
    motion.current = m;
    goal.current = to;
    setChosen(to);
    // Each step is at the place of its own time, so a late one does not slow the motion.
    while (motion.current === m) {
      const [p, v] = during(m, performance.now());
      const isThere = Math.abs(p - to) < THERE && Math.abs(v) < THERE * 100;
      draw(isThere ? to : p);
      if (isThere) {
        motion.current = undefined;
        return;
      }
      await new Promise(r => setTimeout(r, STEP));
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
      // Fingers that come down while it settles catch it where it is, and count from where it went:
      // two quick strokes go two desktops along.
      motion.current = undefined;
      const low = Math.max(0, goal.current - 1);
      const high = Math.min(end, goal.current + 1);
      stroke.current = { from: pulled(drawn.current, low, high), low, high };
      return;
    }
    const s = stroke.current;
    if (s === undefined) {
      return;
    }
    const moved = -e.x / distance;
    const raw = s.from + moved;
    const at = resisted(raw, s.low, s.high);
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
    const speed = raw < s.low || raw > s.high ? 0 : -e.speed / distance;
    // A stroke that is enough by itself goes one along, wherever it caught the row.
    const reach = moved + speed * ahead;
    const to = Math.abs(reach) > 0.5 ? goal.current + Math.sign(reach) : Math.round(at + speed * ahead);
    void go(clamp(to, s.low, s.high), FOLLOW, speed);
  };

  return { position, chosen, last, onSwipe, onGo };
}
