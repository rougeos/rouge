// Windows: maximizing and going back, to try (T2752). Pure: where the window is, and which of
// its pictures is drawn, at any time after a press. The page plays it, holds it and checks it.
//
// The frame goes on the standard Resize spring (motion-resize: 0.3 s, no bounce), with the
// compositor's own formula (desktop/compositor/src/spring.rs), so a turn back keeps the place and
// the speed. The new picture, which the app draws late, fades in on State (motion-state, 0.2 s).
// With reduced motion nothing travels: one fades into the other in 0.15 s, the fade of the
// compositor's windows (D254).

export type Way = "stretch" | "zoom" | "reveal" | "redraw" | "today";

export interface Rect { readonly x: number; readonly y: number; readonly w: number; readonly h: number }

export const DESK_W = 1120, DESK_H = 700, MENU_H = 28;
/** The dock's room, which a maximized window keeps out of. */
export const DOCK_H = 74;
export const SMALL: Rect = { x: 190, y: 92, w: 700, h: 450 };
export const BIG: Rect = { x: 0, y: MENU_H, w: DESK_W, h: DESK_H - MENU_H - DOCK_H };
/** A window's corner radius at rest; none maximized. */
export const RADIUS = 10;

export const RESIZE = 0.3, STATE = 0.2, REDUCED = 0.15;
/** "Turn back half way": the second press, when the frame is at about half of its way. */
export const HALF = 0.08;

export const WAYS: { readonly value: Way; readonly label: string }[] = [
  { value: "stretch", label: "A  Stretch" },
  { value: "zoom", label: "B  Zoom" },
  { value: "reveal", label: "C  Reveal" },
  { value: "redraw", label: "D  Redraw" },
  { value: "today", label: "Today" },
];

interface Moving { readonly x: number; readonly v: number }

// A spring with no bounce, `dt` later (spring.rs, `Spring::after`).
function after(from: Moving, to: number, period: number, dt: number): Moving {
  const rate = (2 * Math.PI) / period, left = from.x - to, push = from.v + rate * left, fades = Math.exp(-rate * dt);
  return { x: to + (left + push * dt) * fades, v: (from.v - rate * push * dt) * fades };
}

export interface Moment {
  /** How far the frame is from the size it started at (0) to the other (1). */
  readonly p: number;
  /** How much of the other size's picture is drawn over the start's. */
  readonly m: number;
  /** Whether the app has answered with the other size. */
  readonly hasAnswered: boolean;
  /** Where the last press was to: 1 the other size, 0 back to the start. */
  readonly to: number;
}

/** The window at `t` seconds. `presses`: when the person pressed, the first at 0; each turns the
 *  way. `late`: how long the app takes to draw the other size. The start's picture is held. */
export function at(t: number, presses: readonly number[], late: number, period = RESIZE, fade = STATE): Moment {
  const marks = [...new Set([...presses, late, t])].filter((x) => x <= t).sort((a, b) => a - b);
  let p: Moving = { x: 0, v: 0 }, m: Moving = { x: 0, v: 0 }, last = 0, to = 0;
  for (const mark of marks) {
    const dt = mark - last;
    if (dt > 0) {
      p = after(p, to, period, dt);
      // Until the other size's picture is here there is nothing to fade to.
      if (to === 0 || last >= late) m = after(m, to, fade, dt);
    }
    if (presses.includes(mark)) to = presses.filter((x) => x <= mark).length % 2;
    last = mark;
  }
  return { p: p.x, m: m.x, hasAnswered: t >= late, to };
}

/** After this many seconds nothing moves any more. */
export function settled(presses: readonly number[], late: number): number {
  return Math.max(...presses, late) + 0.5;
}

export function between(a: number, b: number, p: number): number {
  return a + (b - a) * p;
}

export function rectBetween(a: Rect, b: Rect, p: number): Rect {
  return { x: between(a.x, b.x, p), y: between(a.y, b.y, p), w: between(a.w, b.w, p), h: between(a.h, b.h, p) };
}

/** One picture of the window as it is drawn: the app's drawing at `w` by `h`, scaled by `sx` and
 *  `sy` about its top left, in the frame's own place. */
export interface Layer {
  readonly key: "small" | "big";
  readonly w: number;
  readonly h: number;
  readonly sx: number;
  readonly sy: number;
  readonly dx: number;
  readonly dy: number;
  readonly opacity: number;
}

export interface Frame { readonly rect: Rect; readonly radius: number; readonly opacity: number; readonly layers: readonly Layer[] }

export interface Shot {
  readonly way: Way;
  /** The first press maximizes; else it goes back. */
  readonly isMaximizing: boolean;
  readonly t: number;
  readonly presses: readonly number[];
  readonly late: number;
  readonly isReduced: boolean;
  /** The other size's picture takes over in one step as it comes, with no fade. */
  readonly isSwapped: boolean;
}

/** What is drawn: the frames, bottom to top (one, but two while reduced motion crosses them). */
export function draw(shot: Shot): readonly Frame[] {
  const { way, isMaximizing, t, presses, late, isReduced, isSwapped } = shot;
  const start = isMaximizing ? SMALL : BIG, other = isMaximizing ? BIG : SMALL;
  const startKey = isMaximizing ? "small" : "big", otherKey = isMaximizing ? "big" : "small";
  const radius = (p: number) => (isMaximizing ? between(RADIUS, 0, p) : between(0, RADIUS, p));
  const whole = (key: "small" | "big", r: Rect, opacity = 1): Layer => ({ key, w: r.w, h: r.h, sx: 1, sy: 1, dx: 0, dy: 0, opacity });

  if (isReduced) {
    const { m } = at(t, presses, late, RESIZE, REDUCED);
    const a = Math.min(1, Math.max(0, m));
    // The smaller of the two stays whole underneath and only the larger fades, over it, so that
    // nothing behind the window shows through on the way.
    const smaller: Frame = { rect: SMALL, radius: RADIUS, opacity: 1, layers: [whole("small", SMALL)] };
    const larger = isMaximizing ? a : 1 - a;
    const full: Frame = { rect: BIG, radius: 0, opacity: larger, layers: [whole("big", BIG)] };
    if (a <= 0) return isMaximizing ? [smaller] : [full];
    if (larger <= 0) return [smaller];
    return [smaller, full];
  }

  const moment = at(t, presses, late);
  const { p, m, to } = moment;

  if (way === "today") {
    // As the compositor does it now: at its new place at once, with whatever the app last drew.
    const target = to === 1 ? other : start;
    const held = to === 1 ? (moment.hasAnswered ? { key: otherKey, r: other } as const : { key: startKey, r: start } as const) : { key: startKey, r: start } as const;
    const w = to === 1 ? Math.min(held.r.w, target.w) : target.w, h = to === 1 ? Math.min(held.r.h, target.h) : target.h;
    return [{ rect: { x: target.x, y: target.y, w, h }, radius: radius(to), opacity: 1, layers: [whole(held.key, held.r)] }];
  }

  const rect = rectBetween(start, other, p);
  if (way === "redraw") {
    // The app is asked for each size on the way and draws it `late` later.
    const seen = rectBetween(start, other, at(Math.max(0, t - late), presses, late).p);
    return [{ rect, radius: radius(p), opacity: 1, layers: [{ key: "small", w: Math.round(seen.w), h: Math.round(seen.h), sx: 1, sy: 1, dx: 0, dy: 0, opacity: 1 }] }];
  }

  // The two held pictures. The start's is under, whole; the other fades in over it.
  const layer = (key: "small" | "big", r: Rect, opacity: number): Layer => {
    if (way === "reveal") return whole(key, r, opacity);
    if (way === "stretch") return { key, w: r.w, h: r.h, sx: rect.w / r.w, sy: rect.h / r.h, dx: 0, dy: 0, opacity };
    // Zoom: one scale both ways, so that nothing loses its shape; what is over is cut off.
    const s = Math.max(rect.w / r.w, rect.h / r.h);
    return { key, w: r.w, h: r.h, sx: s, sy: s, dx: 0, dy: 0, opacity };
  };
  const a = isSwapped ? (to === 1 && moment.hasAnswered ? 1 : 0) : Math.min(1, Math.max(0, m));
  return [{ rect, radius: radius(p), opacity: 1, layers: [...(a < 1 ? [layer(startKey, start, 1)] : []), ...(a > 0 ? [layer(otherKey, other, a)] : [])] }];
}
