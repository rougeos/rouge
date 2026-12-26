// The window that opens and closes (T1116): the real Files app (apps/files), over invented folders.
import { memo, type FC } from "react";
import { Fakes } from "@rouge-kit/react";
import { WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../../../../apps/files/src/files.tsx";
import type { TintChrome } from "../materials/wallpaper-tint.ts";
import { DesktopBack } from "./desktopBack.tsx";
import { FILES_FAKES } from "./filesFakes.ts";
import { WIN } from "./layout.ts";
import { scenePaint, type SceneWallpaper } from "./scenePaint.ts";
import { useBackdropPicture } from "./useBackdropPicture.tsx";
import { WindowBackdrop } from "./windowBackdrop.tsx";

//
// Props.
//

interface FilesWindowProps {
  readonly wallpaper: SceneWallpaper;
  readonly chrome: TintChrome;
  readonly onClose: () => void;
}

//
// Style.
//

// Over the drawn close control, which the app leaves without an action: its own window has the
// compositor's.
const CloseArea = tiwi.view`
  absolute
  top-3
  start-3
  size-5
`;

//
// Component.
//

export const FilesWindow: FC<FilesWindowProps> = memo(props => {
  const { wallpaper, chrome, onClose } = props;
  const paint = scenePaint(wallpaper, chrome);
  const backdrop = useBackdropPicture(
    chrome === "material" ? `files on ${wallpaper}` : undefined,
    <DesktopBack wallpaper={wallpaper} chrome={chrome} isActive={false} testID="wa-backdrop" />,
    WIN,
  );
  return (
    // The picture is blurred and saturated already: the material adds its color alone.
    <WindowChromeContext.Provider value={{ material: backdrop ? { fill: paint.fill } : paint }}>
      {backdrop ? <WindowBackdrop picture={backdrop} /> : undefined}
      <Fakes fakes={FILES_FAKES}>
        <Files testID="wa-files" />
      </Fakes>
      <CloseArea role="none" testID="wa-files-close" onPress={onClose} />
    </WindowChromeContext.Provider>
  );
});
