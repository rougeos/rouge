// The standard motion, as proposed for the owner (T291, kit/design/motion.md): the curves, the
// candidate sets and the reference systems' published values, and the arithmetic the canvas's
// "Motion: the standard set" entries and their checks share. Pure: nothing here draws.
//
// A spring is the framework's own (docs/protocol.md, "Motion"): a perceptual duration in seconds
// and a bounce, mapped as SwiftUI's `Spring(duration:bounce:)` is: stiffness (2π / duration)²,
// mass 1, damping ratio 1 − bounce (1 / (1 + bounce) when the bounce is below 0). A cubic is CSS's
// `cubic-bezier(x1, y1, x2, y2)`; a path is a run of cubic segments, as Material's "emphasized"
// curve is published for Android.

//
// Types.
//

/** CSS's `cubic-bezier()` control points. */
export type Bezier = readonly [number, number, number, number];

/** One cubic segment of a path, from the previous segment's end: c1, c2 and the end point. */
export type Segment = readonly [number, number, number, number, number, number];

export type Curve =
  | { readonly kind: "spring"; readonly duration: number; readonly bounce: number }
  | { readonly kind: "cubic"; readonly duration: number; readonly points: Bezier; readonly name: string }
  | { readonly kind: "path"; readonly duration: number; readonly segments: readonly Segment[]; readonly name: string }
  | { readonly kind: "none" };

/** The curve for arriving (an entrance, or a change toward the new state) and for leaving. */
export interface Pair {
  readonly in: Curve;
  readonly out: Curve;
}

/** A purpose's curves: for what moves in space (place, size, scale) and for what fades (opacity,
 *  color). The same in most sets; set C splits them. */
export interface Use {
  readonly space: Pair;
  readonly fade: Pair;
}

export type PurposeId = "appear" | "move" | "resize" | "state" | "follow" | "dismiss";

export interface Purpose {
  readonly id: PurposeId;
  readonly label: string;
  /** What it is for, in a line. */
  readonly what: string;
}

export type SetKind = "candidate" | "today" | "reference";

export interface MotionSet {
  readonly id: string;
  readonly label: string;
  readonly kind: SetKind;
  /** Where the values come from, in a line. */
  readonly source: string;
  /** The purposes that never pass their target in this set (checked frame by frame). */
  readonly isSettledWithoutBounce: boolean;
  readonly uses: Readonly<Record<PurposeId, Use>>;
}

export interface CurveStats {
  /** Milliseconds to 50%, 90% and 99% of the way, and to within 0.1% for good. */
  readonly t50: number;
  readonly t90: number;
  readonly t99: number;
  readonly rest: number;
  /** How far past the target it goes, as a share of the travel (0: never). */
  readonly overshoot: number;
  /** Its speed as it arrives, against its average speed (0: a soft end; 1: as fast as on
   *  average; a linear curve ends at 1). */
  readonly endSpeed: number;
}

//
// Constants.
//

export const PURPOSES: readonly Purpose[] = [
  { id: "appear", label: "Appear", what: "Something appearing or leaving in place: a popover, a menu, a tooltip, a banner's content." },
  { id: "move", label: "Move", what: "A panel, sheet or column travelling across the screen, in and out." },
  { id: "resize", label: "Resize", what: "Something changing size or place within a layout, and what it pushes." },
  { id: "state", label: "State", what: "A change in place: a color, a toggle's thumb, a check, a selection." },
  { id: "follow", label: "Follow", what: "Something under the finger, and its release from the gesture's speed." },
  { id: "dismiss", label: "Dismiss", what: "Something leaving for good: a removed row, a cleared notification." },
];

/** The slow-motion factor of the canvas's switch. */
export const SLOW = 5;

/** The tempo choices for the candidate sets: every duration multiplied by this. */
export const TEMPOS = { quicker: 0.8, proposed: 1, calmer: 1.25 } as const;
export type Tempo = keyof typeof TEMPOS;

/** What reduced motion leaves of a fade: at most this long, on CSS's ease-in-out (the renderer's
 *  own rule, `REDUCED_FADE`). */
export const REDUCED_FADE_S = 0.18;

const EASE_IN_OUT: Bezier = [0.42, 0, 0.58, 1];

/** The canvas's stages, and the places and sizes its motions run between, in points (its checks
 *  read the same numbers). */
export const STAGE = { w: 300, h: 168 };
export const PLACES = {
  panel: { w: 132, shown: 300 - 132, hidden: 300 + 12 },
  popover: { scale: 0.96 },
  card: { small: [112, 64], large: [236, 132] },
  toggle: { off: 3, on: 25 },
  row: { h: 34, slide: 48 },
  notice: { shown: 40, hidden: 312 },
} as const;

//
// Curves.
//

export const spring = (duration: number, bounce = 0): Curve => ({ kind: "spring", duration, bounce });
export const cubic = (ms: number, points: Bezier, name: string): Curve => ({ kind: "cubic", duration: ms / 1000, points, name });
const path = (ms: number, segments: readonly Segment[], name: string): Curve => ({ kind: "path", duration: ms / 1000, segments, name });
export const NONE: Curve = { kind: "none" };

/** A spring given as stiffness and damping ratio (Compose's `spring()`, mass 1). */
export const stiff = (stiffness: number, ratio: number): Curve => spring(+(2 * Math.PI / Math.sqrt(stiffness)).toFixed(4), +(1 - ratio).toFixed(4));
/** A spring given as mass, stiffness and damping (Core Animation's `CASpringAnimation`). */
export const physical = (mass: number, k: number, c: number): Curve => {
  const omega = Math.sqrt(k / mass), zeta = c / (2 * Math.sqrt(k * mass));
  return spring(+(2 * Math.PI / omega).toFixed(4), +(zeta <= 1 ? 1 - zeta : 1 / zeta - 1).toFixed(4));
};

const same = (c: Curve): Pair => ({ in: c, out: c });
const pair = (a: Curve, b: Curve): Pair => ({ in: a, out: b });
const one = (p: Pair): Use => ({ space: p, fade: p });

// The references' named curves.
const M3 = {
  emphasized: path(0, [[0.05, 0, 0.133333, 0.06, 0.166666, 0.4], [0.208333, 0.82, 0.25, 1, 1, 1]], "emphasized"),
  emphasizedDecelerate: [0.05, 0.7, 0.1, 1] as Bezier,
  emphasizedAccelerate: [0.3, 0, 0.8, 0.15] as Bezier,
  standard: [0.2, 0, 0, 1] as Bezier,
  standardAccelerate: [0.3, 0, 1, 1] as Bezier,
};
const FLUENT = {
  decelerateMax: [0.1, 0.9, 0.2, 1] as Bezier,
  decelerateMid: [0, 0, 0, 1] as Bezier,
  accelerateMax: [0.9, 0.1, 1, 0.2] as Bezier,
  accelerateMid: [1, 0, 1, 1] as Bezier,
  easyEase: [0.33, 0, 0.67, 1] as Bezier,
};
const CARBON = {
  standard: [0.2, 0, 0.38, 0.9] as Bezier,
  entrance: [0, 0, 0.38, 0.9] as Bezier,
  exit: [0.2, 0, 1, 0.9] as Bezier,
};
const withMs = (c: Curve, ms: number): Curve => (c.kind === "path" ? { ...c, duration: ms / 1000 } : c);

// Ours, today (kit/design/tokens.md, "Motion"; the core's defaults; the prototypes).
const EASE_OUT: Bezier = [0, 0, 0.2, 1];
const EASE_IN: Bezier = [0.4, 0, 1, 1];
const OVERSHOOT: Bezier = [0.34, 1.4, 0.64, 1];

//
// Sets.
//

/** A set in which every purpose, both ways, is one spring: SwiftUI's presets. */
const everywhere = (c: Curve, follow: Curve = c): Record<PurposeId, Use> => ({
  appear: one(same(c)), move: one(same(c)), resize: one(same(c)), state: one(same(c)), follow: one(same(follow)), dismiss: one(same(c)),
});

/** The set the owner chose as the standard (D229; the owner, 2026-12-23: "Let's go for option A
 *  for now (springs no bounce)."): its values are the library's tokens (design/theme.css,
 *  --motion-*), and a unit test holds the two equal. */
export const STANDARD_ID = "a";

/** The bounce of "A+" until the owner tunes it (Apple: 0.15 "doesn't feel very bouncy yet"). */
export const A_BOUNCE = 0.15;

/** "A+": A's springs and durations, every one with a little bounce (the owner, 2026-12-22, in
 *  T291's design round: "Could we have a springs option with just a little bit of bounce?"). */
export const springsWithBounce = (bounce: number): MotionSet => ({
  id: "a-bounce",
  label: "A+ · springs, a little bounce",
  kind: "candidate",
  source: `A's springs and durations with a little bounce on every one: bounce ${+bounce.toFixed(2)} (0 is A; Apple: 0.15 "doesn't feel very bouncy yet", 0.3 is "noticeable bounciness").`,
  isSettledWithoutBounce: bounce <= 0,
  uses: {
    appear: one(pair(spring(0.25, bounce), spring(0.2, bounce))),
    move: one(pair(spring(0.4, bounce), spring(0.3, bounce))),
    resize: one(same(spring(0.3, bounce))),
    state: one(same(spring(0.2, bounce))),
    follow: one(same(spring(0.3, bounce))),
    dismiss: one(pair(spring(0.4, bounce), spring(0.25, bounce))),
  },
});

export const SETS: readonly MotionSet[] = [
  {
    id: "a",
    label: "A · springs, no bounce",
    kind: "candidate",
    source: "Apple's model (WWDC23): every motion a spring of duration and bounce, bounce 0; durations ours, shorter than SwiftUI's 0.5 s for a desktop.",
    isSettledWithoutBounce: true,
    uses: {
      appear: one(pair(spring(0.25), spring(0.2))),
      move: one(pair(spring(0.4), spring(0.3))),
      resize: one(same(spring(0.3))),
      state: one(same(spring(0.2))),
      follow: one(same(spring(0.3))),
      dismiss: one(pair(spring(0.4), spring(0.25))),
    },
  },
  springsWithBounce(A_BOUNCE),
  {
    id: "b",
    label: "B · curves and durations",
    kind: "candidate",
    source: "Material 3's easing tokens (decelerate in, accelerate out, standard in place) on desktop durations (Material: 150 to 200 ms on desktop); a release is a spring, as everywhere.",
    isSettledWithoutBounce: true,
    uses: {
      appear: one(pair(cubic(200, M3.emphasizedDecelerate, "emphasized decelerate"), cubic(150, M3.emphasizedAccelerate, "emphasized accelerate"))),
      move: one(pair(cubic(300, M3.emphasizedDecelerate, "emphasized decelerate"), cubic(200, M3.emphasizedAccelerate, "emphasized accelerate"))),
      resize: one(same(cubic(250, M3.standard, "standard"))),
      state: one(same(cubic(150, M3.standard, "standard"))),
      follow: one(same(spring(0.3))),
      dismiss: one(pair(cubic(300, M3.emphasizedDecelerate, "emphasized decelerate"), cubic(200, M3.emphasizedAccelerate, "emphasized accelerate"))),
    },
  },
  {
    id: "c",
    label: "C · springs to move, curves to fade",
    kind: "candidate",
    source: "Material 3 Expressive's split (spatial against effects): what moves in space on A's springs; opacity and color on today's dialog curves, 150 ms ease-out in, 120 ms ease-in out.",
    isSettledWithoutBounce: true,
    uses: {
      appear: { space: pair(spring(0.25), spring(0.2)), fade: pair(cubic(150, EASE_OUT, "ease-out"), cubic(120, EASE_IN, "ease-in")) },
      move: { space: pair(spring(0.4), spring(0.3)), fade: pair(cubic(150, EASE_OUT, "ease-out"), cubic(120, EASE_IN, "ease-in")) },
      resize: { space: same(spring(0.3)), fade: same(cubic(150, EASE_OUT, "ease-out")) },
      state: { space: same(spring(0.2)), fade: same(cubic(150, EASE_OUT, "ease-out")) },
      follow: one(same(spring(0.3))),
      dismiss: { space: pair(spring(0.4), spring(0.25)), fade: pair(cubic(150, EASE_OUT, "ease-out"), cubic(120, EASE_IN, "ease-in")) },
    },
  },
  {
    id: "today",
    label: "Today · our tokens and prototypes",
    kind: "today",
    source: "The dialog's 150 ms ease-out in and 120 ms ease-in out; the notification column's 0.45 s spring (desktop.tsx, CROP_MOTION; it was 0.22 s before T225); spring-expand and spring-settle; the switch's 250 ms overshoot; the core's drag return.",
    isSettledWithoutBounce: false,
    uses: {
      appear: one(pair(cubic(150, EASE_OUT, "ease-out"), cubic(120, EASE_IN, "ease-in"))),
      move: one(same(spring(0.45))),
      resize: one(pair(spring(0.35, 0.25), spring(0.35, 0.15))),
      // The thumb on the overshoot, played exactly; the track's color on ease-out, which the
      // framework runs as a spring of its duration.
      state: { space: same(cubic(250, OVERSHOOT, "ease-overshoot")), fade: same(spring(0.25)) },
      follow: one(same(spring(0.5, 0.35))),
      dismiss: one(pair(spring(0.45), cubic(120, EASE_IN, "ease-in"))),
    },
  },
  {
    id: "swiftui",
    label: "SwiftUI · default (0.55 s, no bounce)",
    kind: "reference",
    source: "Apple, Animation.default since iOS 17: spring(response 0.55, dampingFraction 1.0), everywhere.",
    isSettledWithoutBounce: true,
    uses: everywhere(spring(0.55)),
  },
  {
    id: "swiftui-snappy",
    label: "SwiftUI · snappy (0.5 s, bounce 0.15)",
    kind: "reference",
    source: "Apple, .snappy: duration 0.5, bounce 0.15, everywhere.",
    isSettledWithoutBounce: false,
    uses: everywhere(spring(0.5, 0.15)),
  },
  {
    id: "swiftui-bouncy",
    label: "SwiftUI · bouncy (0.5 s, bounce 0.3)",
    kind: "reference",
    source: "Apple, .bouncy: duration 0.5, bounce 0.3, everywhere.",
    isSettledWithoutBounce: false,
    uses: everywhere(spring(0.5, 0.3)),
  },
  {
    id: "core-animation",
    label: "Core Animation · implicit (0.25 s, default curve)",
    kind: "reference",
    source: "Apple, an implicit animation: 0.25 s on the 'default' timing function (0.25, 0.1, 0.25, 1), everywhere; a release on CASpringAnimation's defaults (mass 1, stiffness 100, damping 10).",
    isSettledWithoutBounce: false,
    uses: everywhere(cubic(250, [0.25, 0.1, 0.25, 1], "default"), physical(1, 100, 10)),
  },
  {
    id: "m3-easing",
    label: "Material 3 · easing tokens",
    kind: "reference",
    source: "Material 3's tokens on mobile durations: emphasized decelerate in, accelerate out; emphasized (the path) to move; standard in place. The pairings follow Material's rules; the durations per use are ours.",
    isSettledWithoutBounce: false,
    uses: {
      appear: one(pair(cubic(250, M3.emphasizedDecelerate, "emphasized decelerate"), cubic(200, M3.emphasizedAccelerate, "emphasized accelerate"))),
      move: one(pair(withMs(M3.emphasized, 500), cubic(200, M3.emphasizedAccelerate, "emphasized accelerate"))),
      resize: one(same(withMs(M3.emphasized, 500))),
      state: one(same(cubic(200, M3.standard, "standard"))),
      follow: one(same(stiff(700, 0.9))),
      dismiss: one(pair(cubic(400, M3.emphasizedDecelerate, "emphasized decelerate"), cubic(200, M3.standardAccelerate, "standard accelerate"))),
    },
  },
  {
    id: "m3-springs",
    label: "Material 3 · springs, standard scheme",
    kind: "reference",
    source: "Material 3's standard motion scheme: spatial springs (damping 0.9; stiffness 1400 fast, 700 default) for place and size, effects springs (damping 1; 3800 fast, 1600 default) for opacity and color.",
    isSettledWithoutBounce: false,
    uses: {
      appear: { space: same(stiff(1400, 0.9)), fade: same(stiff(1600, 1)) },
      move: { space: same(stiff(700, 0.9)), fade: same(stiff(1600, 1)) },
      resize: { space: same(stiff(700, 0.9)), fade: same(stiff(1600, 1)) },
      state: { space: same(stiff(1400, 0.9)), fade: same(stiff(3800, 1)) },
      follow: one(same(stiff(700, 0.9))),
      dismiss: { space: same(stiff(700, 0.9)), fade: same(stiff(1600, 1)) },
    },
  },
  {
    id: "m3-expressive",
    label: "Material 3 · springs, expressive scheme",
    kind: "reference",
    source: "Material 3's expressive scheme: spatial springs damping 0.6 at stiffness 800 (fast), 0.8 at 380 (default); effects as the standard scheme.",
    isSettledWithoutBounce: false,
    uses: {
      appear: { space: same(stiff(800, 0.6)), fade: same(stiff(1600, 1)) },
      move: { space: same(stiff(380, 0.8)), fade: same(stiff(1600, 1)) },
      resize: { space: same(stiff(380, 0.8)), fade: same(stiff(1600, 1)) },
      state: { space: same(stiff(800, 0.6)), fade: same(stiff(3800, 1)) },
      follow: one(same(stiff(380, 0.8))),
      dismiss: { space: same(stiff(380, 0.8)), fade: same(stiff(1600, 1)) },
    },
  },
  {
    id: "fluent",
    label: "Fluent 2 · curves and durations",
    kind: "reference",
    source: "Fluent UI's tokens: decelerate to enter, accelerate to leave, easy-ease in place; normal 200, fast 150, slow 300, faster 100 ms. The pairings follow Fluent's rules; they are ours. A release is ours (A's spring).",
    isSettledWithoutBounce: false,
    uses: {
      appear: one(pair(cubic(200, FLUENT.decelerateMid, "decelerate mid"), cubic(150, FLUENT.accelerateMid, "accelerate mid"))),
      move: one(pair(cubic(300, FLUENT.decelerateMax, "decelerate max"), cubic(200, FLUENT.accelerateMax, "accelerate max"))),
      resize: one(same(cubic(250, FLUENT.easyEase, "easy ease"))),
      state: one(same(cubic(100, FLUENT.easyEase, "easy ease"))),
      follow: one(same(spring(0.3))),
      dismiss: one(pair(cubic(300, FLUENT.decelerateMax, "decelerate max"), cubic(200, FLUENT.accelerateMid, "accelerate mid"))),
    },
  },
  {
    id: "carbon",
    label: "Carbon · productive",
    kind: "reference",
    source: "IBM Carbon's productive curves on its duration tokens as Carbon assigns them: toggle 70 ms, fade 110, short movement 150, expansion and toast 240. A release is ours (A's spring).",
    isSettledWithoutBounce: false,
    uses: {
      appear: one(pair(cubic(150, CARBON.entrance, "entrance"), cubic(110, CARBON.exit, "exit"))),
      move: one(pair(cubic(240, CARBON.entrance, "entrance"), cubic(150, CARBON.exit, "exit"))),
      resize: one(same(cubic(240, CARBON.standard, "standard"))),
      state: one(same(cubic(70, CARBON.standard, "standard"))),
      follow: one(same(spring(0.3))),
      dismiss: one(pair(cubic(240, CARBON.entrance, "entrance"), cubic(150, CARBON.exit, "exit"))),
    },
  },
];

export const setById = (id: string): MotionSet => SETS.find((s) => s.id === id) ?? SETS[0]!;

//
// Arithmetic.
//

/** The damping ratio of a spring's bounce, as SwiftUI maps it. */
export function dampingRatio(bounce: number): number {
  return bounce >= 0 ? 1 - bounce : 1 / (1 + bounce);
}

/** A spring's stiffness and damping at mass 1 (what SwiftUI's `Spring` reports for it). */
export function physics(duration: number, bounce: number): { stiffness: number; damping: number } {
  const w = (2 * Math.PI) / duration;
  return { stiffness: w * w, damping: 2 * dampingRatio(bounce) * w };
}

/** Where a spring from rest is after `t` seconds, as a share of its travel (unit step). */
export function springAt(duration: number, bounce: number, t: number): number {
  if (t <= 0) {
    return 0;
  }
  const w = (2 * Math.PI) / duration, z = dampingRatio(bounce);
  if (Math.abs(z - 1) < 1e-6) {
    return 1 - Math.exp(-w * t) * (1 + w * t);
  }
  if (z < 1) {
    const wd = w * Math.sqrt(1 - z * z);
    return 1 - Math.exp(-z * w * t) * (Math.cos(wd * t) + ((z * w) / wd) * Math.sin(wd * t));
  }
  const s = Math.sqrt(z * z - 1), r1 = -w * (z - s), r2 = -w * (z + s);
  return 1 + (r2 * Math.exp(r1 * t) - r1 * Math.exp(r2 * t)) / (r1 - r2);
}

/** A cubic Bézier from (0, 0) to (1, 1): its y where its x is `x`. */
export function bezierAt(points: Bezier, x: number): number {
  return segmentAt([0, 0], [points[0], points[1], points[2], points[3], 1, 1], x);
}

/** A cubic segment from `p0`: its y where its x is `x` (x is monotonic along every curve here). */
function segmentAt(p0: readonly [number, number], s: Segment, x: number): number {
  const [x0, y0] = p0, [x1, y1, x2, y2, x3, y3] = s;
  if (x <= x0) {
    return y0;
  }
  if (x >= x3) {
    return y3;
  }
  const bx = (u: number) => ((1 - u) ** 3) * x0 + 3 * ((1 - u) ** 2) * u * x1 + 3 * (1 - u) * u * u * x2 + u ** 3 * x3;
  const by = (u: number) => ((1 - u) ** 3) * y0 + 3 * ((1 - u) ** 2) * u * y1 + 3 * (1 - u) * u * u * y2 + u ** 3 * y3;
  let lo = 0, hi = 1, u = 0.5;
  for (let i = 0; i < 60; i++) {
    u = (lo + hi) / 2;
    if (bx(u) < x) {
      lo = u;
    } else {
      hi = u;
    }
  }
  return by(u);
}

/** A path of segments from (0, 0): its y where its x is `x`. */
function pathAt(segments: readonly Segment[], x: number): number {
  let p0: [number, number] = [0, 0];
  for (const s of segments) {
    if (x <= s[4]) {
      return segmentAt(p0, s, x);
    }
    p0 = [s[4], s[5]];
  }
  return p0[1];
}

/** Where a curve is `t` seconds in, as a share of its travel (it may pass 1 and come back). */
export function at(c: Curve, t: number): number {
  switch (c.kind) {
    case "none":
      return 1;
    case "spring":
      return springAt(c.duration, c.bounce, t);
    case "cubic":
      return c.duration <= 0 || t >= c.duration ? 1 : bezierAt(c.points, Math.max(0, t / c.duration));
    case "path":
      return c.duration <= 0 || t >= c.duration ? 1 : pathAt(c.segments, Math.max(0, t / c.duration));
  }
}

/** Where a tween is at a share `x` (0 to 1) of its duration; a spring is not a tween. */
export function tweenAt(c: Curve, x: number): number {
  return c.kind === "cubic" ? bezierAt(c.points, x) : c.kind === "path" ? pathAt(c.segments, x) : 1;
}

/** Every duration of a curve multiplied by `k` (slow motion, a tempo). A spring of `k` times the
 *  duration and the same bounce is the same motion, `k` times slower. */
export function scaled(c: Curve, k: number): Curve {
  return c.kind === "none" ? c : { ...c, duration: c.duration * k };
}

/** The curve the renderer runs for this one, or none when the page has to step it: springs are
 *  the renderer's; tweens are stepped by the page (a cubic that stays inside 0..1 would run as a
 *  spring of its duration on a change, and an accelerating one would not compile). */
export function isRendererCurve(c: Curve): boolean {
  return c.kind === "spring" || c.kind === "none";
}

/** How long the curve takes to be at rest: within 0.1% of its travel from then on, in seconds. */
export function restTime(c: Curve): number {
  if (c.kind === "none") {
    return 0;
  }
  if (c.kind !== "spring") {
    return c.duration;
  }
  const step = 0.001, end = Math.max(2, c.duration * 12);
  let last = 0;
  for (let t = 0; t <= end; t += step) {
    if (Math.abs(1 - springAt(c.duration, c.bounce, t)) > 0.001) {
      last = t;
    }
  }
  return last + step;
}

/** The times, the overshoot and the end speed of a curve. */
export function stats(c: Curve): CurveStats {
  if (c.kind === "none") {
    return { t50: 0, t90: 0, t99: 0, rest: 0, overshoot: 0, endSpeed: 0 };
  }
  const rest = restTime(c), step = 0.0005;
  let t50 = -1, t90 = -1, t99 = -1, peak = 0;
  for (let t = 0; t <= rest + step; t += step) {
    const x = at(c, t);
    if (t50 < 0 && x >= 0.5) {
      t50 = t;
    }
    if (t90 < 0 && x >= 0.9) {
      t90 = t;
    }
    if (t99 < 0 && x >= 0.99) {
      t99 = t;
    }
    peak = Math.max(peak, x);
  }
  // A tween's speed over its last 1% of time, against its average; a spring's is nil at rest.
  const endSpeed = c.kind === "spring" ? 0 : (1 - tweenAt(c, 0.99)) / 0.01;
  const ms = (t: number) => Math.round(Math.max(0, t) * 1000);
  return { t50: ms(t50), t90: ms(t90), t99: ms(t99), rest: ms(rest), overshoot: Math.max(0, peak - 1), endSpeed };
}

/** What reduced motion makes of a purpose's curves: nothing travels, scales or changes size (it
 *  lands at once), and a fade is a fade of at most 180 ms on ease-in-out. */
export function reduced(use: Use): Use {
  const seconds = (c: Curve) => (c.kind === "none" || c.duration <= 0 ? REDUCED_FADE_S : Math.min(REDUCED_FADE_S, c.duration));
  const fade = (c: Curve): Curve => cubic(seconds(c) * 1000, EASE_IN_OUT, "reduced fade");
  return { space: { in: NONE, out: NONE }, fade: { in: fade(use.fade.in), out: fade(use.fade.out) } };
}

/** A curve in words, for the readouts: "spring 0.35 s, bounce 0" or "cubic-bezier(…) 200 ms". */
export function describe(c: Curve): string {
  const n = (x: number) => `${+x.toFixed(3)}`;
  switch (c.kind) {
    case "none":
      return "none (lands at once)";
    case "spring":
      return `spring ${n(c.duration)} s, bounce ${n(c.bounce)}`;
    case "cubic":
      return `${c.name} (${c.points.map(n).join(", ")}) ${Math.round(c.duration * 1000)} ms`;
    case "path":
      return `${c.name} (a path) ${Math.round(c.duration * 1000)} ms`;
  }
}

/** The numbers that tell a curve's feel: when it is 90% there, at rest, and how it ends. */
export function summary(c: Curve): string {
  if (c.kind === "none") {
    return "";
  }
  const s = stats(c);
  const end = s.overshoot > 0.0005 ? `passes by ${(s.overshoot * 100).toFixed(1)}%` : s.endSpeed > 0.05 ? `ends at ${s.endSpeed.toFixed(2)}× its average speed` : "soft end";
  return `90% at ${s.t90} ms · at rest ${s.rest} ms · ${end}`;
}
