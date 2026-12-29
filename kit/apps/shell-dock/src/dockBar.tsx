// The bar and what is in it (T780): the launcher's button, a line, the apps, and after another line the
// folders and then the minimized windows. Each item is placed by dockGeometry.ts, and the bar and the
// items make room together, on the standard motion's Resize.
import { useRef, type FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { layoutGrid } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockAppItem } from "./dockAppItem.tsx";
import { DockFolderItem } from "./dockFolderItem.tsx";
import { EDGE, END_SEPARATOR, isSeparator, layoutDock, metricsFor, SEPARATOR, surfaceHeight, type DockSize } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { dockMenu } from "./dockMenus.ts";
import { DockWindowItem } from "./dockWindowItem.tsx";
import { useDockApps } from "./useDockApps.ts";
import { useDockFolders } from "./useDockFolders.ts";

//
// Constants.
//

const LAUNCHER = "launcher";

//
// Props.
//

interface DockBarProps {
  readonly size: DockSize;
  readonly isHiding: boolean;
  /** Previews only: the folders' cards open. */
  readonly areFoldersOpen?: boolean;
  readonly testID: string;
  readonly onHide: (isHiding: boolean) => void;
}

//
// Style.
//

const Room = tiwi.view`
  relative
  size-full
`;

const Bar = tiwi.view`
  absolute
  corner-continuous
  bg-chrome
  translucent:bg-material
  shadow-menu
  motion-resize
`;

// Apart from the bar: as its border it would move all that is in it by its own width.
const Edge = tiwi.view`
  absolute
  inset-0
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
`;

const LauncherTile = tiwi(Row)`
  size-full
  items-center
  justify-center
  corner-continuous
  text-primary
  bg-fill-3
`;

// Read by assistive technology alone, as it is added: it draws nothing.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

const Separator = tiwi.view`
  absolute
  w-px
  bg-line-2
`;

//
// Component.
//

export const DockBar: FC<DockBarProps> = props => {
  const { size, isHiding, areFoldersOpen, testID, onHide } = props;
  const { apps, minimized, movingApp, onLauncher, onPress, onAsk, onBring, onMove, onKeep, onDismiss, onQuit, onForceQuit } = useDockApps(isHiding);
  const { folders, onOpenItem, onOpenFolder, onView, onRemove } = useDockFolders();
  const room = useRef<HostNode>(null);
  const width = useViewSize(room)?.width;

  const appKeys = (apps ?? []).map(({ id }) => id);
  const folderKeys = (folders ?? []).map(({ id }) => `folder-${id}`);
  const windowKeys = minimized.map(({ window }) => `window-${window}`);
  const endKeys = [...folderKeys, ...windowKeys];
  // With no app between them, one line is enough.
  const keys = [LAUNCHER, SEPARATOR, ...appKeys, ...(appKeys.length > 0 && endKeys.length > 0 ? [END_SEPARATOR] : []), ...endKeys];
  const metrics = metricsFor(size, keys, width ?? 0);
  const { tile, inset, radius } = metrics;
  const layout = layoutDock(keys, metrics);
  // On whole points: its width is odd, for the line in it, and on a half one the icons would be soft.
  const start = Math.floor(((width ?? 0) - layout.width) / 2);
  const top = surfaceHeight(size) - EDGE - layout.height;

  return (
    <Room ref={room} role="none">
      {apps && folders && width !== undefined ? (
        <Bar isWindowMaterial takesPointer role="toolbar" aria-label={t`Dock`} testID={testID} style={{ abs: [start, top], w: layout.width, h: layout.height, radius }}>
          <Edge role="none" style={{ radius }} />
          <DockItem
            start={layout.starts.get(LAUNCHER)!}
            metrics={metrics}
            label={t`Apps`}
            menu={dockMenu(isHiding)}
            testID={`${testID}-${LAUNCHER}`}
            onPress={onLauncher}
            onMenu={value => {
              if (value === "hide") {
                onHide(!isHiding);
              }
            }}
          >
            <LauncherTile role="none" style={{ radius: radius - inset }}><Icon icon={layoutGrid} size={Math.round(tile * 0.54)} stroke={1.75} /></LauncherTile>
          </DockItem>
          {keys.filter(isSeparator).map(line => <Separator key={line} role="none" style={{ abs: [layout.starts.get(line)!, inset + tile * 0.14], h: tile * 0.72 }} />)}
          {apps.map(app => (
            <DockAppItem
              key={app.id}
              app={app}
              start={layout.starts.get(app.id)!}
              metrics={metrics}
              testID={`${testID}-${app.id}`}
              onPress={() => onPress(app)}
              onAsk={() => onAsk(app)}
              onBring={onBring}
              onMove={() => onMove(app)}
              onKeep={isKept => onKeep(app, isKept)}
              onDismiss={() => onDismiss(app)}
              onQuit={() => onQuit(app)}
              onForceQuit={() => onForceQuit(app)}
            />
          ))}
          {folders.map((folder, i) => (
            <DockFolderItem
              key={folderKeys[i]}
              folder={folder}
              start={layout.starts.get(folderKeys[i]!)!}
              metrics={metrics}
              isInitiallyOpen={areFoldersOpen}
              testID={`${testID}-${folderKeys[i]}`}
              onOpenItem={name => onOpenItem(folder, name)}
              onOpenFolder={() => onOpenFolder(folder)}
              onView={view => onView(folder, view)}
              onRemove={() => onRemove(folder)}
            />
          ))}
          {minimized.map((window, i) => (
            <DockWindowItem key={windowKeys[i]} window={window} start={layout.starts.get(windowKeys[i]!)!} metrics={metrics} testID={`${testID}-${windowKeys[i]}`} onBring={onBring} />
          ))}
        </Bar>
      ) : null}
      {movingApp !== undefined ? <Said role="status" aria-label={t`Moving a window of ${movingApp}. The arrow keys move it, Return puts it down, and Escape puts it back.`} /> : null}
    </Room>
  );
};
