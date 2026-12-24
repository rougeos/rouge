// What is behind the window that opens and closes, at the window's place at rest (T1116): the desktop
// once more, cut to the window. The compositor will move a window as one picture, put together at rest
// with the blur of what is behind it, then turned, scaled and faded as a whole
// (desktop/compositor/docs/proposals/window-motion.md, section 5). Here that picture is this and the
// window over it.
//
// The blur is made here, on more than the window's own part of the desktop, and then cut: a window that
// fades or tilts is drawn apart from the desktop, where its material's own blur would take in the
// nothing past its edges.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { TintChrome } from "../materials/wallpaper-tint.ts";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { DesktopBack } from "./desktopBack.tsx";
import { WIN } from "./layout.ts";
import type { SceneWallpaper } from "./scenePaint.ts";

//
// Constants.
//

/** How far past the window the blur reads: three times its radius. */
const REACH = 3 * MATERIAL_RECIPE.radius;

//
// Props.
//

interface WindowBackdropProps {
  readonly wallpaper: SceneWallpaper;
  readonly chrome: TintChrome;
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

const Blurred = tiwi.view`
  absolute
  overflow-hidden
`;

const Desktop = tiwi.view`
  absolute
`;

//
// Component.
//

export const WindowBackdrop: FC<WindowBackdropProps> = props => {
  const { wallpaper, chrome } = props;
  return (
    <Cut role="none" aria-hidden>
      <Blurred role="none" style={{ abs: [-REACH, -REACH], w: WIN.w + 2 * REACH, h: WIN.h + 2 * REACH, blur: MATERIAL_RECIPE.radius }}>
        <Desktop role="none" style={{ abs: [REACH - WIN.x, REACH - WIN.y] }}>
          <DesktopBack wallpaper={wallpaper} chrome={chrome} isActive={false} testID="wa-backdrop" />
        </Desktop>
      </Blurred>
    </Cut>
  );
};
