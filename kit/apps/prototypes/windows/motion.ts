// Window open and close animations to try (T146; research: kit/docs/proposals/window-animations.md).
// Pure: what each animation is, as poses and springs, and the pose at any time, so that the page
// can play it on the renderer's springs and hold it at any point with the scrubber, and a test can
// say where the window's edges are.
//
// A window is drawn through four nested elements, each with its own spring:
//   fade   — opacity
//   travel — an offset (a rise, or the way from the dock icon)
//   zoom   — a scale (from the dock icon's size), about the same edge as the tilt, or the centre
//   tilt   — a turn about the horizontal axis with perspective, or a vertical stretch, about the
//            top or bottom edge
// so that the tilt can settle more slowly than the travel and the zoom ("Top first": the window
// grows from its top edge, which the travel brings home on the quicker spring, while the tilt
// lets the bottom edge follow on the slower one, as the reference's app launch does). The recording we
// could study shows the top edge leading but cannot tell a tilt from a stretch, so both are here
// at the same timings: "Top first (tilt)" and "Top first (stretch)", in which the bottom edge
// follows the slower spring by a vertical stretch about the top edge, with no perspective.
// The renderer springs everything but the stretch, a scale along one axis, which it sets at once;
// the page steps that one itself, frame by frame (windows.canvas.tsx).

export type Kind = "none" | "fade" | "top" | "stretch" | "glide" | "dock";
export type Direction = "open" | "close";
/** A spring: a perceptual duration in seconds and a bounce, as the framework's `spring` prop. */
export type Spring = [number, number];

export const KINDS: { value: Kind; label: string }[] = [
  { value: "none", label: "None" },
  { value: "fade", label: "Fade and scale" },
  { value: "top", label: "Top first (tilt)" },
  { value: "stretch", label: "Top first (stretch)" },
  { value: "glide", label: "Glide" },
  { value: "dock", label: "From the dock" },
];

export type Curve = "smooth" | "slight" | "snappy" | "bouncy";
/** The curves: springs as Apple's presets define them (a bounce on a duration), and a slight
 *  bounce, as the reference's app launch has ("a very slight bounce"). */
export const CURVES: { value: Curve; label: string; bounce: number }[] = [
  { value: "smooth", label: "Smooth", bounce: 0 },
  { value: "slight", label: "Slight", bounce: 0.1 },
  { value: "snappy", label: "Snappy", bounce: 0.15 },
  { value: "bouncy", label: "Bouncy", bounce: 0.3 },
];

/** The settings of one direction. Angles in degrees, lengths in points, times in seconds. */
export interface Side {
  duration: number;
  /** The tilt at the hidden end (Top first, Glide). */
  tilt: number;
  /** A rise (opening) or drop (closing), in points, for the kinds that do not travel from the
   *  dock icon. */
  rise: number;
  /** The scale at the hidden end; 0: the dock icon's size. */
  scale: number;
  /** Top first, opening: how much slower the tilt settles than the travel (the bottom edge lags).
   *  Closing: how much faster the tilt is than the travel (the top edge leaves first). */
  lag: number;
  curve: Curve;
}

export interface Settings {
  kind: Kind;
  open: Side;
  close: Side;
  /** The perspective distance, in points. */
  perspective: number;
  /** Slow motion: 1, 5 or 10 times slower. */
  slow: number;
  /** Reduced motion: a short fade and nothing else, whatever the kind. */
  reduce: boolean;
  /** Where the kinds that grow out of something (Top first, From the dock) open from and close
   *  into; the dock icon if not given. */
  from?: Origin;
}

/** Per kind, the defaults of each side: restrained, as the owner asked ("subtle"). */
export const DEFAULTS: Record<Kind, { open: Side; close: Side }> = {
  none: {
    open: { duration: 0, tilt: 0, rise: 0, scale: 1, lag: 1, curve: "smooth" },
    close: { duration: 0, tilt: 0, rise: 0, scale: 1, lag: 1, curve: "smooth" },
  },
  // The plain baseline: our dialog token's scale (0.98) is too small to read on a window; KDE's
  // default is 0.8 and GNOME closes to 0.8. 0.96 sits between.
  fade: {
    open: { duration: 0.24, tilt: 0, rise: 0, scale: 0.96, lag: 1, curve: "smooth" },
    close: { duration: 0.18, tilt: 0, rise: 0, scale: 0.96, lag: 1, curve: "smooth" },
  },
  // The reference's app launch, read from a recording (the doc, section 2.2): out of the icon,
  // about 90% there in 165 ms and settled by about 300 ms with a slight overshoot, the top edge
  // home before the bottom edge. Closing back into the icon in about 130 to 250 ms.
  top: {
    open: { duration: 0.3, tilt: 6, rise: 0, scale: 0, lag: 1.35, curve: "slight" },
    close: { duration: 0.24, tilt: 4, rise: 0, scale: 0, lag: 1.35, curve: "smooth" },
  },
  // The same, read as a stretch (the bottom edge where the tilt would put it).
  stretch: {
    open: { duration: 0.3, tilt: 6, rise: 0, scale: 0, lag: 1.35, curve: "slight" },
    close: { duration: 0.24, tilt: 4, rise: 0, scale: 0, lag: 1.35, curve: "smooth" },
  },
  // KDE's Glide: 3 degrees, pushed back 30 in depth (about a scale of d / (d + 30)), 160 ms; its
  // opacity starts at 0.4 (opening).
  glide: {
    open: { duration: 0.16, tilt: 3, rise: 0, scale: 0.976, lag: 1, curve: "smooth" },
    close: { duration: 0.16, tilt: 3, rise: 0, scale: 0.976, lag: 1, curve: "smooth" },
  },
  dock: {
    open: { duration: 0.32, tilt: 0, rise: 0, scale: 0, lag: 1, curve: "smooth" },
    close: { duration: 0.26, tilt: 0, rise: 0, scale: 0, lag: 1, curve: "smooth" },
  },
};

/** Where a window opens from: the dock icon below it; its own place (a slightly smaller card
 *  whose top edge is just below the window's, so the top edge has a short way to go and the
 *  bottom edge a long one); or a small card at the screen's centre (a launcher's result: the top
 *  edge goes up and the bottom edge down, as on the phone). */
export type Origin = "dock" | "place" | "center";
export const ORIGINS: { value: Origin; label: string }[] = [
  { value: "dock", label: "Dock icon" },
  { value: "place", label: "In place" },
  { value: "center", label: "Center of the screen" },
];
/** In place: the card's scale when a side's start scale is 0, and how far below the window's top
 *  edge its top edge starts. */
export const PLACE_SCALE = 0.85;
export const PLACE_DROP = 8;

export const PERSPECTIVE = 1200;
/** Reduced motion's fade, opening and closing. */
export const REDUCED_FADE = 0.15;

export function defaultSettings(kind: Kind = "top"): Settings {
  return { kind, open: { ...DEFAULTS[kind].open }, close: { ...DEFAULTS[kind].close }, perspective: PERSPECTIVE, slow: 1, reduce: false };
}

/** What a window draws: the four elements' values. */
export interface Pose {
  opacity: number;
  /** The travel element's offset, points. */
  dx: number;
  dy: number;
  /** The zoom element's scale, about the pivot. */
  scale: number;
  /** The tilt element: degrees about the horizontal axis (CSS's sign: positive tips the top edge
   *  away), and a vertical scale (the stretch), about its top or bottom edge. */
  rotx: number;
  sy: number;
  /** The edge the zoom and the tilt turn about (the middle of it), or the centre. */
  pivot: "top" | "bottom" | "center";
}

export const REST: Pose = { opacity: 1, dx: 0, dy: 0, scale: 1, rotx: 0, sy: 1, pivot: "center" };

export interface Springs { fade: Spring | null; travel: Spring | null; zoom: Spring | null; tilt: Spring | null }

/** Where the window and the dock icon it opens from are. */
export interface Geometry {
  /** The window's size. */
  w: number;
  h: number;
  /** The dock icon's centre minus the window's centre, and its size. */
  dock: [number, number];
  icon: number;
  /** The screen's centre minus the window's centre (Center of the screen); the dock's if not
   *  given. */
  center?: [number, number];
}

/** A side's animation: the hidden end's pose (where an opening starts, where a closing ends) and
 *  the springs. `null` springs land at once. */
export interface Plan {
  hidden: Pose;
  springs: Springs;
  /** The stretch reading: the vertical scale is worked out each frame (movePose). */
  stretch?: boolean;
}

const bounceOf = (c: Curve) => CURVES.find((x) => x.value === c)?.bounce ?? 0;

export function plan(s: Settings, dir: Direction, g: Geometry): Plan {
  const side = dir === "open" ? s.open : s.close;
  const k = s.slow;
  const b = bounceOf(side.curve);
  const sp = (d: number, bounce = b): Spring | null => (d > 0 ? [d * k, bounce] : null);
  const none: Springs = { fade: null, travel: null, zoom: null, tilt: null };
  if (s.reduce) {
    // A short fade only (Apple's guidance: transitions on x, y and z become fades).
    return { hidden: { ...REST, opacity: 0 }, springs: { ...none, fade: sp(REDUCED_FADE, 0) } };
  }
  const d = side.duration;
  const from = s.from ?? "dock";
  const iconScale = side.scale > 0 ? side.scale : from === "place" ? PLACE_SCALE : g.icon / g.w;
  const fromDock = (g: Geometry, p: Pose) => fromOrigin(g, from, p);
  switch (s.kind) {
    case "none":
      return { hidden: { ...REST, opacity: 0 }, springs: none };
    case "fade":
      return { hidden: { ...REST, opacity: 0, scale: side.scale, pivot: "center" }, springs: { ...none, fade: sp(d * 0.7, 0), zoom: sp(d) } };
    case "top":
      if (dir === "open") {
        // Out of the dock icon, its bottom edge tipped away about the top edge; the tilt settles
        // `lag` times slower than the travel and the zoom, so the top edge is home first.
        return {
          hidden: fromDock(g, { opacity: 0, dx: 0, dy: side.rise, scale: iconScale, rotx: -side.tilt, sy: 1, pivot: "top" }),
          springs: { fade: sp(d * 0.3, 0), travel: sp(d), zoom: sp(d), tilt: sp(d * side.lag) },
        };
      }
      // Back into the icon, the top edge leaving first: tipped away about the bottom edge, on a
      // spring `lag` times quicker than the travel and the zoom.
      return {
        hidden: fromDock(g, { opacity: 0, dx: 0, dy: side.rise, scale: iconScale, rotx: side.tilt, sy: 1, pivot: "bottom" }),
        springs: { fade: sp(d * 0.9, 0), travel: sp(d), zoom: sp(d), tilt: sp(d / side.lag) },
      };
    case "stretch": {
      // The same start, timings and pivot, with no tilt: the far edge follows the slower spring
      // by a vertical stretch about the pivot edge (movePose), with no perspective.
      const tilted = plan({ ...s, kind: "top" }, dir, g);
      return { hidden: fromDock(g, { ...tilted.hidden, dx: 0, dy: side.rise, rotx: 0, sy: 1 }), springs: tilted.springs, stretch: true };
    }
    case "glide":
      // About the top edge opening, about the bottom edge closing, as KDE's Glide.
      return {
        hidden: { opacity: dir === "open" ? 0.4 : 0, dx: 0, dy: side.rise, scale: side.scale, rotx: dir === "open" ? -side.tilt : side.tilt, sy: 1, pivot: dir === "open" ? "top" : "bottom" },
        springs: { fade: sp(d, 0), travel: sp(d), zoom: sp(d), tilt: sp(d) },
      };
    case "dock":
      return {
        hidden: fromDock(g, { opacity: 0, dx: 0, dy: 0, scale: iconScale, rotx: 0, sy: 1, pivot: "center" }),
        springs: { fade: sp(d * 0.3, 0), travel: sp(d), zoom: sp(d), tilt: null },
      };
  }
}

/** A pose out of (or into) its origin: the offset that puts the shrunk window's centre on the
 *  origin's centre, given its pivot, scale and stretch, plus the pose's own offset. */
function fromOrigin(g: Geometry, from: Origin, p: Pose): Pose {
  const py = p.pivot === "top" ? 0 : p.pivot === "bottom" ? 1 : 0.5;
  // The shrunk window's centre, from the window's centre at rest.
  const centre = (py - 0.5) * g.h * (1 - p.scale * p.sy);
  const o: [number, number] = from === "dock" ? g.dock
    : from === "center" ? (g.center ?? g.dock)
    : [0, PLACE_DROP - 0.5 * g.h * (1 - p.scale * p.sy)];
  return { ...p, dx: o[0] + p.dx, dy: o[1] - centre + p.dy };
}

/** Where a window turned back during its opening goes: the opening's start, invisible (Glide
 *  starts at 0.4), with the same pivot, so the turn back does not jump. */
export function turnedBack(p: Plan): Pose {
  return { ...p.hidden, opacity: 0 };
}

// ------------------------------------------------------------------ springs

/** How far a spring from 0 to 1, at rest at the start, has gone after `t` seconds (SwiftUI's
 *  definition: ω = 2π / duration, damping ratio 1 − bounce, or 1 / (1 + bounce) below 0). */
export function springAt([d, bounce]: Spring, t: number): number {
  if (t <= 0) return 0;
  const w = (2 * Math.PI) / d;
  const z = bounce >= 0 ? 1 - bounce : 1 / (1 + bounce);
  if (Math.abs(z - 1) < 1e-6) return 1 - Math.exp(-w * t) * (1 + w * t);
  if (z < 1) {
    const wd = w * Math.sqrt(1 - z * z);
    return 1 - Math.exp(-z * w * t) * (Math.cos(wd * t) + ((z * w) / wd) * Math.sin(wd * t));
  }
  const r = w * Math.sqrt(z * z - 1);
  const a = -z * w + r, c = -z * w - r;
  return 1 - (c * Math.exp(a * t) - a * Math.exp(c * t)) / (c - a);
}

/** The time a spring is within 0.1% of its end for good. */
export function settleTime(s: Spring | null): number {
  if (!s) return 0;
  let last = 0;
  const step = s[0] / 200;
  for (let t = 0; t < s[0] * 8; t += step) if (Math.abs(1 - springAt(s, t)) > 0.001) last = t;
  return last + step;
}

const springsOf = (p: Plan) => [p.springs.fade, p.springs.travel, p.springs.zoom, p.springs.tilt];

/** The longest settle of a plan's springs: when its animation is over. */
export function planSettle(p: Plan): number {
  return Math.max(...springsOf(p).map(settleTime));
}

/** How long the scrubber's 0 to 1 spans: the longest spring's (perceptual) duration. */
export function scrubSpan(p: Plan): number {
  return Math.max(0, ...springsOf(p).map((s) => s?.[0] ?? 0));
}

const mix = (a: number, b: number, x: number) => a + (b - a) * x;

/** The pose `t` seconds into a move from `from` to `to` on the plan's springs. The pivot is the
 *  tilted end's (the other is at rest, where the pivot does not show). */
export function poseAt(from: Pose, to: Pose, springs: Springs, t: number): Pose {
  const at = (s: Spring | null) => (s ? springAt(s, t) : t > 0 ? 1 : 0);
  const f = at(springs.fade), m = at(springs.travel), z = at(springs.zoom), r = at(springs.tilt);
  return {
    opacity: mix(from.opacity, to.opacity, f),
    dx: mix(from.dx, to.dx, m),
    dy: mix(from.dy, to.dy, m),
    scale: mix(from.scale, to.scale, z),
    rotx: mix(from.rotx, to.rotx, r),
    sy: mix(from.sy, to.sy, r),
    pivot: from.rotx !== 0 || from.sy !== 1 || from.scale !== 1 ? from.pivot : to.pivot,
  };
}

const pivotY = (p: Pose, h: number) => (p.pivot === "top" ? 0 : p.pivot === "bottom" ? h : h / 2);

/** The pose `t` seconds into a move of a plan. For the stretch reading, the vertical scale that
 *  puts the far edge (the bottom edge for a top pivot) where the tilt's spring says: the near
 *  edge moves with the travel and the zoom, the far edge on its own, slower or quicker, spring. */
export function movePose(pl: Plan, from: Pose, to: Pose, t: number, g: Geometry, perspective: number): Pose {
  const p = poseAt(from, to, pl.springs, t);
  if (!pl.stretch) return p;
  const far = p.pivot === "bottom" ? "top" : "bottom";
  const x = pl.springs.tilt ? springAt(pl.springs.tilt, t) : t > 0 ? 1 : 0;
  const want = mix(edges(from, g, perspective)[far].y, edges(to, g, perspective)[far].y, x);
  const y0 = far === "bottom" ? g.h : 0, oy = pivotY(p, g.h);
  const sy = (want + y0 - oy - p.dy) / ((y0 - oy) * p.scale);
  return { ...p, sy: Number.isFinite(sy) && sy > 0 ? sy : 1 };
}

/** The scrubber: the pose at `p` (0 to 1) of an opening or a closing. 0 and 1 are the ends. */
export function scrubPose(s: Settings, dir: Direction, g: Geometry, p: number): Pose {
  const pl = plan(s, dir, g);
  const rest = { ...REST, pivot: pl.hidden.pivot };
  const [from, to] = dir === "open" ? [pl.hidden, rest] : [rest, pl.hidden];
  if (p <= 0) return from;
  if (p >= 1) return to;
  return movePose(pl, from, to, p * scrubSpan(pl), g, s.perspective);
}

// ------------------------------------------------------------------ where the edges are

export interface Edge {
  /** Where the edge is drawn against its place at rest (points; + is down). */
  y: number;
  /** Its drawn width (points). */
  w: number;
}

/** Where the window's top and bottom edges are drawn in a pose, against their places at rest:
 *  the tilt projected as CSS's `perspective(d) rotateX(a)` about the pivot edge's middle (the
 *  vanishing point there) or the stretch, then the zoom about the same point, then the offset. */
export function edges(pose: Pose, g: Geometry, perspective: number): { top: Edge; bottom: Edge } {
  const a = (pose.rotx * Math.PI) / 180;
  const oy = pivotY(pose, g.h);
  const edge = (y0: number): Edge => {
    const y = y0 - oy; // from the pivot
    const z = y * Math.sin(a); // toward the viewer
    const k = perspective / (perspective - z);
    const yt = oy + y * Math.cos(a) * k * pose.sy; // after the tilt or the stretch
    const yz = oy + (yt - oy) * pose.scale + pose.dy; // after the zoom and offset
    return { y: yz - y0, w: g.w * k * pose.scale };
  };
  return { top: edge(0), bottom: edge(g.h) };
}
