// The dock in three sections (T3215), for a design round: pinned apps, then the open apps that are not
// pinned, then the folders and the Trash, with a line between two that hold something. A drawing only: the
// bar here is the dock's own items placed by this file's sums, and the real dock (dockBar.tsx) is as it was.
// The Trash is T2884's drawing of the day, copied as two pictures until that one lands.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { AppIcon, Button, Column, Icon, Row, SegmentedControl } from "@rouge-kit/components";
import { layoutGrid } from "@rouge-kit/icons";
import { Fakes, Image, type DecodedImage } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockAppItem } from "./dockAppItem.tsx";
import { DockFolderItem } from "./dockFolderItem.tsx";
import { DRAWN, EDGE, heightOf, metricsOf, surfaceHeight, type DockMetrics } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import type { DockApp, DockWindow } from "./dockRow.ts";
import emptyTrash from "./dockSectionsTrashEmpty.svg?raw";
import fullTrash from "./dockSectionsTrashFull.svg?raw";
import { folderPlace } from "./openFolderItem.ts";
import type { DockFolder } from "./useDockFolders.ts";

//
// Types.
//

type Placement = "last" | "open";
type Launcher = "head" | "own";
type Items = "usual" | "many" | "nothingPinned";
type Hiding = "never" | "hides";

interface Apps {
  /** In the person's order. */
  readonly pinned: readonly ApprovedApp[];
  /** Every open app, in the order they were opened. */
  readonly opened: readonly ApprovedApp[];
}

//
// Constants.
//

const GROUP = "Desktop/Dock";
const WIDTH = 1040, HEIGHT = 480;

const PINNED: readonly ApprovedApp[] = ["Files", "Browser", "Mail", "Messages", "Calendar", "Notes"];
const USUAL: Apps = { pinned: PINNED, opened: ["Files", "Browser", "Terminal", "Music"] };
const MANY: Apps = {
  pinned: [...PINNED, "Photos", "Settings"],
  opened: ["Files", "Browser", "Terminal", "Music", "Videos"],
};
const NOTHING_PINNED: Apps = { pinned: [], opened: ["Terminal", "Music"] };
const AMOUNTS: Readonly<Record<Items, Apps>> = { usual: USUAL, many: MANY, nothingPinned: NOTHING_PINNED };

const NOTE: DockWindow = { window: 1, name: "Trip to Lisbon", icon: approvedIconFile("Notes"), picture: undefined, isComing: false };
/** For the row with many things: windows put away. */
const MANY_WINDOWS: readonly DockWindow[] = Array.from({ length: 9 }, (_, i) => ({ ...NOTE, window: i + 1, name: `Window ${i + 1}` }));

const NOTHING_IN_IT = { kind: "read", count: 0, items: [] } as const;
const folder = (id: "downloads" | "documents" | "projects", path: string): DockFolder => ({
  id, word: id, view: "list", place: folderPlace(path),
  contents: { now: () => NOTHING_IN_IT, subscribe: () => () => {}, setSide: () => {}, setIsOpen: () => {}, end: () => {} },
});
const FOLDERS = [folder("downloads", "Downloads")];
const MANY_FOLDERS = [...FOLDERS, folder("documents", "Documents"), folder("projects", "Projects")];

const PLACEMENTS: { value: Placement; label: string }[] = [{ value: "last", label: "Before the Trash (proposed)" }, { value: "open", label: "With the open apps" }];
const LAUNCHERS: { value: Launcher; label: string }[] = [{ value: "head", label: "With the pinned apps (proposed)" }, { value: "own", label: "A line of its own (today)" }];
const ITEMS: { value: Items; label: string }[] = [{ value: "usual", label: "Usual" }, { value: "many", label: "Many" }, { value: "nothingPinned", label: "Nothing pinned" }];
const SIZES: { value: string; label: string }[] = [{ value: "32", label: "Smallest" }, { value: "48", label: "Usual" }, { value: "72", label: "Largest" }];
const HIDINGS: { value: Hiding; label: string }[] = [{ value: "never", label: "Always there" }, { value: "hides", label: "Hides by itself" }];

const LAUNCHER = "launcher", TRASH = "trash";
const nothing = () => {};

//
// Functions.
//

const appId = (name: ApprovedApp) => `com.rougeos.${name}`;
const isLine = (key: string) => key.startsWith("line-");

/** As `layoutDock` (dockGeometry.ts), for any number of lines. */
function layoutRow(keys: readonly string[], metrics: DockMetrics) {
  const { tile, gap, inset } = metrics;
  const starts = new Map<string, number>();
  let end = inset;
  for (const key of keys) {
    starts.set(key, end);
    end += (isLine(key) ? 1 : tile) + gap;
  }
  return { width: end - gap + inset, starts };
}

//
// Props.
//

interface BarProps {
  readonly apps: Apps;
  readonly minimized: readonly DockWindow[];
  readonly folders: readonly DockFolder[];
  readonly isTrashFull: boolean;
  readonly size: number;
  readonly placement: Placement;
  readonly launcher: Launcher;
  readonly onPress: (name: ApprovedApp) => void;
  readonly onKeep: (name: ApprovedApp, isKept: boolean) => void;
  readonly onQuit: (name: ApprovedApp) => void;
  /** The row's width and its icons' size, as drawn. */
  readonly onWidth: (width: number, tile: number) => void;
}

interface StageProps {
  readonly isInitiallyDark?: boolean;
  readonly initialApps?: Apps;
  readonly initialItems?: Items;
  readonly initialSize?: string;
  readonly initialPlacement?: Placement;
  readonly initialLauncher?: Launcher;
  readonly initialHiding?: Hiding;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Fill = tiwi.view`
  absolute
`;

// A window that fills the screen down to where it may: to the dock, or to the screen's edge.
const FullWindow = tiwi.view`
  absolute
  rounded-window
  corner-continuous
  bg-[#f4f5f8]
  dark:bg-[#16171b]
  border-hairline
  border-line-2
`;

const Panel = tiwi(Column)`
  absolute
  gap-2
  p-3
  rounded-window
  corner-continuous
  bg-chrome
  shadow-menu
  items-start
`;

const Controls = tiwi(Row)`
  gap-controls
  items-center
`;

const Words = tiwi.text`
  text-xs
  text-secondary
`;

const Bar = tiwi.view`
  absolute
  corner-continuous
  bg-chrome
  translucent:bg-material
  shadow-menu
  motion-resize
`;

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

// It slides with the icons, by their own motion: with three sections a line moves more than it did.
const Separator = tiwi.view`
  absolute
  w-px
  bg-line-2
  motion-resize
`;

const Picture = tiwi(Image)`
  absolute
`;

// Stands for the small picture of a minimized window, which only the compositor has.
const Small = tiwi(Column)`
  absolute
  gap-1
  p-1.5
  rounded-[3px]
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-3
  shadow-xs
`;

const Stroke = tiwi.view`
  h-0.5
  rounded-full
  bg-fill-1
`;

const Badge = tiwi.view`
  absolute
`;

//
// Component.
//

const SectionBar: FC<BarProps> = props => {
  const { apps, minimized, folders, isTrashFull, size, placement, launcher, onPress, onKeep, onQuit, onWidth } = props;

  const open = apps.opened.filter(name => !apps.pinned.includes(name));
  const windowKeys = minimized.map(({ window }) => `window-${window}`);
  const first = [...(launcher === "head" ? [LAUNCHER] : []), ...apps.pinned.map(appId)];
  const middle = [...open.map(appId), ...(placement === "open" ? windowKeys : [])];
  const last = [...folders.map(({ id }) => `folder-${id}`), ...(placement === "last" ? windowKeys : []), TRASH];
  // A line stands before a section that holds something and has one before it; its name is that section's,
  // so that it slides and is not made anew.
  const sections = [
    ["line-launcher", launcher === "own" ? [LAUNCHER] : []],
    ["line-pinned", first],
    ["line-open", middle],
    ["line-end", last],
  ] as const;
  const held = sections.filter(([, keys]) => keys.length > 0);
  const keys = held.flatMap(([line, of], i) => (i === 0 ? of : [line, ...of]));

  let tile = size;
  while (tile > 1 && layoutRow(keys, metricsOf(tile)).width > WIDTH - 2 * EDGE) {
    tile -= 1;
  }
  const metrics = metricsOf(tile);
  const { inset, radius } = metrics;
  const layout = layoutRow(keys, metrics);
  const height = heightOf(metrics);
  const start = Math.floor((WIDTH - layout.width) / 2);
  const top = surfaceHeight() - EDGE - height;
  const drawn = tile * DRAWN, margin = (tile - drawn) / 2;
  useEffect(() => onWidth(layout.width, tile), [layout.width, tile]);
  const trash: DecodedImage = drawOwnSvg(isTrashFull ? fullTrash : emptyTrash, Math.round(tile * 1.25 * 2));
  const side = tile * 1.25;

  return (
    <>
      <Bar isWindowMaterial takesPointer role="toolbar" aria-label="Dock" testID="dock" style={{ abs: [start, top], w: layout.width, h: height, radius }}>
        <Edge role="none" style={{ radius }} />
        <DockItem start={layout.starts.get(LAUNCHER)!} metrics={metrics} label="Apps" testID="dock-launcher" onPress={nothing}>
          <LauncherTile role="none" style={{ radius: radius - inset }}><Icon icon={layoutGrid} size={Math.round(tile * 0.54)} stroke={1.75} /></LauncherTile>
        </DockItem>
        {keys.filter(isLine).map(line => <Separator key={line} role="none" testID={`dock-${line}`} style={{ abs: [layout.starts.get(line)!, inset + tile * 0.14], h: tile * 0.72 }} />)}
        {[...apps.pinned, ...open].map(name => {
          const app: DockApp = {
            id: appId(name), name, icon: approvedIconFile(name), condition: apps.opened.includes(name) ? "running" : "closed",
            isKept: apps.pinned.includes(name), isSystem: false, isInFront: false, state: undefined, windows: [],
          };
          return (
            <DockAppItem key={app.id} app={app} start={layout.starts.get(app.id)!} metrics={metrics} testID={`dock-${name}`}
              onPress={() => onPress(name)} onAsk={nothing} onBring={nothing} onMove={nothing} onKeep={isKept => onKeep(name, isKept)}
              onDismiss={nothing} onQuit={() => onQuit(name)} onForceQuit={() => onQuit(name)} />
          );
        })}
        {folders.map(item => (
          <DockFolderItem key={item.id} folder={item} start={layout.starts.get(`folder-${item.id}`)!} metrics={metrics}
            middle={start + layout.starts.get(`folder-${item.id}`)! + tile / 2} bar={{ key: "dock", width: layout.width, screenWidth: WIDTH }}
            testID={`dock-folder-${item.id}`} onOpenItem={nothing} onOpenFolder={nothing} onView={nothing} onRemove={nothing} />
        ))}
        {minimized.map((window, i) => (
          <DockItem key={windowKeys[i]} start={layout.starts.get(windowKeys[i]!)!} metrics={metrics} label={window.name} description="Minimized window" testID={`dock-${windowKeys[i]}`} onPress={nothing}>
            <Small role="none" style={{ abs: [0, tile * 0.14], w: tile, h: tile * 0.7 }}>
              {[0.5, 0.7, 0.6].map(share => <Stroke key={share} role="none" style={{ w: tile * share * 0.8 }} />)}
            </Small>
            <Badge role="none" style={{ abs: [tile * 0.55, tile * 0.54], w: tile * 0.52, h: tile * 0.52 }}><AppIcon icon={window.icon} size={tile * 0.52} /></Badge>
          </DockItem>
        ))}
        <DockItem start={layout.starts.get(TRASH)!} metrics={metrics} label="Trash" testID="dock-trash" onPress={nothing}>
          <Picture source={{ pixels: trash }} isDecorative style={{ abs: [(tile - side) / 2, (tile - side) / 2], w: side, h: side }} />
        </DockItem>
      </Bar>
    </>
  );
};

const Stage: FC<StageProps> = props => {
  const { initialApps, initialItems = "usual", initialSize = "48", initialPlacement = "last", initialLauncher = "head", initialHiding = "never" } = props;
  const [items, setItems] = useState(initialItems);
  const [apps, setApps] = useState(initialApps ?? AMOUNTS[initialItems]);
  const [size, setSize] = useState(initialSize);
  const [placement, setPlacement] = useState(initialPlacement);
  const [launcher, setLauncher] = useState(initialLauncher);
  const [hiding, setHiding] = useState(initialHiding);
  const [row, setRow] = useState<readonly [number, number]>([0, 0]);

  const isOpen = apps.opened.includes("Terminal"), isKept = apps.pinned.includes("Terminal");
  const press = (name: ApprovedApp) => setApps(now => (now.opened.includes(name) ? now : { ...now, opened: [...now.opened, name] }));
  const quit = (name: ApprovedApp) => setApps(now => ({ ...now, opened: now.opened.filter(other => other !== name) }));
  const keep = (name: ApprovedApp, isToKeep: boolean) => setApps(now => ({ ...now, pinned: isToKeep ? [...now.pinned, name] : now.pinned.filter(other => other !== name) }));

  const surface = surfaceHeight();
  const chosen = Number(size);
  // The room a dock that stays keeps, as the compositor's `reservedHeight` does; one that hides keeps none.
  const kept = hiding === "never" ? EDGE + heightOf(metricsOf(chosen)) + 1 : 0;

  return (
    <Fakes fakes={[...approvedIconFakes()]}>
      <Screen role="none" style={{ w: WIDTH, h: HEIGHT }}>
        <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={WIDTH} h={HEIGHT} /></Fill>
        <FullWindow role="none" style={{ abs: [0, 0], w: WIDTH, h: HEIGHT - kept }} />
        <Panel role="none" style={{ abs: [16, 16], w: WIDTH - 32 }}>
          <Controls role="none">
            <Button size="small" testID="terminal-open" onPress={() => (isOpen ? quit("Terminal") : press("Terminal"))}>{isOpen ? "Quit Terminal" : "Open Terminal"}</Button>
            <Button size="small" testID="terminal-keep" onPress={() => keep("Terminal", !isKept)}>{isKept ? "Take Terminal out of the Dock" : "Keep Terminal in the Dock"}</Button>
            <Words role="none">Or press an icon to open it, and right-click for Keep in Dock and Quit.</Words>
          </Controls>
          <Controls role="none">
            <Words role="none">A minimized window:</Words>
            <SegmentedControl label="A minimized window stands" options={PLACEMENTS} value={placement} testID="placement" onChange={setPlacement} />
          </Controls>
          <Controls role="none">
            <Words role="none">The Apps button:</Words>
            <SegmentedControl label="The Apps button stands" options={LAUNCHERS} value={launcher} testID="launcher" onChange={setLauncher} />
          </Controls>
          <Controls role="none">
            <SegmentedControl label="What is in the row" options={ITEMS} value={items} testID="items" onChange={value => { setItems(value); setApps(AMOUNTS[value]); }} />
            <SegmentedControl label="Icon size" options={SIZES} value={size} testID="size" onChange={setSize} />
            <SegmentedControl label="The Dock" options={HIDINGS} value={hiding} testID="hiding" onChange={setHiding} />
          </Controls>
          <Words role="status">{`Now the row is ${row[0]} points wide, with icons of ${row[1]} points.${hiding === "hides" ? " Shown as the pointer brought it up; how it comes and goes stays as it is." : ""}`}</Words>
          <Words role="none">A new open app adds one icon to the row's width, and a line with it if it is the first one not pinned. The row stays centered, so all icons move by half.</Words>
        </Panel>
        <Fill role="none" style={{ abs: [0, HEIGHT - surface], w: WIDTH, h: surface }}>
          <SectionBar
            apps={apps}
            minimized={items === "many" ? MANY_WINDOWS : [NOTE]}
            folders={items === "many" ? MANY_FOLDERS : FOLDERS}
            isTrashFull
            size={chosen}
            placement={placement}
            launcher={launcher}
            onPress={press}
            onKeep={keep}
            onQuit={quit}
            onWidth={(width, tile) => setRow([width, tile])}
          />
        </Fill>
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

export const Sections = entry("Dock: three sections", () => <Stage />, { group: GROUP, size: "content" });
