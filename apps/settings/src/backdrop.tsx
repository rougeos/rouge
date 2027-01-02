// What is behind everything, in a small picture of it: a picture, or the desktop's gradient.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export interface BackdropProps {
  /** Its path; none for the gradient. */
  readonly picture: string | undefined;
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

// The compositor's colors (desktop/compositor/src/wallpaper.rs).
const Gradient = tiwi.view`
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

//
// Component.
//

export const Backdrop: FC<BackdropProps> = props => {
  const { picture, w, h } = props;

  return picture === undefined
    ? <Gradient role="none" style={{ w, h }} />
    : <Image source={{ path: picture }} fit="cover" isDecorative style={{ w, h }} />;
};
