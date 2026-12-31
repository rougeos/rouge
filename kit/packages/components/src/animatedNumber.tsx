// AnimatedNumber: a number whose changed digits roll when its value changes, the rest staying
// still, as SwiftUI's numeric text transition does (kit/docs/proposals/controls-inventory.md, "The
// animated number, in full"; D201: the one lively piece agreed, an exception to the rule of no
// motion for its changes only).
//
// How it is built. The formatted text is split into cells (number-cells.ts): the text before the
// first digit and after the last stay whole, and each character between is a text element of its
// own, keyed by its place counted from the end and, for a digit, by the digit. A digit that
// changes is a new element: the old one is removed and leaves on a roll (`exit-children-roll-*`
// on the row, which says how the children a change removes leave, since only that change knows
// its direction), the new one enters on the roll of the same direction (`enter-roll-*`), and a
// digit that did not change keeps its element and does not move. The roll goes beyond the
// line, over what is around it (which does not move), unless `isClipped` clips it to the line.
// Places move on a spring: when a digit's width changes (proportional figures) or the count of
// digits does, the digits slide to their new places and the row's width follows on the same
// spring, and so does whatever sits beside it in the same row (the core's layout flow). The first
// render, and a hot reload, draw the value at rest: a digit enters on a roll only when a change
// made it. As a digit rolls it fades with a blur (`blur-fade-text`, by the text's size unless
// `blurFade` says otherwise): the leaving one blurs as it fades out, the entering one sharpens as
// it comes in (the owner, 2026-12-21: "It should blur fade and not just fade"), the blur trailing
// the fade (`blur-trail-3`; "We need it to fade out before the blur is too wide."). Under reduced
// motion the roll drops its travel and its blur and keeps a short fade (kit/docs/backend.md).
// Each place rolls on its own: changes to different digits run together, and a place that
// changes again while it rolls queues the latest digit (the default) or retargets its roll
// (`whileRolling`). A roll's time is counted from when it is first on screen, not from when the
// app made it: on a busy machine a commit reaches the screen tens of milliseconds late, and a
// place's next roll counted in the app's time replaced a digit that had hardly been drawn, the
// place reading nearly empty for a few frames (T349).
//
// The spring is the number's own, `spring-settle` (0.35 s, overshoot under 1%), not one of the
// standard set (kit/docs/motion.md): the roll was settled on it with the owner (T283). On the set's
// Resize, which has no bounce and so a longer tail, the roll takes 0.28 s to come to rest, not 0.24,
// and the leaving digit, gone at 0.1 s on both, is seen for less than the 40% of the roll that the
// check asks (test/animated_number.py, `exit-visible`; T291). The row's width is on
// it too: the leaving digits play the row's spring, and an element has one.
import { useEffect, useLayoutEffect, useReducer, useRef, type FC } from "react";
import { notifyOnNextCommit } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import { formatNumber, numberCells, rollOf, type AnimatedNumberFormat, type RollDirection } from "./number-cells.ts";

//
// Types.
//

// One place of the number as last drawn: its digit, the id of its element (a new one for each
// roll), how that element came in, when it was committed, and when it was first on screen
// (Infinity until the frame that shows it is presented; -Infinity for a digit drawn at rest).
interface Place {
  readonly digit: string;
  readonly id: number;
  readonly enter: "up" | "down" | undefined;
  readonly committedAt: number;
  readonly startedAt: number;
}

interface Drawn {
  readonly value: number;
  readonly roll: "up" | "down";
  readonly seq: number;
  readonly places: ReadonlyMap<string, Place>;
  // Whether a place holds a digit back until the roll before it has been seen (queue).
  readonly isHolding: boolean;
}

//
// Constants.
//

// How long a place's roll lasts, for what comes while it rolls: the spring's response.
const ROLL_MS = 350;

// How long a queued digit waits for the roll before it (queue): long enough for that roll's digit
// to be seen, which then leaves from where it is (a proposal, T283).
const QUEUE_MS = 120;

// How long a roll counts from its commit when no frame says it is on screen (a window that does
// not draw): by then it would have ended.
const UNSEEN_MS = ROLL_MS;

//
// Props.
//

export interface AnimatedNumberProps {
  /** The number shown. */
  readonly value: number;
  /** How it is written (number-cells.ts); a plain grouped integer when absent. */
  readonly format?: AnimatedNumberFormat;
  /** The locale its digits and separators follow; the system's when absent. */
  readonly locale?: string;
  /** Which way changed digits roll; by the value when absent (up as it grows). */
  readonly direction?: RollDirection;
  /** What a place does when its digit changes again while it is still rolling: roll on to the
   *  latest digit once the digit rolling in has been seen, 120 ms into its roll (`queue`, the
   *  default: every change shown rolls), or show the new digit on the digit rolling in
   *  (`retarget`). Other places roll on their own either way. */
  readonly whileRolling?: "retarget" | "queue";
  /** Every digit as wide as the others (tabular figures), so that the text does not shift as
   *  digits change: for a clock or a countdown. Off, a change of width slides its neighbors. */
  readonly hasSteadyWidth?: boolean;
  /** Announce each change to assistive technology, as a status. Off by default: a countdown
   *  would speak every second. Either way it is read as one value, never digit by digit. */
  readonly isLive?: boolean;
  /** The text's size, ink and weight, as Text's; inherited from the text around it when absent. */
  readonly size?: "xs" | "sm" | "base" | "lg" | "xl";
  readonly tone?: "primary" | "secondary" | "danger";
  readonly weight?: "normal" | "medium" | "semibold";
  /** How much a digit blurs as it fades in or out of its roll: by the text's size (the
   *  default: two thirds of its font size, 2 to 12 points), by the digit's box (an eighth of its
   *  smaller side, at least 2 points), a radius in points, or `none` for a plain fade. */
  readonly blurFade?: "byText" | "bySize" | "none" | 1 | 2 | 3 | 4 | 6 | 8 | 12;
  /** Clip the roll to the line: a digit is seen only inside the text's bounds. Off, the digits
   *  roll and blur beyond the line, over what is around it, which does not move. */
  readonly isClipped?: boolean;
  /** Changed digits change at once, with no roll and no slide: where the motion would cost more than
   *  it is worth. At rest the number is drawn just as one that rolls. */
  readonly isStill?: boolean;
  /** The number's test id. Each digit's is `<id>-<place>-r<n>` (the place counted from the end,
   *  0 for the last; n names the digit's element, a new one for each roll). */
  readonly testID?: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  blur-trail-3

  ${{
    moving: `spring-settle`,
    clip: `overflow-hidden`,
    roll: {
      up: `exit-children-roll-up`,
      down: `exit-children-roll-down`,
    },
    blur: {
      byText: `blur-fade-text`,
      bySize: `blur-fade`,
      none: `blur-fade-none`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
    steady: `tabular-nums`,
    size: {
      xs: `text-xs`,
      sm: `text-sm`,
      base: `text-base`,
      lg: `text-lg`,
      xl: `text-xl`,
    },
    tone: {
      primary: `text-primary`,
      secondary: `text-secondary`,
      danger: `text-danger`,
    },
    weight: {
      normal: `font-normal`,
      medium: `font-medium`,
      semibold: `font-semibold`,
    },
  }}
`;

const Digit = tiwi.text`
  shrink-0
  blur-trail-3

  ${{
    moving: `spring-settle`,
    enter: {
      up: `enter-roll-up`,
      down: `enter-roll-down`,
    },
    blur: {
      byText: `blur-fade-text`,
      bySize: `blur-fade`,
      none: `blur-fade-none`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
  }}
`;

// A separator, a sign, a unit: never rolls in; slides with the row. (One at the front that goes
// with a digit, as the comma of 1,000 going to 999, leaves on the roll with it.) An empty prefix
// or suffix keeps its element, so that a sign that comes or goes only changes its text, but takes
// no width: an empty text element is otherwise laid out a space wide (T360).
const Mark = tiwi.text`
  shrink-0

  ${{
    empty: `w-0`,
  }}
`;

//
// Component.
//

export const AnimatedNumber: FC<AnimatedNumberProps> = props => {
  const { value, format = { kind: "number" }, locale, direction = "byValue", whileRolling = "queue", blurFade = "byText", isClipped = false, isStill = false, hasSteadyWidth, isLive, size, tone, weight, testID } = props;
  const text = formatNumber(value, format, locale);
  const blur = typeof blurFade === "number" ? (`pt${blurFade}` as const) : blurFade;
  const cells = numberCells(text);
  // What was last drawn, place by place: read here, written once the change is committed, so a
  // render React throws away changes nothing.
  const drawn = useRef<Drawn | undefined>(undefined);
  const [, wake] = useReducer((n: number) => n + 1, 0);
  const last = drawn.current;
  const now = performance.now();
  const isChange = last !== undefined && last.value !== value;
  const roll = !last ? "up" : isChange ? rollOf(last.value, value, direction) : last.roll;
  let seq = last?.seq ?? 0;
  // When a digit held back by its place's roll may roll in turn (queue).
  let wakeAt = Infinity;
  // Each place on its own: a digit that changes rolls, whatever the other places are doing. A
  // place that changes again while it rolls either keeps the new digit until the digit rolling in
  // has been seen and then rolls to the latest one, the one rolling in leaving from where it is
  // (queue: only the latest is kept, so a flood of changes stays at most 120 ms of what is on
  // screen behind, and ends on the value), or shows the new digit on the digit rolling in (retarget).
  const places = new Map(cells.filter((c) => c.isDigit).map((c): [string, Place] => {
    const was = last?.places.get(c.key);
    if (!last || isStill) {
      // The first render, a hot reload, and a number that does not move: at rest, in the element it has.
      return [c.key, { digit: c.text, id: was?.id ?? seq++, enter: undefined, committedAt: -Infinity, startedAt: -Infinity }];
    }
    if (!was) {
      // A place the count of digits added: it rolls in.
      return [c.key, { digit: c.text, id: seq++, enter: roll, committedAt: now, startedAt: Infinity }];
    }
    if (was.digit === c.text) {
      return [c.key, was];
    }
    const startedAt = was.startedAt === Infinity && now - was.committedAt >= UNSEEN_MS ? was.committedAt : was.startedAt;
    if (now - startedAt >= (whileRolling === "queue" ? QUEUE_MS : ROLL_MS)) {
      return [c.key, { digit: c.text, id: seq++, enter: roll, committedAt: now, startedAt: Infinity }];
    }
    if (whileRolling === "retarget") {
      return [c.key, { ...was, digit: c.text }];
    }
    // Until the roll before it is on screen, the wait is not counted; the notice of its frame
    // wakes the place, and this only in case no frame comes.
    wakeAt = Math.min(wakeAt, startedAt === Infinity ? was.committedAt + UNSEEN_MS : startedAt + QUEUE_MS);
    return [c.key, was];
  }));

  useLayoutEffect(() => {
    // A roll is committed now, not when it was rendered (React may commit a render tens of
    // milliseconds after it ran), and is on screen once the frame with this commit is presented.
    const committed = performance.now();
    const started = new Map([...places].map(([k, p]): [string, Place] => [k, p.committedAt === now ? { ...p, committedAt: committed } : p]));
    drawn.current = { value, roll, seq, places: started, isHolding: wakeAt !== Infinity };
    const rolled = new Set([...started.values()].filter((p) => p.committedAt === committed).map((p) => p.id));
    if (rolled.size === 0) {
      return;
    }
    void notifyOnNextCommit().then(() => {
      const shown = performance.now();
      const d = drawn.current;
      if (!d) {
        return;
      }
      drawn.current = { ...d, places: new Map([...d.places].map(([k, p]): [string, Place] => [k, rolled.has(p.id) && p.startedAt === Infinity ? { ...p, startedAt: shown } : p])) };
      if (d.isHolding) {
        wake();
      }
    });
  });
  useEffect(() => {
    if (wakeAt === Infinity) {
      return undefined;
    }
    const timer = setTimeout(wake, Math.max(0, wakeAt - performance.now()) + 1);
    return () => clearTimeout(timer);
  });

  return (
    <Layout $roll={isStill ? undefined : roll} $moving={!isStill} $clip={isClipped} $blur={blur} $steady={hasSteadyWidth} $size={size} $tone={tone} $weight={weight} role={isLive ? "status" : undefined} aria-label={text} testID={testID}>
      {cells.map((c) => {
        const place = places.get(c.key);
        return place
          ? <Digit key={`${c.key}-r${place.id}`} $enter={place.enter} $moving={!isStill} $blur={blur} role="none" testID={testID && `${testID}-${c.key}-r${place.id}`}>{place.digit}</Digit>
          : <Mark key={c.key} $empty={c.text === ""} role="none" testID={testID && `${testID}-${c.key}`}>{c.text}</Mark>;
      })}
    </Layout>
  );
};
