// A person's own wallpaper (T310: "a different option will be for users to just show their
// wallpaper, or a blurred version of their wallpaper as background. In which case, choosing such
// user should change the background."). There are no photographs in the prototype: a poster of
// blocks of colour and fine lines stands in (materials/poster.tsx), its layout from the person's
// place in the list and washed with their color, so that each person's is told apart at a glance.
// The lock screen draws it sharp or blurred (radius 40, as the wallpapers before); the desktop
// behind draws the same one sharp.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Poster } from "../materials/poster.tsx";
import { USERS, type LockUser } from "./users.ts";

//
// Constants.
//

const BLUR_MARGIN = 80;

//
// Props.
//

interface PersonWallpaperProps {
  readonly user: LockUser;
  readonly w: number;
  readonly h: number;
  readonly isBlurred?: boolean;
}

//
// Style.
//

const Picture = tiwi.view`
  absolute
  overflow-hidden
`;

const Inner = tiwi.view`
  absolute
`;

const Wash = tiwi.view`
  absolute
  opacity-55
`;

//
// Component.
//

export const PersonWallpaper: FC<PersonWallpaperProps> = props => {
  const { user, w, h, isBlurred } = props;
  const seed = 3 + 5 * Math.max(0, USERS.findIndex(u => u.id === user.id));
  const m = isBlurred ? BLUR_MARGIN : 0;

  // Blurred, a larger copy lies under the picture and reaches past the screen, so that its edges do
  // not darken; the picture itself is the same one at the same place, sharp or blurred (a poster
  // lays its blocks out by its size: drawn larger, they stood elsewhere).
  return (
    <Picture role="none" testID={`wallpaper-${user.id}`} style={{ abs: [0, 0], w, h }}>
      <Inner role="none" style={{ abs: [-m, -m], w: w + 2 * m, h: h + 2 * m, ...(isBlurred ? { blur: 40 } : {}) }}>
        {isBlurred ? <Poster w={w + 2 * m} h={h + 2 * m} seed={seed} label="" /> : null}
        <Inner role="none" style={{ abs: [m, m], w, h }}>
          <Poster w={w} h={h} seed={seed} label="" />
        </Inner>
        <Wash role="none" style={{ abs: [0, 0], w: w + 2 * m, h: h + 2 * m, fill: user.color }} />
      </Inner>
    </Picture>
  );
};
