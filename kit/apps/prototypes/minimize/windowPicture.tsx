// A window of this page drawn from its picture (T1941), as large as the box it is in: what shows through
// it, cut to its shape, then the window with its shadow, and its film, which goes on.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AREA_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { Movie } from "./movie.tsx";
import type { Rect } from "./way.ts";
import { MARGIN, type Ground, type WindowLook } from "./window-looks.tsx";
import { FILM } from "./windowInside.tsx";

//
// Props.
//

interface WindowPictureProps {
  readonly look: WindowLook;
  readonly ground: Ground;
  /** The window's place on the desktop: what is behind it there shows through it, also on its way. */
  readonly place: Rect;
  readonly hasFilm: boolean;
  /** Its film goes on. One in a window that is not seen stands still, and is there all the same. */
  readonly isPlaying: boolean;
}

//
// Style.
//

const Shape = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-window
  corner-continuous
`;

const Behind = tiwi(Image)`
  absolute
`;

const Light = tiwi(Image)`
  absolute
  dark:opacity-0
`;

const Dark = tiwi(Image)`
  absolute
  opacity-0
  dark:opacity-100
`;

const Film = tiwi.view`
  absolute
`;

//
// Component.
//

/** Shares of the box, so that everything in it follows its size. */
const share = (x: number) => `${(x * 100).toFixed(3)}%`;

export const WindowPicture: FC<WindowPictureProps> = props => {
  const { look, ground, place, hasFilm, isPlaying } = props;
  const { x, y, w, h } = place;
  const whole = { abs: [share(-MARGIN / w), share(-MARGIN / h)] as [string, string], w: share(1 + (2 * MARGIN) / w), h: share(1 + (2 * MARGIN) / h) };
  return (
    <>
      <Shape role="none">
        <Behind source={{ pixels: ground.behind }} fit="fill" isDecorative style={{ abs: [share(-x / w), share(-y / h)], w: share(SCREEN_W / w), h: share(AREA_H / h) }} />
      </Shape>
      <Light source={{ pixels: look.whole.light }} fit="fill" isDecorative style={whole} />
      <Dark source={{ pixels: look.whole.dark }} fit="fill" isDecorative style={whole} />
      {hasFilm ? <Film role="none" style={{ abs: [0, share(FILM.top / h)], w: share(1), h: share((h - FILM.top - FILM.bottom) / h) }}><Movie isPlaying={isPlaying} /></Film> : undefined}
    </>
  );
};
