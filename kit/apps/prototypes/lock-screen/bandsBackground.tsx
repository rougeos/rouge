// The "light bands" background (T205), in the manner of a game console's home screen that the
// owner named: a deep field of one color, wide soft crests of light curving across it, fine bright
// threads along them, a few large out-of-focus glows that breathe, and small particles rising and
// twinkling. The curves are the tops of very large circles (the renderer has no free curves and no
// radial gradient): a crest is a circle a few screens wide filled with a gradient that is light at
// its top edge and clear a few hundred points below; a thread is such a circle's hairline edge; a
// glow is a circle's soft shadow. Everything moves by the renderer's own loops (a slide back and
// forth, an opacity pulse), so the interface does no work per frame. Decoration: hidden from
// assistive technology, it takes no press. `isFrozen` draws the same picture without motion
// (reduced motion, the screen asleep, a snapshot).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { noise, shade, tint } from "./palette.ts";

//
// Types.
//

export type BackgroundDensity = "low" | "medium" | "high";

/** A curve across the screen: the top of a circle. */
interface Curve {
  /** The circle's diameter, in screen widths. */
  readonly d: number;
  /** Where its top is: across, as a share of the width, and down, as a share of the height. */
  readonly x: number;
  readonly y: number;
  /** How bright (0 to 1). */
  readonly glow: number;
  /** The drift's period in seconds at speed 1, and its travel as a share of the circle. */
  readonly p: number;
  readonly travel: readonly [number, number];
}

//
// Constants.
//

const CRESTS: readonly Curve[] = [
  { d: 3.2, x: 0.3, y: 0.52, glow: 0.34, p: 41, travel: [0.03, 0.012] },
  { d: 2.6, x: 0.78, y: 0.64, glow: 0.42, p: 33, travel: [-0.035, 0.015] },
  { d: 4, x: 0.55, y: 0.74, glow: 0.3, p: 53, travel: [0.025, -0.01] },
  { d: 2.2, x: 0.1, y: 0.82, glow: 0.38, p: 29, travel: [-0.04, 0.012] },
];

const THREADS: readonly Curve[] = [
  { d: 3, x: 0.42, y: 0.56, glow: 0.5, p: 37, travel: [0.03, 0.01] },
  { d: 2.4, x: 0.7, y: 0.69, glow: 0.4, p: 47, travel: [-0.03, 0.012] },
  { d: 3.6, x: 0.2, y: 0.77, glow: 0.3, p: 59, travel: [0.02, -0.008] },
];

/** The glows: center (shares of the screen), size (share of the width), the breath's period. */
const GLOWS = [
  { x: 0.22, y: 0.62, d: 0.16, p: 11, drift: 31 },
  { x: 0.74, y: 0.48, d: 0.12, p: 14, drift: 43 },
  { x: 0.52, y: 0.8, d: 0.2, p: 9, drift: 37 },
];

const CREST_COUNT: Record<BackgroundDensity, number> = { low: 2, medium: 3, high: 4 };
const PARTICLE_COUNT: Record<BackgroundDensity, number> = { low: 24, medium: 60, high: 140 };

//
// Props.
//

interface BandsBackgroundProps {
  readonly w: number;
  readonly h: number;
  /** The one color the field and its light are drawn from. */
  readonly color: string;
  /** Periods are divided by it: 0.5 is twice as slow. */
  readonly speed: number;
  readonly density: BackgroundDensity;
  readonly isFrozen?: boolean;
  /** Without the glows: the crests, threads and particles alone (what the glows' soft shadows
   *  cost is measured in kit/design/lock-screen.md). */
  readonly isLean?: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
  overflow-hidden
`;

const Layer = tiwi.view`
  absolute
`;

const Round = tiwi.view`
  absolute
  rounded-full
`;

const Particle = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

//
// Component.
//

export const BandsBackground: FC<BandsBackgroundProps> = props => {
  const { w, h, color, speed, density, isFrozen, isLean } = props;
  const slide = (p: number, to: readonly [number, number]) => (isFrozen ? {} : { loop: { k: "slide", p: p / speed, to } });
  const pulse = (p: number) => (isFrozen ? {} : { loop: { k: "pulse", p: p / speed } });
  const clear = shade(color, 0, 0);
  const at = (c: Curve) => {
    const d = c.d * w;
    return { abs: [c.x * w - d / 2, c.y * h], w: d, h: d };
  };

  return (
    <Layout role="none" focusable={false} testID="lock-background" style={{ abs: [0, 0], w, h, grad: { a: 180, s: [[0, shade(color, 0.9)], [0.6, shade(color, 0.74)], [1, shade(color, 0.88)]] } }}>
      {(isLean ? [] : GLOWS).map((g, i) => {
        const d = g.d * w;
        return (
          <Layer key={`g-${i}`} role="none" style={{ abs: [g.x * w - d / 2, g.y * h - d / 2], w: d, h: d, ...slide(g.drift, [0.4 * (i % 2 === 0 ? 1 : -1), 0.15]) }}>
            <Round role="none" style={{ abs: [0, 0], w: d, h: d, fill: tint(color, 0.3, 0.1), shadow: [[0, 0, d, d * 0.2, tint(color, 0.2, 0.22)]], ...pulse(g.p) }} />
          </Layer>
        );
      })}
      {CRESTS.slice(0, CREST_COUNT[density]).map((c, i) => {
        const d = c.d * w;
        const band = 320 / d;
        return (
          <Layer key={`c-${i}`} role="none" style={{ ...at(c), ...slide(c.p, c.travel) }}>
            <Round role="none" style={{ abs: [0, 0], w: d, h: d, grad: { a: 180, s: [[0, tint(color, 0.45, c.glow)], [band * 0.25, tint(color, 0.1, c.glow * 0.55)], [band, clear], [1, clear]] } }} />
          </Layer>
        );
      })}
      {THREADS.map((c, i) => (
        <Layer key={`t-${i}`} role="none" style={{ ...at(c), ...slide(c.p, c.travel) }}>
          <Round role="none" style={{ abs: [0, 0], w: c.d * w, h: c.d * w, bw: 1.25, bc: tint(color, 0.8, c.glow) }} />
        </Layer>
      ))}
      {Array.from({ length: PARTICLE_COUNT[density] }, (_, i) => {
        const size = 1.5 + noise(i, 1) * 2.5;
        const rise = 60 + noise(i, 2) * 160;
        const sway = (noise(i, 3) - 0.5) * 80;
        return (
          <Layer key={`p-${i}`} role="none" style={{ abs: [noise(i, 4) * w, (0.2 + noise(i, 5) * 0.75) * h], w: size, h: size, ...slide(10 + noise(i, 6) * 18, [sway / size, -rise / size]) }}>
            <Particle role="none" style={{ w: size, h: size, opacity: 0.35 + noise(i, 7) * 0.5, ...pulse(2.5 + noise(i, 8) * 4) }} />
          </Layer>
        );
      })}
    </Layout>
  );
};
