// The motion of the overlay that comes out of the black menu bar (T226; liquidOverlay.tsx): its
// numbers, the box the framework's `liquid` scene is drawn in, and the scene's numbers. The motion
// itself (the neck, its break, the springs) is drawn by the scene from the time alone
// (docs/scenes.md, `liquid`); these are what the prototype hands it and when the content shows.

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
  /** How wide the neck is: the smoothing radius at the middle, beyond the edges' own fillet. */
  readonly neck: number;
  /** The pill's top below the bar, at rest. */
  readonly gap: number;
  readonly width: number;
  readonly height: number;
}

/** The menu bar's height (the desktop's, T133). */
export const LIQUID_BAR = 28;

/** The fillet where the pill's ends meet the bar's edge (the scene's own, liquid.rs). */
const FILLET = 6;

/** The designed motion: the pill of T194's candidate A (232 by 44), 8 pt under the bar. */
export const LIQUID_MOTION: LiquidMotion = {
  duration: 0.72,
  backDuration: 0.5,
  separate: 0.45,
  stretch: 8,
  neck: 10,
  gap: 8,
  width: 232,
  height: 44,
};

/** How long the content takes to fade, in and out (the way back waits for it: liquid.rs). */
export const LIQUID_FADE_S = 0.1;

/** The box the scene is drawn in, from the top of a screen `screenWidth` wide: centered, as tall
 *  as the bar, the pill at its lowest (carried past its place and stretched) and a margin. */
export function liquidBox(m: LiquidMotion, screenWidth: number) {
  const w = m.width + 48;
  const lowest = Math.max(m.gap, (FILLET + m.neck) / 2 + m.stretch);
  return { x: (screenWidth - w) / 2, w, h: Math.ceil(LIQUID_BAR + lowest + m.height * 1.1 + 12) };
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

/** The content's opacity at a held moment: none until the neck breaks, then fading in; on the way
 *  back, fading out before the pill moves. */
export function liquidContentOpacity(m: LiquidMotion, at: number, isReturning: boolean) {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  return isReturning ? 1 - clamp((at * m.backDuration) / LIQUID_FADE_S) : clamp((at - m.separate) * m.duration / LIQUID_FADE_S);
}
