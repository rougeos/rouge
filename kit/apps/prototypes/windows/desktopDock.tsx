// The dock of the window animations' desktop (T1116): the dock round's own (T780), over its made-up
// apps. A press on Files' icon opens the window, as on the desktop; the other icons open nothing here.
import { memo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Dock } from "../dock/dock.tsx";
import { FIRST_CHOICES } from "../dock/dock-choices.ts";
import { useDockDesktop } from "../dock/useDockDesktop.ts";
import { DOCK, DOCK_IDS, DOCK_METRICS } from "./layout.ts";
import { scenePaint, type SceneWallpaper } from "./scenePaint.ts";

//
// Props.
//

interface DesktopDockProps {
  readonly wallpaper: SceneWallpaper;
  readonly onOpen: () => void;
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

export const DesktopDock: FC<DesktopDockProps> = memo(props => {
  const { wallpaper, onOpen } = props;
  const state = useDockDesktop(FIRST_CHOICES);
  return (
    <Place role="none" testID="wa-dock" style={{ abs: [DOCK.x, DOCK.y] }}>
      <Dock
        ids={DOCK_IDS}
        metrics={DOCK_METRICS}
        choices={FIRST_CHOICES}
        material={scenePaint(wallpaper, "material")}
        state={{ ...state, pressApp: app => { if (app === "files") { onOpen(); } } }}
        onFolderLayout={() => {}}
        onBusy={() => {}}
      />
    </Place>
  );
});
