// The "light bands" background (T205), in the manner of a game console's home screen that the
// owner named: wide, soft bands of light drifting slowly across a deep field of one color, two
// fine bright threads along them, and small particles rising and twinkling. Everything moves by the
// renderer's own loops (a slide back and forth, an opacity pulse), so the interface does no work
// per frame; nothing is blurred: a band's softness is a gradient across its thickness, which costs
// what a fill costs. It is decoration: hidden from assistive technology and it takes no press.
// `isFrozen` draws the same picture without motion (reduced motion, the screen asleep, a snapshot).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { noise, shade, tint } from "./palette.ts";

//
// Types.
//

export type BackgroundDensity = "low" | "medium" | "high";

interface Band {
  /** Its center's height, as a share of the screen's. */
  readonly y: number;
  /** Thickness, as a share of the screen's height. */
  readonly t: number;
  readonly angle: number;
  /** Brightness of its core (0 to 1). */
  readonly glow: number;
  /** The slide's period along it and across it, in seconds at speed 1. */
  readonly along: number;
  readonly across: number;
}

//
// Constants.
//

const BANDS: readonly Band[] = [
  { y: 0.62, t: 0.42, angle: -9, glow: 0.22, along: 38, across: 23 },
  { y: 0.7, t: 0.22, angle: -5, glow: 0.42, along: 29, across: 17 },
  { y: 0.55, t: 0.3, angle: -13, glow: 0.3, along: 46, across: 31 },
  { y: 0.78, t: 0.16, angle: -3, glow: 0.5, along: 33, across: 19 },
  { y: 0.48, t: 0.5, angle: -7, glow: 0.14, along: 52, across: 37 },
];

const BAND_COUNT: Record<BackgroundDensity, number> = { low: 3, medium: 4, high: 5 };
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

const Particle = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

//
// Component.
//

export const BandsBackground: FC<BandsBackgroundProps> = props => {
  const { w, h, color, speed, density, isFrozen } = props;
  const loop = (p: number, to: [number, number]) => (isFrozen ? {} : { loop: { k: "slide", p: p / speed, to } });
  const pulse = (p: number) => (isFrozen ? {} : { loop: { k: "pulse", p: p / speed } });
  const bandW = w * 2.2;

  return (
    <Layout role="none" focusable={false} testID="lock-background" style={{ abs: [0, 0], w, h, grad: { a: 180, s: [[0, shade(color, 0.9)], [0.55, shade(color, 0.72)], [1, shade(color, 0.86)]] } }}>
      {BANDS.slice(0, BAND_COUNT[density]).map((b, i) => {
        const bandH = b.t * h;
        const core = tint(color, 0.35, b.glow);
        const edge = shade(color, 0.2, b.glow * 0.45);
        return (
          <Layer key={i} role="none" style={{ abs: [-(bandW - w) / 2, b.y * h - bandH / 2], w: bandW, h: bandH, ...loop(b.along, [0.06 * (i % 2 === 0 ? 1 : -1), 0]) }}>
            <Layer role="none" style={{ abs: [0, 0], w: bandW, h: bandH, rot: b.angle, ...loop(b.across, [0, 0.28]), grad: { a: 180, s: [[0, shade(color, 0, 0)], [0.3, edge], [0.5, core], [0.7, edge], [1, shade(color, 0, 0)]] } }} />
          </Layer>
        );
      })}
      {[0, 1].map(i => (
        <Layer key={`thread-${i}`} role="none" style={{ abs: [-(bandW - w) / 2, (0.6 + i * 0.13) * h], w: bandW, h: 1.5, rot: -8 + i * 4, ...loop(41 + i * 13, [0.05 * (i === 0 ? -1 : 1), 6 + i * 4]), grad: { a: 90, s: [[0, tint(color, 0.8, 0)], [0.35, tint(color, 0.8, 0.55)], [0.55, tint(color, 0.9, 0.15)], [0.8, tint(color, 0.8, 0.45)], [1, tint(color, 0.8, 0)]] } }} />
      ))}
      {Array.from({ length: PARTICLE_COUNT[density] }, (_, i) => {
        const size = 1.5 + noise(i, 1) * 2.5;
        const rise = 60 + noise(i, 2) * 160;
        const sway = (noise(i, 3) - 0.5) * 80;
        return (
          <Layer key={`p-${i}`} role="none" style={{ abs: [noise(i, 4) * w, (0.25 + noise(i, 5) * 0.7) * h], w: size, h: size, ...loop(10 + noise(i, 6) * 18, [sway / size, -rise / size]) }}>
            <Particle role="none" style={{ w: size, h: size, opacity: 0.35 + noise(i, 7) * 0.5, ...pulse(2.5 + noise(i, 8) * 4) }} />
          </Layer>
        );
      })}
    </Layout>
  );
};
