// A window on its way as one picture (T1941): straight, curved or in place. Its start edge and width are
// on one spring and its top edge and height on another, both on the renderer's clock; where the two take
// different times, the path bends and the window gets narrow before it gets low. A film goes on over the
// picture, which holds one moment of it; it is there before the window leaves, or it would start at the
// size the window ends at.
import { useEffect, useMemo, type FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Movie } from "./movie.tsx";
import { UNSEEN, type Rect, type Springs } from "./ways.ts";
import { MARGIN, release, wholeLook, type WindowPicture } from "./window-pictures.tsx";
import { FILM } from "./windowInside.tsx";

//
// Constants.
//

/** In place: how small it gets, as the standard motion's Appear (docs/motion.md). */
const FADED_SCALE = 0.96;

//
// Props.
//

interface MovingWindowProps {
  readonly picture: WindowPicture;
  /** The window's size on the desktop, which the picture was made at. */
  readonly size: readonly [number, number];
  /** Where it goes. */
  readonly place: Rect;
  /** Undefined: it is not on its way, and is there at once. */
  readonly springs: Springs | undefined;
  readonly hasFilm: boolean;
  readonly isShown: boolean;
  /** In place: it fades and shrinks a little where it stands. */
  readonly isFaded: boolean;
  readonly testID: string;
}

//
// Style.
//

// There or not, in one frame: on the springs of what is in it, it would fade as it leaves.
const Layer = tiwi.view`
  absolute
  inset-0
`;

const Across = tiwi.view`
  absolute
  top-0
`;

const Down = tiwi.view`
  absolute
  start-0
  w-full
`;

const Fade = tiwi.view`
  absolute
  inset-0
`;

const Light = tiwi(Image)`
  absolute
  inset-0
  dark:opacity-0
`;

const Dark = tiwi(Image)`
  absolute
  inset-0
  opacity-0
  dark:opacity-100
`;

const Film = tiwi.view`
  absolute
`;

//
// Component.
//

export const MovingWindow: FC<MovingWindowProps> = props => {
  const { picture, size, place, springs, hasFilm, isShown, isFaded, testID } = props;
  const look = useMemo(() => wholeLook(picture), [picture]);
  useEffect(() => () => release([look]), [look]);
  // The picture has room for the shadow around the window, which shrinks with it.
  const [w, h] = size;
  const sx = place.w / w, sy = place.h / h;
  const wide = w + 2 * MARGIN, high = h + 2 * MARGIN;
  const share = (x: number) => `${(x * 100).toFixed(3)}%`;
  return (
    <Layer role="none" aria-hidden style={{ opacity: isShown ? 1 : UNSEEN }}>
      <Across role="none" spring={springs ? [springs.across, 0] : undefined} style={{ abs: [place.x - MARGIN * sx, 0], w: wide * sx, h: 0 }}>
        <Down role="none" spring={springs ? [springs.down, 0] : undefined} style={{ abs: [0, place.y - MARGIN * sy], h: high * sy }}>
          <Fade role="none" testID={testID} spring={springs ? [springs.down, 0] : undefined} style={{ opacity: isFaded ? 0 : 1, scale: isFaded ? FADED_SCALE : 1 }}>
            <Light source={{ pixels: look.light }} fit="fill" isDecorative />
            <Dark source={{ pixels: look.dark }} fit="fill" isDecorative />
            {hasFilm ? (
              <Film role="none" style={{ abs: [share(MARGIN / wide), share((MARGIN + FILM.top) / high)], w: share(w / wide), h: share((h - FILM.top - FILM.bottom) / high) }}><Movie /></Film>
            ) : undefined}
          </Fade>
        </Down>
      </Across>
    </Layer>
  );
};
