// The window that opens and closes (T1116): the real Files app (apps/files), over invented folders.
import { memo, type FC } from "react";
import { Fakes } from "@rouge-kit/react";
import { WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../../../../apps/files/src/files.tsx";
import type { TintChrome } from "../materials/wallpaper-tint.ts";
import { FILES_FAKES } from "./filesFakes.ts";
import { scenePaint, type SceneWallpaper } from "./scenePaint.ts";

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
  // The fill alone: the blur is under the window (windowGlass.tsx).
  const { fill } = scenePaint(wallpaper, chrome);
  return (
    <WindowChromeContext.Provider value={{ material: { fill } }}>
      <Fakes fakes={FILES_FAKES}>
        <Files testID="wa-files" />
      </Fakes>
      <CloseArea role="none" testID="wa-files-close" onPress={onClose} />
    </WindowChromeContext.Provider>
  );
});
