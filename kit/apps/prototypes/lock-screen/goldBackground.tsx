// The gold (T232): a second background drawn by our own GPU code, beside the dust. Flakes of gold
// in depth tumble as they drift in a river across the middle of the screen; each flares as one of
// its faces turns to the light, and the brightest bloom. A fan of rays from beyond the upper left
// wanders in angle and strength and shimmers down its length. Warm cream-gold light on a deep
// warm ground. The framework's `gold` scene (docs/scenes.md); where there is no GPU it is a still
// picture of itself.
// Hidden from assistive technology; takes no press.
import type { FC } from "react";
import { SceneView } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { BackgroundDensity } from "./bandsBackground.tsx";

//
// Constants.
//

const DENSITY: Record<BackgroundDensity, number> = { low: 0.15, medium: 0.5, high: 1 };

/** The moment a frozen picture shows, in seconds of the scene's own time. */
const STILL = 40;

//
// Props.
//

interface GoldBackgroundProps {
  readonly w: number;
  readonly h: number;
  /** 1 is the designed pace; 0 is still. */
  readonly speed: number;
  readonly density: BackgroundDensity;
  /** Drawn still, at `time` or a chosen moment. */
  readonly isFrozen?: boolean;
  /** With `isFrozen`, the moment shown, in seconds. */
  readonly time?: number;
  /** Depth of field: 0 is all in focus, 1 the designed blur, 2 twice it. */
  readonly focus?: number;
  readonly brightness?: number;
  /** The rays' strength: 0 none, 1 designed. */
  readonly rays?: number;
  /** How much the flakes flare: 0 none (matte), 1 designed. */
  readonly shine?: number;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

//
// Component.
//

export const GoldBackground: FC<GoldBackgroundProps> = props => {
  const { w, h, speed, density, isFrozen, time, focus = 1, brightness = 1, rays = 1, shine = 1 } = props;
  const params: Record<string, number> = { density: DENSITY[density], speed, focus, brightness, rays, shine };
  if (isFrozen || speed === 0) params.time = time ?? STILL;

  return (
    <Layout role="none" testID="lock-background" style={{ abs: [0, 0], w, h }}>
      <SceneView name="gold" params={params} />
    </Layout>
  );
};
