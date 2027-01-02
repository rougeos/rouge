// The Trash in the dock (T2884), for a design round: the real bar over made-up apps, a made-up folder and
// made-up files. Nothing here touches a real file. The question before emptying is a stand-in: Files asks
// it (T2885).
import { useState, type FC, type ReactNode } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Dialog, drawnIcons, FileIcon, FolderIcon, IconGrid, Preview, Row, SegmentedControl, TrashIcon, type FileIconProps } from "@rouge-kit/components";
import { fake, Fakes, Image, type TrackEvent } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";
import { tiwi } from "@rouge-kit/style";
import type { TrashGlass } from "../../../../kit/packages/components/src/trash-drawing.ts";
import { TrashGlassContext } from "../../../../kit/packages/components/src/trashIcon.tsx";
import photosDrawing from "../../../../kit/design/app-icons/com.rougeos.Photos.svg?raw";
import settingsDrawing from "../../../../kit/design/app-icons/com.rougeos.Settings.svg?raw";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS, type WallpaperId } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockBar } from "./dockBar.tsx";
import { DRAWN, EDGE, layoutDock, metricsFor, surfaceHeight } from "./dockGeometry.ts";
import type { DockApp, DockWindow } from "./dockRow.ts";
import { folderPlace } from "./openFolderItem.ts";
import { useDockApps } from "./useDockApps.ts";
import { useDockFolders, type DockFolder } from "./useDockFolders.ts";
import { useDockKeys } from "./useDockKeys.ts";
import { useDockTrash } from "./useDockTrash.ts";

//
// Types.
//

interface MadeUpFile {
  readonly name: string;
  readonly kind: FileIconProps["kind"];
}

type Amount = "few" | "many";
type Size = "regular" | "small";

//
// Constants.
//

const GROUP = "Desktop/Dock";
const WIDTH = 1040, HEIGHT = 600;
/** The made-up window of files, and the places of its files in the screen: each is Files' icon view of
 *  one file, with its 96 point icon. */
const WINDOW = [40, 40, 520, 230] as const;
const GRID = [160, 164] as const;
/** Inside the grid: its inset, and an item with an icon of 96 points and a name of one line. */
const INSET = 8, ITEM = [144, 132] as const;
/** The grid's icon is a tile of 96 points; `FileIcon`'s size is of the box round that tile. */
const ICON = 96, ICON_BOX = (ICON * 1024) / 832, ICON_OUT = (ICON - ICON_BOX) / 2;
const PLACES: readonly (readonly [number, number])[] = [[60, 88], [220, 88], [380, 88]];
/** A press that travels less than this is a press and no drag. */
const TRAVEL = 4;
/** How far round the Trash's tile it takes a file: its plate (dockTrashItem.tsx). */
const PLATE = 5;

const FILES: readonly MadeUpFile[] = [{ name: "Old notes.txt", kind: "text" }, { name: "Poster draft.png", kind: "image" }, { name: "Invoice.pdf", kind: "pdf" }];

const itemName = (file: MadeUpFile) => file.name;
const itemIcon = (file: MadeUpFile) => (file.kind === "image" ? drawnIcons.image : file.kind === "pdf" ? drawnIcons.pdf : drawnIcons.text);

const app = (name: ApprovedApp): DockApp => ({
  id: `com.rougeos.${name}`, name, icon: approvedIconFile(name), condition: "closed", isKept: true, isSystem: true, isInFront: false, state: undefined, windows: [],
});

const FEW: readonly DockApp[] = [app("Files"), app("Browser")];
const MANY: readonly DockApp[] = (["Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Terminal", "Settings"] as const).map(app);

const MINIMIZED: readonly DockWindow[] = [{ window: 1, name: "Trip to Lisbon", icon: approvedIconFile("Notes"), picture: undefined, isComing: false }];

const NOTHING_IN_IT = { kind: "read", count: 0, items: [] } as const;

const downloads: DockFolder = {
  id: "downloads",
  word: "downloads",
  view: "list",
  place: folderPlace("Downloads"),
  contents: { now: () => NOTHING_IN_IT, subscribe: () => () => {}, setSide: () => {}, setIsOpen: () => {}, end: () => {} },
};

/** Of the page with the large ones: a large tile, and the space between two. */
const LARGE = 144, LARGE_GAP = 20;
/** The made-up pictures of apps are too small for it, so here they are drawn from their own files. */
const largeApp = (drawing: string) => ({ pixels: drawOwnSvg(drawing, Math.round(LARGE * DRAWN * 2)) });
/** How much the bin's wall lets through, as the switch names it. */
const GLASSES: { readonly value: TrashGlass; readonly label: string }[] = [
  { value: "solid", label: "As it was" }, { value: "slight", label: "Slight" }, { value: "more", label: "A little more" },
];
/** Of the page with the large ones: a light, a dark and a colorful wallpaper. */
const BEHIND: readonly (readonly [WallpaperId, string])[] = [["bright", "A light wallpaper"], ["night", "A dark one"], ["vivid", "A colorful one"]];
/** The room of a row of large ones. */
const ROOM_WIDTH = 880, ROOM_HEIGHT = 220;
/** One end of a dock in the page with every size: the folder and the Trash after it. */
const SPOT = 130;
const SIZES: readonly number[] = [48, 40, 32, 24, 16];
/** What the Trash is in each of the four places of a size. */
const STATES = [
  { key: "empty", isFull: false, isTarget: false }, { key: "full", isFull: true, isTarget: false },
  { key: "empty-held", isFull: false, isTarget: true }, { key: "full-held", isFull: true, isTarget: true },
] as const;

/** The dock's size in points for each name of it here. */
const POINTS: Readonly<Record<Size, number>> = { regular: 48, small: 40 };

const nothing = () => {};

//
// Props.
//

interface TryItProps {
  readonly size: Size;
  readonly amount: Amount;
  readonly wallpaper: WallpaperId;
}

interface FileViewProps {
  readonly file: MadeUpFile;
  readonly isSelected: boolean;
  readonly testID: string;
}

interface LargeRowProps {
  readonly wallpaper: WallpaperId;
}

interface GlassSwitchProps {
  readonly glass: TrashGlass;
  readonly onChange: (glass: TrashGlass) => void;
}

interface SmallDockProps {
  readonly isFull: boolean;
  readonly isTarget: boolean;
  readonly wallpaper: WallpaperId;
  readonly tile: number;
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

const Bottom = tiwi.view`
  absolute
`;

const FilesWindow = tiwi.view`
  absolute
  rounded-window
  corner-continuous
  bg-[#f4f5f8]
  dark:bg-[#16171b]
  shadow-menu
  border-hairline
  border-line-2
`;

const Heading = tiwi.text`
  absolute
  text-xs
  font-semibold
  text-primary
`;

// One file as Files shows it, paler while its picture is dragged.
const Place = tiwi.view`
  absolute

  ${{
    dragged: `opacity-50`,
  }}
`;

// The drag's picture: the icon and its name as they lie in Files' item, see-through, with nothing round them.
const Picture = tiwi(Column)`
  absolute
  items-center
  pt-2
  gap-1.5
  opacity-[0.75]
`;

const IconRoom = tiwi.view`
  relative
`;

const IconPlace = tiwi.view`
  absolute
`;

const Pill = tiwi.view`
  rounded-md
  corner-continuous
  px-1.5
  bg-[#dcdde1]
  dark:bg-[#3a3b40]
`;

const Name = tiwi.text`
  text-primary
`;

// Where a press on a file is followed: over its item.
const Grip = tiwi.view`
  absolute
`;

const Note = tiwi(Column)`
  absolute
  gap-2
  p-3
  rounded-window
  corner-continuous
  bg-chrome
  shadow-menu
  items-start
`;

const Words = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Sheet = tiwi(Column)`
  bg-surface-1
  p-8
  gap-6
`;

const Line = tiwi(Row)`
  items-center
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

// The dock's material behind the large ones, see-through as on the desktop: a still has no blur, and the
// wallpaper is smooth enough to need none.
const Plate = tiwi(Row)`
  absolute
  items-center
  justify-center
  rounded-window
  corner-continuous
  bg-material
`;

const Tile = tiwi(Row)`
  items-center
  justify-center
`;

//
// Component.
//

const Around: FC<{ readonly children: ReactNode }> = props => {
  const { children } = props;
  return <Fakes fakes={[...approvedIconFakes()]}>{children}</Fakes>;
};

/** What the dock is told of its apps and folders, which here do nothing. */
const dockFakes = (apps: readonly DockApp[], minimized: readonly DockWindow[]) => [
  fake(useDockApps, () => ({ apps, minimized, movingApp: undefined, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onMove: nothing, onKeep: nothing, onDismiss: nothing, onQuit: nothing, onForceQuit: nothing })),
  fake(useDockFolders, () => ({ folders: [downloads], onOpenItem: nothing, onOpenFolder: nothing, onView: nothing, onRemove: nothing })),
];

/** A file in Files' own icon view, so that it and its drag's picture are what the desktop draws. */
const FileView: FC<FileViewProps> = props => {
  const { file, isSelected, testID } = props;
  return <IconGrid label={file.name} items={[file]} itemKey={itemName} title={itemName} icon={itemIcon} iconSize={96} selected={isSelected ? [file.name] : []} testID={testID} />;
};

const TryIt: FC<TryItProps> = props => {
  const { size, amount, wallpaper } = props;
  const [glass, setGlass] = useState<TrashGlass>("slight");
  const [count, setCount] = useState(0);
  const [gone, setGone] = useState<readonly string[]>([]);
  const [selected, setSelected] = useState<string>();
  // The file under the drag: how far its picture is from it, and whether the pointer is on the Trash.
  const [held, setHeld] = useState<{ readonly name: string; readonly dx: number; readonly dy: number; readonly isOnTrash: boolean }>();
  const [press, setPress] = useState<readonly [number, number]>([0, 0]);
  const [isAsking, setIsAsking] = useState(false);
  const [note, setNote] = useState<string>();
  // The compositor brings the keyboard to the dock with Control-F3; here a button stands for that key.
  const [times, setTimes] = useState<number>();

  const apps = amount === "few" ? FEW : MANY;
  const minimized = amount === "few" ? [] : MINIMIZED;

  // Where the bar puts the Trash: its last item. The same sum as dockBar.tsx.
  const keys = ["launcher", "separator", ...apps.map(({ id }) => id), "end-separator", "folder", ...minimized.map(({ window }) => `window-${window}`), "trash"];
  const metrics = metricsFor(POINTS[size], keys, WIDTH);
  const layout = layoutDock(keys, metrics);
  const height = surfaceHeight();
  const left = Math.floor((WIDTH - layout.width) / 2) + layout.starts.get("trash")!;
  const top = HEIGHT - height + (height - EDGE - layout.height) + metrics.inset;

  // A drop goes to what is under the pointer, as on the desktop: here the Trash's tile and plate.
  const track = (file: MadeUpFile, [fx, fy]: readonly [number, number]) => (e: TrackEvent) => {
    if (e.phase === "down") {
      setSelected(file.name);
      setPress([e.x, e.y]);
      return;
    }
    const x = fx + INSET + press[0] + e.dx, y = fy + INSET + press[1] + e.dy;
    const isOnTrash = x >= left - PLATE && x <= left + metrics.tile + PLATE && y >= top - PLATE && y <= top + metrics.tile + PLATE;
    const isDragged = held !== undefined || Math.hypot(e.dx, e.dy) >= TRAVEL;
    if (e.phase !== "up") {
      if (isDragged) {
        setHeld({ name: file.name, dx: e.dx, dy: e.dy, isOnTrash });
      }
      return;
    }
    setHeld(undefined);
    if (!e.canceled && isDragged && isOnTrash) {
      setGone([...gone, file.name]);
      setCount(count + 1);
      setNote(`“${file.name}” went to the Trash.`);
    }
  };

  const isTarget = held?.isOnTrash === true;
  const startOver = () => {
    setCount(0);
    setGone([]);
    setSelected(undefined);
    setHeld(undefined);
    setNote(undefined);
    setIsAsking(false);
    setTimes(undefined);
  };

  return (
    <Fakes
      fakes={[
        ...dockFakes(apps, minimized),
        fake(useDockKeys, () => ({ times })),
        fake(useDockTrash, () => ({
          trash: { isFull: count > 0, count, isTarget },
          onOpenTrash: () => setNote("Files would open here, showing what is in the Trash."),
          onEmptyTrash: () => setIsAsking(true),
        })),
      ]}
    >
      <Screen role="none" style={{ w: WIDTH, h: HEIGHT }}>
        <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={WIDTH} h={HEIGHT} /></Fill>
        <FilesWindow role="none" style={{ abs: [WINDOW[0], WINDOW[1]], w: WINDOW[2], h: WINDOW[3] }} />
        <Heading role="heading" style={{ abs: [WINDOW[0] + 16, WINDOW[1] + 14] }}>Documents (made up)</Heading>
        <Note role="none" style={{ abs: [600, 40], w: 300 }}>
          <Words role="status">{note ?? "Drag a file onto the Trash. Press the Trash to open it. Right-click it to empty it."}</Words>
          <SegmentedControl label="What is in the Trash" options={[{ value: "empty", label: "Empty" }, { value: "full", label: "Full" }]} value={count > 0 ? "full" : "empty"} testID="amount" onChange={value => setCount(value === "full" ? 3 : 0)} />
          <GlassSwitch glass={glass} onChange={setGlass} />
          <Row role="none" className="gap-controls">
            <Button size="small" testID="keyboard" onPress={() => setTimes((times ?? 0) + 1)}>Use the Keyboard (Control-F3)</Button>
            <Button size="small" testID="start-over" onPress={startOver}>Start Over</Button>
          </Row>
        </Note>
        <Bottom role="none" style={{ abs: [0, HEIGHT - height], w: WIDTH, h: height }}>
          <TrashGlassContext.Provider value={glass}>
            <DockBar size={POINTS[size]} isHiding={false} testID="dock" onHide={nothing} onTile={nothing} />
          </TrashGlassContext.Provider>
        </Bottom>
        {FILES.map((file, i) => (gone.includes(file.name) ? undefined : (
          <Place key={file.name} role="none" $dragged={held?.name === file.name} style={{ abs: PLACES[i]!, w: GRID[0], h: GRID[1] }}>
            <FileView file={file} isSelected={selected === file.name} testID={`files-${file.kind}`} />
            <Grip role="none" testID={`file-${file.kind}`} style={{ abs: [INSET, INSET], w: ITEM[0], h: ITEM[1] }} onTrack={track(file, PLACES[i]!)} />
          </Place>
        )))}
        {FILES.map((file, i) => (held?.name !== file.name ? undefined : (
          <Picture key={file.name} role="none" style={{ abs: [PLACES[i]![0] + INSET + held.dx, PLACES[i]![1] + INSET + held.dy], w: ITEM[0], h: ITEM[1] }}>
            <IconRoom role="none" style={{ w: ICON, h: ICON }}>
              <IconPlace role="none" style={{ abs: [ICON_OUT, ICON_OUT] }}><FileIcon kind={file.kind} size={ICON_BOX} /></IconPlace>
            </IconRoom>
            <Pill role="none"><Name role="none">{file.name}</Name></Pill>
          </Picture>
        )))}
        {isAsking ? (
          <Fill role="none" style={{ abs: [0, 0], w: WIDTH, h: HEIGHT }}>
            <Preview>
              <Dialog
                title="Empty the Trash?"
                description={`${count} ${count === 1 ? "item" : "items"} will be deleted. (A stand-in: Files asks this.)`}
                confirmLabel="Empty Trash"
                loss="chosen"
                testID="empty-question"
                onConfirm={() => {
                  setCount(0);
                  setIsAsking(false);
                  setNote("The Trash is empty.");
                }}
                onCancel={() => setIsAsking(false)}
              />
            </Preview>
          </Fill>
        ) : undefined}
      </Screen>
    </Fakes>
  );
};

const GlassSwitch: FC<GlassSwitchProps> = props => {
  const { glass, onChange } = props;
  return <SegmentedControl label="How much the bin lets through" options={GLASSES} value={glass} testID="glass" onChange={onChange} />;
};

/** An app, a folder, the Trash empty and full, and another app, each in a large tile on the dock's
 *  material over one wallpaper. */
const LargeRow: FC<LargeRowProps> = props => {
  const { wallpaper } = props;
  const size = LARGE * DRAWN;
  const icons: readonly (readonly [key: string, ReactNode])[] = [
    ["photos", <Image source={largeApp(photosDrawing)} isDecorative style={{ w: size, h: size }} />],
    ["folder", <FolderIcon size={size} />],
    ["empty", <TrashIcon size={size} isFull={false} label="Empty" />],
    ["full", <TrashIcon size={size} isFull label="Full" />],
    ["settings", <Image source={largeApp(settingsDrawing)} isDecorative style={{ w: size, h: size }} />],
  ];

  return (
    <Screen role="none" style={{ w: ROOM_WIDTH, h: ROOM_HEIGHT, radius: 10 }}>
      <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={ROOM_WIDTH} h={ROOM_HEIGHT} /></Fill>
      <Plate role="none" style={{ abs: [24, 24], w: ROOM_WIDTH - 48, h: ROOM_HEIGHT - 48, gap: LARGE_GAP }}>
        {icons.map(([key, icon]) => <Tile key={key} role="none" style={{ w: LARGE, h: LARGE }}>{icon}</Tile>)}
      </Plate>
    </Screen>
  );
};

/** The end of the real dock over one wallpaper, in a room so wide that its tiles are `tile` large. */
const SmallDock: FC<SmallDockProps> = props => {
  const { isFull, isTarget, wallpaper, tile } = props;
  const keys = ["launcher", "separator", ...FEW.map(({ id }) => id), "end-separator", "folder", "trash"];
  const size = tile === 40 ? POINTS.small : POINTS.regular;
  let w = 400;
  while (metricsFor(size, keys, w).tile > tile) {
    w -= 1;
  }
  const layout = layoutDock(keys, metricsFor(size, keys, w));
  const surface = surfaceHeight(), h = tile + 2 * Math.round(tile / 4) + 2 * EDGE;
  // The bar's end is a little inside the spot's.
  const x = SPOT - 10 - Math.floor((w - layout.width) / 2) - layout.width;

  return (
    <Fakes fakes={[...dockFakes(FEW, []), fake(useDockKeys, () => ({ times: undefined })), fake(useDockTrash, () => ({ trash: { isFull, count: isFull ? 3 : 0, isTarget }, onOpenTrash: nothing, onEmptyTrash: nothing }))]}>
      <Screen role="none" style={{ w: SPOT, h, radius: 10 }}>
        <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SPOT} h={h} /></Fill>
        <Bottom role="none" style={{ abs: [x, h - surface], w, h: surface }}>
          <DockBar size={size} isHiding={false} testID={`dock-${tile}-${isFull ? "full" : "empty"}${isTarget ? "-held" : ""}`} onHide={nothing} onTile={nothing} />
        </Bottom>
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

export const Try = entry("Trash in the dock (T2884): try it", () => {
  const { size, items, wallpaper } = useKnobs({
    size: knob<Size>("regular", ["regular", "small"]),
    items: knob<Amount>("many", ["few", "many"]),
    wallpaper: knob<WallpaperId>("warm", ["warm", "bright", "vivid", "night"]),
  });
  return (
    <Around>
      <TryIt key={items} size={size} amount={items} wallpaper={wallpaper} />
    </Around>
  );
}, { group: GROUP, size: "content" });

const LargePage: FC = () => {
  const [glass, setGlass] = useState<TrashGlass>("slight");
  return (
    <Sheet role="none">
      <GlassSwitch glass={glass} onChange={setGlass} />
      <TrashGlassContext.Provider value={glass}>
        {BEHIND.map(([wallpaper, title]) => (
          <Column key={wallpaper} role="none" className="gap-2">
            <Title role="heading">{title}</Title>
            <LargeRow wallpaper={wallpaper} />
          </Column>
        ))}
      </TrashGlassContext.Provider>
    </Sheet>
  );
};

export const Large = entry("Trash in the dock (T2884): large", () => <Around><LargePage /></Around>, { group: GROUP, size: "content" });

export const Sizes = entry("Trash in the dock (T2884): every size", () => {
  const { wallpaper } = useKnobs({ wallpaper: knob<WallpaperId>("warm", ["warm", "bright", "vivid", "night"]) });
  return (
    <Around>
      <Sheet role="none">
        <Title role="heading">At 48, 40, 32, 24 and 16 points: empty, full, and each under a held file</Title>
        {SIZES.map(tile => (
          <Line key={tile} role="none" className="gap-4">
            {STATES.map(state => <SmallDock key={state.key} isFull={state.isFull} isTarget={state.isTarget} wallpaper={wallpaper} tile={tile} />)}
          </Line>
        ))}
      </Sheet>
    </Around>
  );
}, { group: GROUP, size: "content" });
