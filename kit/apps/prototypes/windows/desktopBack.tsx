// What is behind the window that opens and closes (T1116): the wallpaper, and Messages, which has
// the focus while that window is closed and loses it when it opens.
import { memo, type FC } from "react";
import { WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { AREA_H } from "../dock/dock-geometry.ts";
import type { TintChrome } from "../materials/wallpaper-tint.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { Messages } from "../messages/messages.tsx";
import { BEHIND, DESK_W } from "./layout.ts";
import { scenePaint, sceneWallpaper, type SceneWallpaper } from "./scenePaint.ts";
import { useBackdropPicture } from "./useBackdropPicture.tsx";
import { WindowBackdrop } from "./windowBackdrop.tsx";

//
// Constants.
//

/** The conversation that is open: Jonah Becker's, as in the dock's round. */
const CONVERSATION = 4;

//
// Props.
//

interface DesktopBackProps {
  readonly wallpaper: SceneWallpaper;
  readonly chrome: TintChrome;
  readonly isActive: boolean;
  readonly testID: string;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
`;

//
// Component.
//

export const DesktopBack: FC<DesktopBackProps> = memo(props => {
  const { wallpaper, chrome, isActive, testID } = props;
  const paint = scenePaint(wallpaper, chrome);
  const field = <WallpaperField wallpaper={sceneWallpaper(wallpaper)} w={DESK_W} h={AREA_H} />;
  const backdrop = useBackdropPicture(chrome === "material" ? `messages on ${wallpaper}` : undefined, field, BEHIND);
  return (
    <>
      {field}
      <Place role="none" style={{ abs: [BEHIND.x, BEHIND.y], w: BEHIND.w, h: BEHIND.h }}>
        <WindowChromeContext.Provider value={{ material: backdrop ? { fill: paint.fill } : paint }}>
          {backdrop ? <WindowBackdrop picture={backdrop} /> : undefined}
          <Messages start={CONVERSATION} width={BEHIND.w} height={BEHIND.h} isActive={isActive} testID={testID} />
        </WindowChromeContext.Provider>
      </Place>
    </>
  );
});
