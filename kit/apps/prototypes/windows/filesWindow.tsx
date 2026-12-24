// The window that opens and closes (T1116): the real Files app (apps/files), over invented folders.
import { memo, type FC } from "react";
import { Fakes } from "@rouge-kit/react";
import { WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../../../../apps/files/src/files.tsx";
import type { TintChrome } from "../materials/wallpaper-tint.ts";
import { FILES_FAKES } from "./filesFakes.ts";
import { scenePaint, type SceneWallpaper } from "./scenePaint.ts";
import { WindowBackdrop } from "./windowBackdrop.tsx";

//
// Constants.
//

/** The least blur, in points: a material saturates what is behind it only as part of a blur. */
const SATURATE_ONLY = 0.5;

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
  const isTranslucent = chrome === "material";
  return (
    // The backdrop is blurred already: the material adds its color and its saturation.
    <WindowChromeContext.Provider value={{ material: isTranslucent ? { ...paint, bblur: SATURATE_ONLY } : paint }}>
      {isTranslucent ? <WindowBackdrop wallpaper={wallpaper} chrome={chrome} /> : undefined}
      <Fakes fakes={FILES_FAKES}>
        <Files testID="wa-files" />
      </Fakes>
      <CloseArea role="none" testID="wa-files-close" onPress={onClose} />
    </WindowChromeContext.Provider>
  );
});
