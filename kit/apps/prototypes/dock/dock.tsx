// The dock (T780): a prototype for its design round, over made-up apps. From its start: the Apps
// button, which will open the launcher (D99); the apps the person keeps, then others that run; after
// the second separator the pinned folders, then the minimized windows. The bar is the material
// (D226), with the windows' tint or without. Each item is placed by dock-geometry.ts, and the bar and
// the items make room together, on the standard motion's Resize.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { layoutGrid } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { APPS, FOLDERS, type AppId } from "./dock-apps.ts";
import type { DockChoices } from "./dock-choices.ts";
import { layoutDock, type DockMetrics } from "./dock-geometry.ts";
import { DockAppMarks, type AppBadge } from "./dockAppMarks.tsx";
import { DockFolderFace } from "./dockFolderFace.tsx";
import { DockFolderPanel } from "./dockFolderPanel.tsx";
import { DockItem } from "./dockItem.tsx";
import { DockPicture } from "./dockPicture.tsx";
import { appMenu, dockMenu, folderContents, folderMenu, windowMenu, WINDOW_VALUE } from "./dockMenus.ts";
import type { DockDesktopState, DockWindow } from "./useDockDesktop.ts";
import { WindowMiniature } from "./windowMiniature.tsx";

//
// Props.
//

interface DockProps {
  readonly ids: readonly string[];
  readonly metrics: DockMetrics;
  readonly choices: DockChoices;
  /** The paint of the bar and of a folder open above it: the material, tinted by the wallpaper. */
  readonly material: Record<string, unknown>;
  readonly state: DockDesktopState;
  /** Previews only: this folder open, this item's menu open, this item's name showing. */
  readonly initialFolder?: string;
  readonly initialMenu?: string;
  readonly shownName?: string;
  readonly onChange: (change: Partial<DockChoices>) => void;
  /** A menu or a folder of the dock is open: a dock that hides stays. */
  readonly onBusy: (isBusy: boolean) => void;
}

//
// Style.
//

const Bar = tiwi.view`
  relative
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  motion-resize
`;

const AppsTile = tiwi.view`
  flex
  items-center
  justify-center
  corner-continuous
  text-primary
  bg-fill-3
`;

const Separator = tiwi.view`
  absolute
  w-px
  bg-line-2
  motion-resize
`;

//
// Component.
//

export const Dock: FC<DockProps> = props => {
  const { ids, metrics, choices, material, state, initialFolder, initialMenu, shownName, onChange, onBusy } = props;
  const { desktop } = state;
  const [openFolder, setOpenFolder] = useState<string | undefined>(initialFolder);
  // A window's picture enters only when the window comes to a dock that is there already.
  const hasCome = useRef(false);
  useEffect(() => { hasCome.current = true; }, []);
  const { tile, inset, radius } = metrics;
  const layout = layoutDock(ids, metrics);

  const showFolder = (id: string | undefined) => { setOpenFolder(id); onBusy(id != null); };

  const pickApp = (app: AppId, windows: readonly DockWindow[]) => (value: string) => {
    if (value.startsWith(WINDOW_VALUE)) {
      state.onRestore(value.slice(WINDOW_VALUE.length));
    } else if (value === "open") {
      state.pressApp(app);
    } else if (value === "new") {
      state.onNewWindow(app);
    } else if (value === "center") {
      state.onCenter(windows[windows.length - 1]!.id);
    } else if (value === "keep") {
      state.onToggleKept(app);
    } else if (value === "quit" || value === "dismiss") {
      state.onQuit(app);
    }
  };

  const drawItem = (id: string) => {
    if (id.startsWith("separator")) {
      return <Separator key={id} role="none" style={{ abs: [layout.starts[id]!, inset + tile * 0.14], h: tile * 0.72 }} />;
    }
    const start = layout.starts[id]!;
    const isNameShown = shownName === id, isMenuInitiallyOpen = initialMenu === id;
    if (id === "apps") {
      return (
        <DockItem key={id} start={start} inset={inset} tile={tile} isTileFilled isNameShown={isNameShown} isMenuInitiallyOpen={isMenuInitiallyOpen} testID={`dock-${id}`} onMenuOpen={onBusy} label={t`Apps`} menu={dockMenu(choices.presence)} onPress={() => {}} onMenu={value => { if (value === "hide") { onChange({ presence: choices.presence === "hides" ? "shown" : "hides" }); } }}>
          <AppsTile role="none" style={{ w: tile, h: tile, radius: tile * 0.235 }}><Icon icon={layoutGrid} size={Math.round(tile * 0.54)} stroke={1.75} /></AppsTile>
        </DockItem>
      );
    }
    const folder = FOLDERS.find(f => id === `folder-${f.id}`);
    if (folder) {
      const isOpen = openFolder === folder.id;
      return (
        <DockItem
          key={id}
          start={start} inset={inset} tile={tile} isNameShown={isNameShown} isMenuInitiallyOpen={isMenuInitiallyOpen} testID={`dock-${id}`} onMenuOpen={onBusy}
          label={folder.name}
          menu={folderMenu(folder, choices.folder)}
          isOpen={isOpen}
          contents={isOpen && choices.folder === "list" ? folderContents(folder) : undefined}
          around={isOpen && choices.folder === "grid" ? <DockFolderPanel folder={folder} anchor={`dock-${id}-anchor`} material={material} testID={`dock-panel-${folder.id}`} onClose={() => showFolder(undefined)} /> : null}
          onPress={() => showFolder(folder.id)}
          onContentsClose={() => showFolder(undefined)}
          onMenu={value => { if (value === "grid" || value === "list") { onChange({ folder: value }); } }}
        >
          <DockFolderFace role={folder.role} share={folder.download?.share} tile={tile} />
        </DockItem>
      );
    }
    const window = desktop.windows.find(w => id === `window-${w.id}`);
    if (window) {
      return (
        <DockItem key={id} start={start} inset={inset} tile={tile} isNameShown={isNameShown} isMenuInitiallyOpen={isMenuInitiallyOpen} testID={`dock-${id}`} onMenuOpen={onBusy} label={window.title} menu={windowMenu()} onPress={() => state.onRestore(window.id)} onMenu={value => (value === "close" ? state.onClose(window.id) : state.onRestore(window.id))}>
          <WindowMiniature app={APPS[window.app]} size={window.size} tile={tile} isArriving={hasCome.current} />
        </DockItem>
      );
    }
    const app = APPS[id as AppId];
    const windows = desktop.windows.filter(w => w.app === app.id);
    const appState = state.stateOf(app.id);
    const badge: AppBadge = desktop.waiting[app.id];
    return (
      <DockItem
        key={id}
        start={start} inset={inset} tile={tile} isNameShown={isNameShown} isMenuInitiallyOpen={isMenuInitiallyOpen} testID={`dock-${id}`} onMenuOpen={onBusy}
        isTileFilled
        label={app.name}
        menu={appMenu(app, appState, windows, desktop.front, desktop.kept.includes(app.id))}
        around={<DockAppMarks tile={tile} inset={inset} state={appState} badge={badge} testID={`dock-${id}`} />}
        onPress={() => state.pressApp(app.id)}
        onMenu={pickApp(app.id, windows)}
      >
        <DockPicture path={app.icon} tile={tile} />
      </DockItem>
    );
  };

  return (
    <Bar role="toolbar" aria-label={t`Dock`} testID="dock" style={{ w: layout.width, h: layout.height, radius, ...material }}>
      {ids.map(drawItem)}
    </Bar>
  );
};
