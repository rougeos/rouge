// A wallpaper that changes by fading (T372; owner, 2026-12-31: "we should animate a wallpaper
// change"): the new picture fades in over the old on the motion of a change in place, the one the
// lock screen's blur has. The old ones stay whole underneath until the new one is all there, so that
// choices made quickly pile up and end on the last with nothing jumping. With reduced motion the new
// picture is there at once.
import { useEffect, useState, type FC } from "react";
import { useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WallpaperArt } from "./wallpaperArt.tsx";

//
// Types.
//

interface Picture {
  readonly id: string;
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

interface FadingWallpaperProps {
  readonly id: string;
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
  const { id, w, h } = props;
  const isMotionReduced = useIsMotionReduced();
  const [pictures, setPictures] = useState<readonly Picture[]>([{ id, count: 0 }]);
  const last = pictures[pictures.length - 1]!;
  if (last.id !== id) {
    setPictures([...pictures, { id, count: last.count + 1 }]);
  }

  useEffect(() => {
    if (pictures.length === 1) {
      return undefined;
    }
    const timer = setTimeout(() => setPictures((all) => all.slice(-1)), isMotionReduced ? 0 : SETTLED_MS);
    return () => clearTimeout(timer);
  }, [pictures, isMotionReduced]);

  return pictures.map((p) => (
    <Layer key={p.count} role="none" $fades={p.count > 0 && !isMotionReduced} style={{ w, h }}>
      <WallpaperArt id={p.id} w={w} h={h} />
    </Layer>
  ));
};
