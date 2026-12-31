// The desktop crops at the center. An explicit gradient and the area behind a transparent
// picture use the same colors as the compositor (desktop/compositor/src/wallpaper.rs).
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SetupWallpaperProps {
  readonly picture: string | undefined;
}

//
// Style.
//

const Gradient = tiwi.view`
  absolute
  inset-0
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Picture = tiwi(Image)`
  size-full
`;

//
// Component.
//

export const SetupWallpaper: FC<SetupWallpaperProps> = props => {
  const { picture } = props;
  return (
    <Gradient role="none">
      {picture ? <Picture source={{ path: picture }} fit="cover" isDecorative /> : undefined}
    </Gradient>
  );
};
