// The "dunes" background (T205), ours: a dusk sky of one color over four ridges of hills, each the
// top of a circle a few screens wide shaded top to bottom (the renderer has no free curves), that
// drift sideways at different speeds (the nearer, the faster: depth by parallax), a low moon with a
// soft halo that rises and sinks over a minute, and stars that twinkle. Calmer than the light bands: the only
// motion in the upper half, where the clock is, is the stars' opacity. Every motion is a renderer
// loop; the halo is the moon's soft shadow. Hidden from assistive technology, takes no press;
// `isFrozen` draws the same picture without motion.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { noise, shade, tint } from "./palette.ts";
import type { BackgroundDensity } from "./bandsBackground.tsx";

//
// Types.
//

interface Ridge {
  /** The circle's diameter, in screen widths. */
  readonly d: number;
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
  { d: 4, top: 0.6, dark: 0.66, x: 0.3, p: 96, travel: 0.015 },
  { d: 3, top: 0.67, dark: 0.74, x: 0.8, p: 74, travel: 0.02 },
  { d: 2.4, top: 0.76, dark: 0.82, x: 0.12, p: 58, travel: 0.03 },
  { d: 3.4, top: 0.86, dark: 0.9, x: 0.6, p: 44, travel: 0.035 },
];

const STAR_COUNT: Record<BackgroundDensity, number> = { low: 20, medium: 50, high: 110 };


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

const Round = tiwi.view`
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
  const glow = w * 0.14;

  return (
    <Layout role="none" focusable={false} testID="lock-background" style={{ abs: [0, 0], w, h, grad: { a: 180, s: [[0, shade(color, 0.92)], [0.45, shade(color, 0.78)], [0.7, shade(color, 0.55)], [1, shade(color, 0.85)]] } }}>
      {Array.from({ length: STAR_COUNT[density] }, (_, i) => {
        const size = 1 + noise(i, 11) * 1.8;
        return <Star key={`s-${i}`} role="none" style={{ abs: [noise(i, 12) * w, noise(i, 13) * 0.55 * h], w: size, h: size, opacity: 0.3 + noise(i, 14) * 0.6, ...pulse(3 + noise(i, 15) * 6) }} />;
      })}
      <Layer role="none" style={{ abs: [w * 0.64 - glow / 2, h * 0.6 - glow / 2], w: glow, h: glow, ...slide(60, [0, 0.4]) }}>
        <Round role="none" style={{ abs: [0, 0], w: glow, h: glow, fill: tint(color, 0.6, 0.35), shadow: [[0, 0, glow * 1.6, glow * 0.3, tint(color, 0.4, 0.3)]] }} />
      </Layer>
      {RIDGES.map((r, i) => {
        const d = r.d * w;
        return (
          <Layer key={`r-${i}`} role="none" style={{ abs: [r.x * w - d / 2, r.top * h], w: d, h: d, ...slide(r.p, [r.travel * (i % 2 === 0 ? 1 : -1), 0]) }}>
            <Round role="none" style={{ abs: [0, 0], w: d, h: d, grad: { a: 180, s: [[0, shade(color, r.dark - 0.2)], [120 / d, shade(color, r.dark)], [1, shade(color, Math.min(0.97, r.dark + 0.06))]] } }} />
          </Layer>
        );
      })}
    </Layout>
  );
};
