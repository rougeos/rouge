// The dust (T223): the lock screen's background drawn by our own GPU code, not by shapes of the
// interface. Tens of thousands of grains in three dimensions drift on a slow wind and swirl in a
// smooth flow, seen through a camera with depth of field (a grain away from the focal plane is a
// larger, fainter disc with the same light), lit by a soft shaft of light, with a tone curve and
// a dither so the dark gradients do not band. The framework's `dust` scene (docs/scenes.md);
// where there is no GPU it is a still picture of itself.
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

interface DustBackgroundProps {
  readonly w: number;
  readonly h: number;
  /** `#rrggbb`. */
  readonly color: string;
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

export const DustBackground: FC<DustBackgroundProps> = props => {
  const { w, h, color, speed, density, isFrozen, time, focus = 1, brightness = 1 } = props;
  const channel = (i: number) => parseInt(color.slice(1 + 2 * i, 3 + 2 * i), 16) / 255;
  const params: Record<string, number> = { red: channel(0), green: channel(1), blue: channel(2), density: DENSITY[density], speed, focus, brightness };
  if (isFrozen || speed === 0) params.time = time ?? STILL;

  return (
    <Layout role="none" testID="lock-background" style={{ abs: [0, 0], w, h }}>
      <SceneView name="dust" params={params} />
    </Layout>
  );
};
