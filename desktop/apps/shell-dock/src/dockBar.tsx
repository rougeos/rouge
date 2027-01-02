// The bar and what is in it (T780): the launcher's button, a line, the apps, and after another line the
// folders, then the minimized windows and last the Trash (T2884). Each item is placed by dockGeometry.ts, and the bar and the
// items make room together, on the standard motion's Resize.
//
// Control-F3 brings the keyboard here (T2613; desktop/compositor/src/dock_keys.rs): to the first item, and
// Left and Right go on through every item as drawn, round at the ends, as along the menu bar. Home and End
// go to the ends, a letter to the next item of that name.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { layoutGrid } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, useViewSize, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockAppItem } from "./dockAppItem.tsx";
import { DockFolderItem } from "./dockFolderItem.tsx";
import { EDGE, END_SEPARATOR, isSeparator, layoutDock, metricsFor, SEPARATOR, surfaceHeight } from "./dockGeometry.ts";
import { DockItem, DockWalkContext, type DockStop } from "./dockItem.tsx";
import { dockMenu } from "./dockMenus.ts";
import { DockTrashItem } from "./dockTrashItem.tsx";
import { DockWindowItem } from "./dockWindowItem.tsx";
import { useDockApps } from "./useDockApps.ts";
import { useDockFolders } from "./useDockFolders.ts";
import { useDockKeys } from "./useDockKeys.ts";
import { useDockTrash } from "./useDockTrash.ts";

//
// Constants.
//

const LAUNCHER = "launcher", TRASH = "trash";

//
// Functions.
//

/** A name or a letter as it is compared: without case and without marks. */
const folded = (text: string): string => text.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();

//
// Props.
//

interface DockBarProps {
  /** The icon's size that the person chose. */
  readonly size: number;
  readonly isHiding: boolean;
  /** Previews only: the folders' cards open. */
  readonly areFoldersOpen?: boolean;
  readonly testID: string;
  readonly onHide: (isHiding: boolean) => void;
  /** The icon's size as it is drawn, once it is known and at each change. */
  readonly onTile: (tile: number) => void;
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
  const { size, isHiding, areFoldersOpen, testID, onHide, onTile } = props;
  const { apps, minimized, movingApp, onLauncher, onPress, onAsk, onBring, onMove, onKeep, onDismiss, onQuit, onForceQuit } = useDockApps(isHiding);
  const [isFull, setIsFull] = useState(false);
  const { folders, onOpenItem, onOpenFolder, onView, onRemove } = useDockFolders(isFull);
  const { trash, onOpenTrash, onEmptyTrash } = useDockTrash();
  const room = useRef<HostNode>(null);
  const width = useViewSize(room)?.width;

  const appKeys = (apps ?? []).map(({ id }) => id);
  const folderKeys = (folders ?? []).map(({ id }) => `folder-${id}`);
  const windowKeys = minimized.map(({ window }) => `window-${window}`);
  const endKeys = [...folderKeys, ...windowKeys, ...(trash ? [TRASH] : [])];
  // With no app between them, one line is enough.
  const keys = [LAUNCHER, SEPARATOR, ...appKeys, ...(appKeys.length > 0 && endKeys.length > 0 ? [END_SEPARATOR] : []), ...endKeys];
  const metrics = metricsFor(size, keys, width ?? 0);
  const { tile, inset, radius } = metrics;
  const isShrunk = width !== undefined && tile < size;
  useLayoutEffect(() => setIsFull(isShrunk), [isShrunk]);
  // Only of a dock that shows what is in it: until then the row is short.
  const drawn = apps && folders && width !== undefined ? tile : undefined;
  useLayoutEffect(() => {
    if (drawn !== undefined) {
      onTile(drawn);
    }
  }, [drawn]);
  const layout = layoutDock(keys, metrics);
  // On whole points: its width is odd, for the line in it, and on a half one the icons would be soft.
  const start = Math.floor(((width ?? 0) - layout.width) / 2);
  const top = surfaceHeight() - EDGE - layout.height;

  const { times } = useDockKeys();
  const stops = useRef(new Set<DockStop>());
  const [at, setAt] = useState<DockStop>();
  const inOrder = () => [...stops.current].sort((a, b) => a.start - b.start);
  useLayoutEffect(() => setAt(times === undefined ? undefined : inOrder()[0]), [times]);
  useLayoutEffect(() => {
    if (at?.node) {
      native.focus(at.node);
    }
  }, [at, times]);

  const add = useRef((stop: DockStop) => {
    stops.current.add(stop);
    return () => {
      stops.current.delete(stop);
      // One that goes with the keyboard on it leaves it to the one before.
      setAt(now => (now === stop ? inOrder().filter(other => other.start < stop.start).at(-1) : now));
    };
  }).current;

  const onKey = ({ key, shift }: KeyDownEvent) => {
    const all = inOrder();
    const from = at ? all.indexOf(at) : 0;
    const by = (step: number) => all[(from + step + all.length) % all.length];
    if (key === "ArrowLeft" || (key === "Tab" && shift)) {
      setAt(by(-1));
    } else if (key === "ArrowRight" || key === "Tab") {
      setAt(by(1));
    } else if (key === "Home") {
      setAt(all[0]);
    } else if (key === "End") {
      setAt(all.at(-1));
    } else if (key.length === 1) {
      const letter = folded(key);
      const next = all.map((_, i) => by(i + 1)!).find(stop => folded(stop.name).startsWith(letter));
      if (next) {
        setAt(next);
      }
    }
  };

  const starts = keys.filter(key => !isSeparator(key)).map(key => layout.starts.get(key)!);

  return (
    <Room ref={room} role="none">
      {apps && folders && width !== undefined ? (
        <Bar isWindowMaterial takesPointer role="toolbar" aria-label={t`Dock`} testID={testID} style={{ abs: [start, top], w: layout.width, h: layout.height, radius }}>
          <Edge role="none" style={{ radius }} />
          <DockWalkContext.Provider value={{ at, starts, add, onKey }}>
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
                middle={start + layout.starts.get(folderKeys[i]!)! + tile / 2}
                bar={{ key: testID, width: layout.width, screenWidth: width }}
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
            {trash ? <DockTrashItem trash={trash} start={layout.starts.get(TRASH)!} metrics={metrics} testID={`${testID}-${TRASH}`} onOpen={onOpenTrash} onEmpty={onEmptyTrash} /> : undefined}
          </DockWalkContext.Provider>
        </Bar>
      ) : null}
      {movingApp !== undefined ? <Said role="status" aria-label={t`Moving a window of ${movingApp}. The arrow keys move it, Return puts it down, and Escape puts it back.`} /> : null}
    </Room>
  );
};
