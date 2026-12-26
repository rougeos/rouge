// What is behind a window of the scene, at the window's place at rest, cut to the window (T1116).
// The compositor will move a window as one picture, put together at rest with the blur of what is
// behind it, then turned, scaled and faded as a whole
// (desktop/compositor/docs/proposals/window-motion.md, section 5). Here that picture is this and the
// window over it.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { BackdropPicture } from "./useBackdropPicture.tsx";

//
// Props.
//

interface WindowBackdropProps {
  readonly picture: BackdropPicture;
}

//
// Style.
//

const Cut = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-window
  corner-continuous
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

//
// Component.
//

export const WindowBackdrop: FC<WindowBackdropProps> = props => {
  const { picture } = props;
  return (
    <Cut role="none" aria-hidden>
      <Light source={{ pixels: picture.light }} fit="fill" isDecorative />
      <Dark source={{ pixels: picture.dark }} fit="fill" isDecorative />
    </Cut>
  );
};
