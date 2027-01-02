// A wallpaper that changes by fading (T372; owner, 2026-12-31: "we should animate a wallpaper
// change"): the new one fades in over the old on the motion of a change in place. The old ones stay
// whole underneath until the new one is all there. With reduced motion it is there at once.
import { useEffect, useState, type FC } from "react";
import { useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Backdrop } from "./backdrop.tsx";

//
// Types.
//

interface Layered {
  readonly picture: string | undefined;
  readonly count: number;
}

//
// Constants.
//

// Past the 200 ms of `motion-state`, with room for its spring to settle.
const SETTLED_MS = 400;

//
// Props.
//

export interface FadingWallpaperProps {
  /** Its path; none for the gradient. */
  readonly picture: string | undefined;
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Layer = tiwi.view`
  absolute
  top-0
  left-0

  ${{
    fades: `
      enter-fade
      motion-state
    `,
  }}
`;

//
// Component.
//

export const FadingWallpaper: FC<FadingWallpaperProps> = props => {
  const { picture, w, h } = props;
  const isMotionReduced = useIsMotionReduced();
  const [layers, setLayers] = useState<readonly Layered[]>([{ picture, count: 0 }]);
  const last = layers[layers.length - 1]!;
  if (last.picture !== picture) {
    setLayers([...layers, { picture, count: last.count + 1 }]);
  }

  useEffect(() => {
    if (layers.length === 1) {
      return undefined;
    }
    const timer = setTimeout(() => setLayers(all => all.slice(-1)), isMotionReduced ? 0 : SETTLED_MS);
    return () => clearTimeout(timer);
  }, [layers, isMotionReduced]);

  return layers.map(layer => (
    <Layer key={layer.count} role="none" $fades={layer.count > 0 && !isMotionReduced} style={{ w, h }}>
      <Backdrop picture={layer.picture} w={w} h={h} />
    </Layer>
  ));
};
