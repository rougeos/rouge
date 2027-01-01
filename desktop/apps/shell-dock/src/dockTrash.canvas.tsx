// The Trash in the dock (T2884), for a design round: the real bar over made-up apps, a made-up folder and
// made-up files. Nothing here touches a real file. The question before emptying is a stand-in: Files asks
// it (T2885).
import { useState, type FC, type ReactNode } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { AppIcon, Button, Column, Dialog, Draggable, FileIcon, FolderIcon, Preview, Row, SegmentedControl, TrashIcon, type FileIconProps, type TrashFront } from "@rouge-kit/components";
import { fake, Fakes, Image, within, type DragEvent } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";
import { tiwi } from "@rouge-kit/style";
import photosDrawing from "../../../../kit/design/app-icons/com.rougeos.Photos.svg?raw";
import settingsDrawing from "../../../../kit/design/app-icons/com.rougeos.Settings.svg?raw";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS, type WallpaperId } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockBar } from "./dockBar.tsx";
import { DRAWN, EDGE, layoutDock, metricsFor, surfaceHeight, type DockSize } from "./dockGeometry.ts";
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

//
// Constants.
//

const GROUP = "Desktop/Dock";
const WIDTH = 1040, HEIGHT = 600;
/** The made-up window of files, and the places of its files in the screen. */
const WINDOW = [40, 40, 420, 190] as const;
const FILE = [120, 110] as const;
const PLACES: readonly (readonly [number, number])[] = [[56, 96], [186, 96], [316, 96]];

const FILES: readonly MadeUpFile[] = [{ name: "Old notes.txt", kind: "text" }, { name: "Poster draft.png", kind: "image" }, { name: "Invoice.pdf", kind: "pdf" }];

/** The pick first: as the large page names them, and as the switch does. */
const VERSION_OPTIONS = [{ value: "frosted" as const, label: "1: Frosted" }, { value: "grooved" as const, label: "2: With Grooves" }];
const VERSIONS: readonly (readonly [TrashFront, string])[] = [["frosted", "1: Frosted (our pick)"], ["grooved", "2: With grooves"]];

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

/** Of the page with the large ones: a large tile, and the space between two. All six fit beside the
 *  thread in a window of 1440 points. */
const LARGE = 144, LARGE_GAP = 20;
/** The made-up pictures of apps are too small for it, so here they are drawn from their own files. */
const largeApp = (drawing: string) => ({ pixels: drawOwnSvg(drawing, Math.round(LARGE * DRAWN * 2)) });
/** One wallpaper of the page with every size, and the sizes of a tile: the two that a person chooses, and
 *  those of a dock that holds more than fits. */
const SPOT = 368;
const SIZES: readonly number[] = [48, 40, 32, 24, 16];

const nothing = () => {};

//
// Props.
//

interface TryItProps {
  readonly size: DockSize;
  readonly amount: Amount;
  readonly wallpaper: WallpaperId;
}

interface LargeRowProps {
  readonly front: TrashFront;
}

interface SmallDockProps {
  readonly front: TrashFront;
  readonly isFull: boolean;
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
  bg-chrome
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

const Held = tiwi(Draggable)`
  absolute
`;

// While it is dragged it is drawn as a drag's picture: small, seen through, without its name, and up
// and to the left of the pointer, so that the Trash under it is seen.
const Sheaf = tiwi(Column)`
  size-full
  items-center
  justify-center
  gap-1

  ${{
    held: `
      opacity-60
      items-start
      justify-start
    `,
  }}
`;

const Name = tiwi.text`
  text-xs
  text-primary
  truncate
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

const TryIt: FC<TryItProps> = props => {
  const { size, amount, wallpaper } = props;
  const [front, setFront] = useState<TrashFront>("frosted");
  const [count, setCount] = useState(0);
  const [gone, setGone] = useState<readonly string[]>([]);
  const [held, setHeld] = useState<{ readonly name: string; readonly place: readonly [number, number] }>();
  const [isAsking, setIsAsking] = useState(false);
  const [note, setNote] = useState<string>();
  // The compositor brings the keyboard to the dock with Control-F3; here a button stands for that key.
  const [times, setTimes] = useState<number>();

  const apps = amount === "few" ? FEW : MANY;
  const minimized = amount === "few" ? [] : MINIMIZED;

  // Where the bar puts the Trash: its last item. The same sum as dockBar.tsx.
  const keys = ["launcher", "separator", ...apps.map(({ id }) => id), "end-separator", "folder", ...minimized.map(({ window }) => `window-${window}`), "trash"];
  const metrics = metricsFor(size, keys, WIDTH);
  const layout = layoutDock(keys, metrics);
  const height = surfaceHeight(size);
  const left = Math.floor((WIDTH - layout.width) / 2) + layout.starts.get("trash")!;
  const top = HEIGHT - height + (height - EDGE - layout.height) + metrics.inset;

  // The middle of what is held is over the Trash, or near it.
  const isOver = ([x, y]: readonly [number, number]) => {
    const cx = x + FILE[0] / 2, cy = y + FILE[1] / 2;
    return cx > left - 30 && cx < left + metrics.tile + 30 && cy > top - 40;
  };

  const drag = (name: string) => (e: DragEvent) => {
    const place = [e.placed[0], e.placed[1]] as const;
    if (e.phase !== "up" && !e.isCanceled) {
      setHeld({ name, place });
      return;
    }
    setHeld(undefined);
    if (!e.isCanceled && isOver(place)) {
      setGone([...gone, name]);
      setCount(count + 1);
      setNote(`“${name}” went to the Trash.`);
    }
  };

  const isTarget = held !== undefined && isOver(held.place);
  const startOver = () => {
    setCount(0);
    setGone([]);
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
          trash: { front, isFull: count > 0, count, isTarget },
          onOpenTrash: () => setNote("Files would open here, showing what is in the Trash."),
          onEmptyTrash: () => setIsAsking(true),
        })),
      ]}
    >
      <Screen role="none" style={{ w: WIDTH, h: HEIGHT }}>
        <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={WIDTH} h={HEIGHT} /></Fill>
        <FilesWindow role="none" style={{ abs: [WINDOW[0], WINDOW[1]], w: WINDOW[2], h: WINDOW[3] }} />
        <Heading role="heading" style={{ abs: [WINDOW[0] + 16, WINDOW[1] + 14] }}>Documents (made up)</Heading>
        <Note role="none" style={{ abs: [500, 40], w: 300 }}>
          <Words role="status">{note ?? "Drag a file onto the Trash. Press the Trash to open it. Right-click it to empty it."}</Words>
          <SegmentedControl label="Version" options={VERSION_OPTIONS} value={front} testID="version" onChange={setFront} />
          <SegmentedControl label="What is in the Trash" options={[{ value: "empty", label: "Empty" }, { value: "full", label: "Full" }]} value={count > 0 ? "full" : "empty"} testID="amount" onChange={value => setCount(value === "full" ? 3 : 0)} />
          <Row role="none" className="gap-controls">
            <Button size="small" testID="keyboard" onPress={() => setTimes((times ?? 0) + 1)}>Use the Keyboard (Control-F3)</Button>
            <Button size="small" testID="start-over" onPress={startOver}>Start Over</Button>
          </Row>
        </Note>
        <Bottom role="none" style={{ abs: [0, HEIGHT - height], w: WIDTH, h: height }}>
          <DockBar size={size} isHiding={false} testID="dock" onHide={nothing} />
        </Bottom>
        {FILES.filter(({ name }) => !gone.includes(name)).map(file => (
          <Held key={file.name} label={file.name} place={held?.name === file.name ? held.place : PLACES[FILES.indexOf(file)]!} constraints={[within("parent")]} testID={`file-${file.kind}`} style={{ w: FILE[0], h: FILE[1] }} onDrag={drag(file.name)}>
            <Sheaf role="none" $held={held?.name === file.name}>
              <FileIcon kind={file.kind} size={held?.name === file.name ? 40 : 64} />
              {held?.name === file.name ? undefined : <Name role="none">{file.name}</Name>}
            </Sheaf>
          </Held>
        ))}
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

/** An app, a folder, a file, the Trash empty and full, and another app, each in a large tile. */
const LargeRow: FC<LargeRowProps> = props => {
  const { front } = props;
  const size = LARGE * DRAWN;
  const icons: readonly (readonly [string, ReactNode])[] = [
    ["photos", <Image source={largeApp(photosDrawing)} isDecorative style={{ w: size, h: size }} />],
    ["folder", <FolderIcon size={size} />],
    ["empty", <TrashIcon front={front} size={size} isFull={false} />],
    ["full", <TrashIcon front={front} size={size} isFull />],
    ["file", <FileIcon kind="text" size={size} />],
    ["settings", <Image source={largeApp(settingsDrawing)} isDecorative style={{ w: size, h: size }} />],
  ];

  return <Line role="none" style={{ gap: LARGE_GAP }}>{icons.map(([key, icon]) => <Tile key={key} role="none" style={{ w: LARGE, h: LARGE }}>{icon}</Tile>)}</Line>;
};

/** The real dock over one wallpaper, in a room so wide that its tiles are `tile` large. */
const SmallDock: FC<SmallDockProps> = props => {
  const { front, isFull, wallpaper, tile } = props;
  const keys = ["launcher", "separator", ...FEW.map(({ id }) => id), "end-separator", "folder", "trash"];
  const size: DockSize = tile === 40 ? "small" : "regular";
  let w = SPOT;
  while (metricsFor(size, keys, w).tile > tile) {
    w -= 1;
  }
  const surface = surfaceHeight(size), h = tile + 2 * Math.round(tile / 4) + 2 * EDGE;

  return (
    <Fakes fakes={[...dockFakes(FEW, []), fake(useDockKeys, () => ({ times: undefined })), fake(useDockTrash, () => ({ trash: { front, isFull, count: isFull ? 3 : 0, isTarget: false }, onOpenTrash: nothing, onEmptyTrash: nothing }))]}>
      <Screen role="none" style={{ w: SPOT, h, radius: 10 }}>
        <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SPOT} h={h} /></Fill>
        <Bottom role="none" style={{ abs: [Math.floor((SPOT - w) / 2), h - surface], w, h: surface }}>
          <DockBar size={size} isHiding={false} testID={`dock-${wallpaper}-${tile}-${isFull ? "full" : "empty"}`} onHide={nothing} />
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
    size: knob<DockSize>("regular", ["regular", "small"]),
    items: knob<Amount>("many", ["few", "many"]),
    wallpaper: knob<WallpaperId>("warm", ["warm", "bright", "vivid", "night"]),
  });
  return (
    <Around>
      <TryIt key={items} size={size} amount={items} wallpaper={wallpaper} />
    </Around>
  );
}, { group: GROUP, size: "content" });

export const Large = entry("Trash in the dock (T2884): large", () => (
  <Around>
    <Sheet role="none">
      {VERSIONS.map(([front, title]) => (
        <Column key={front} role="none" className="gap-5">
          <Title role="heading">{title}</Title>
          <LargeRow front={front} />
        </Column>
      ))}
    </Sheet>
  </Around>
), { group: GROUP, size: "content" });

export const Sizes = entry("Trash in the dock (T2884): every size", () => {
  const { wallpaper } = useKnobs({ wallpaper: knob<WallpaperId>("warm", ["warm", "bright", "vivid", "night"]) });
  const [front, setFront] = useState<TrashFront>("frosted");
  return (
    <Around>
      <Sheet role="none">
        <Line role="none" className="gap-4">
          <SegmentedControl label="Version" options={VERSION_OPTIONS} value={front} testID="version" onChange={setFront} />
          <Title role="heading">The dock at 48, 40, 32, 24 and 16 points: the Trash empty and full</Title>
        </Line>
        {SIZES.map(tile => (
          <Line key={tile} role="none" className="gap-4">
            {[false, true].map(isFull => <SmallDock key={String(isFull)} front={front} isFull={isFull} wallpaper={wallpaper} tile={tile} />)}
          </Line>
        ))}
      </Sheet>
    </Around>
  );
}, { group: GROUP, size: "content" });
