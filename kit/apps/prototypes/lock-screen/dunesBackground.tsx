// The "dunes" background (T205), ours: a dusk sky of one color over four ridges of hills, each a
// very large ellipse shaded top to bottom, that drift sideways at different speeds (the nearer, the
// faster: depth by parallax), a low glow that rises and sinks over a minute, and stars that
// twinkle. Calmer than the light bands: the only motion in the upper half, where the clock is, is
// the stars' opacity. Every motion is a renderer loop and nothing is blurred: the glow is a few
// discs of low opacity stacked, not a blur. Hidden from assistive technology, takes no press;
// `isFrozen` draws the same picture without motion.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { noise, shade, tint } from "./palette.ts";
import type { BackgroundDensity } from "./bandsBackground.tsx";

//
// Types.
//

interface Ridge {
  /** Its crest's height, as a share of the screen's. */
  readonly top: number;
  /** How dark, toward black (0 to 1). */
  readonly dark: number;
  /** Where its crest sits across the screen, as a share of the screen's width. */
  readonly x: number;
  /** The slide's period in seconds at speed 1, and its travel as a share of its own width. */
  readonly p: number;
  readonly travel: number;
}

//
// Constants.
//

const RIDGES: readonly Ridge[] = [
  { top: 0.6, dark: 0.66, x: 0.3, p: 96, travel: 0.02 },
  { top: 0.67, dark: 0.74, x: 0.75, p: 74, travel: 0.03 },
  { top: 0.75, dark: 0.82, x: 0.15, p: 58, travel: 0.04 },
  { top: 0.85, dark: 0.9, x: 0.6, p: 44, travel: 0.05 },
];

const STAR_COUNT: Record<BackgroundDensity, number> = { low: 20, medium: 50, high: 110 };

/** The glow's discs: diameter as a share of the screen's width, and opacity. */
const GLOW = [
  { d: 0.62, a: 0.05 },
  { d: 0.44, a: 0.06 },
  { d: 0.3, a: 0.08 },
  { d: 0.18, a: 0.12 },
];

//
// Props.
//

interface DunesBackgroundProps {
  readonly w: number;
  readonly h: number;
  readonly color: string;
  readonly speed: number;
  readonly density: BackgroundDensity;
  readonly isFrozen?: boolean;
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

const Disc = tiwi.view`
  absolute
  rounded-full
`;

const Star = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

//
// Component.
//

export const DunesBackground: FC<DunesBackgroundProps> = props => {
  const { w, h, color, speed, density, isFrozen } = props;
  const slide = (p: number, to: [number, number]) => (isFrozen ? {} : { loop: { k: "slide", p: p / speed, to } });
  const pulse = (p: number) => (isFrozen ? {} : { loop: { k: "pulse", p: p / speed } });
  const glowBox = GLOW[0]!.d * w;
  const ridgeW = w * 2.4;
  const ridgeH = h * 1.4;

  return (
    <Layout role="none" focusable={false} testID="lock-background" style={{ abs: [0, 0], w, h, grad: { a: 180, s: [[0, shade(color, 0.92)], [0.45, shade(color, 0.78)], [0.7, shade(color, 0.55)], [1, shade(color, 0.85)]] } }}>
      {Array.from({ length: STAR_COUNT[density] }, (_, i) => {
        const size = 1 + noise(i, 11) * 1.8;
        return <Star key={`s-${i}`} role="none" style={{ abs: [noise(i, 12) * w, noise(i, 13) * 0.55 * h], w: size, h: size, opacity: 0.3 + noise(i, 14) * 0.6, ...pulse(3 + noise(i, 15) * 6) }} />;
      })}
      <Layer role="none" style={{ abs: [w * 0.62 - glowBox / 2, h * 0.62 - glowBox / 2], w: glowBox, h: glowBox, ...slide(60, [0, 0.08]) }}>
        {GLOW.map(g => {
          const d = g.d * w;
          return <Disc key={g.d} role="none" style={{ abs: [(glowBox - d) / 2, (glowBox - d) / 2], w: d, h: d, fill: tint(color, 0.55, g.a) }} />;
        })}
      </Layer>
      {RIDGES.map((r, i) => (
        <Layer key={`r-${i}`} role="none" style={{ abs: [r.x * w - ridgeW / 2, r.top * h], w: ridgeW, h: ridgeH, ...slide(r.p, [r.travel * (i % 2 === 0 ? 1 : -1), 0]) }}>
          <Disc role="none" style={{ abs: [0, 0], w: ridgeW, h: ridgeH, grad: { a: 180, s: [[0, shade(color, r.dark - 0.18)], [0.12, shade(color, r.dark)], [0.4, shade(color, Math.min(0.97, r.dark + 0.06))]] } }} />
        </Layer>
      ))}
    </Layout>
  );
};
