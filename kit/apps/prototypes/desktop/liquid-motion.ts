// The motion of the overlay that comes out of the black menu bar (T226; liquidOverlay.tsx): its
// numbers, the box the framework's `liquid` scene is drawn in, and the scene's numbers. The motion
// itself (the way out and back, the neck and its break) is worked out by the scene from the time
// alone (docs/scenes.md, `liquid`), which also moves the pill, an ordinary element holding the
// content, through a shared value; these are what the prototype hands it and when the content
// shows.

/** The numbers of the motion and the pill (points and seconds). */
export interface LiquidMotion {
  /** The emergence, from inside the bar to at rest. */
  readonly duration: number;
  /** The way back, from at rest to gone. */
  readonly backDuration: number;
  /** When the neck breaks, as a share of the emergence. */
  readonly separate: number;
  /** How far the pill is carried past its place by the neck before it breaks. */
  readonly stretch: number;
  /** How widely the neck flares into the bar and the pill: its smoothing radius, beyond the 6 pt fillet. */
  readonly neck: number;
  /** The pill's top below the bar, at rest. */
  readonly gap: number;
  readonly width: number;
  readonly height: number;
  /** When the content starts to fade in, as a share of the emergence (the pill is still leaving
   *  the bar; the content is clipped by its shape). */
  readonly contentAt: number;
}

/** The menu bar's height (the desktop's, T133). */
export const LIQUID_BAR = 28;

/** The designed motion: the pill of T194's candidate A (232 by 44), 8 pt under the bar. The owner
 *  asked on 2026-12-21 for a faster motion with less bounce and a smooth end: 0.4 s out on a
 *  quartic ease-out with no stretch, 0.32 s back; the content from 15% of the way out. */
export const LIQUID_MOTION: LiquidMotion = {
  duration: 0.4,
  backDuration: 0.32,
  separate: 0.6,
  stretch: 0,
  neck: 10,
  gap: 8,
  width: 232,
  height: 44,
  contentAt: 0.15,
};

/** How long the content takes to fade, in and out (the way back is timed so that it is gone
 *  before the pill reaches the bar: liquid.rs). */
export const LIQUID_FADE_S = 0.1;

/** The box the scene is drawn in, from the top of a screen `screenWidth` wide: centered, as tall
 *  as the bar, the pill at its lowest (carried past its place) and a margin. */
export function liquidBox(m: LiquidMotion, screenWidth: number) {
  const w = m.width + 48;
  const lowest = m.gap + m.stretch;
  return { x: (screenWidth - w) / 2, w, h: Math.ceil(LIQUID_BAR + lowest + m.height + 12) };
}

/** The scene's numbers: shown or going back, and, to hold a moment, the share of that motion. */
export function liquidParams(m: LiquidMotion, isShown: boolean, at: number | undefined): Record<string, number> {
  const p: Record<string, number> = {
    bar: LIQUID_BAR,
    width: m.width,
    height: m.height,
    gap: m.gap,
    neck: m.neck,
    stretch: m.stretch,
    duration: m.duration,
    separate: m.separate,
    backDuration: m.backDuration,
    shown: isShown ? 1 : 0,
  };
  if (at !== undefined) p.at = at;
  return p;
}

/** The content's opacity at a held moment: none until `contentAt`, then fading in while the pill
 *  leaves the bar; on the way back, fading out from the start, as the pill rises. */
export function liquidContentOpacity(m: LiquidMotion, at: number, isReturning: boolean) {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  return isReturning ? 1 - clamp((at * m.backDuration) / LIQUID_FADE_S) : clamp(((at - m.contentAt) * m.duration) / LIQUID_FADE_S);
}
