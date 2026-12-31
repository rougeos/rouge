// The Trash in the dock (T2884), for a design round: the real bar over made-up apps, a made-up folder and
// made-up files. Nothing here touches a real file. The question before emptying is a stand-in: Files asks
// it (T2885).
import { useState, type FC, type ReactNode } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { AppIcon, Button, Column, Dialog, Draggable, FileIcon, FolderIcon, Preview, Row, TrashIcon, type FileIconProps, type TrashIdea } from "@rouge-kit/components";
import { fake, Fakes, within, type DragEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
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

const IDEAS: readonly (readonly [TrashIdea, string])[] = [["bin", "A: Bin"], ["basket", "B: Basket"], ["swing", "C: Swing Lid"]];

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

/** Of the sheet of ideas, wide enough for five pictures at the dock's size. */
const SHEET_BOX = 320;

const nothing = () => {};

//
// Props.
//

interface TryItProps {
  readonly idea: TrashIdea;
  readonly isInitiallyFull: boolean;
  readonly size: DockSize;
  readonly amount: Amount;
  readonly wallpaper: WallpaperId;
}

interface SheetRowProps {
  readonly wallpaper: WallpaperId;
  readonly size: number;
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
// and to the left of the pointer, so that the lid that lifts is seen.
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
  bg-chrome
  p-6
  gap-5
`;

const Titles = tiwi(Row)`
  gap-4
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Plank = tiwi(Row)`
  absolute
  items-center
  justify-center
  gap-1
  rounded-[20px]
  corner-continuous
  bg-chrome
  shadow-menu
`;

//
// Component.
//

const Around: FC<{ readonly children: ReactNode }> = props => {
  const { children } = props;
  return <Fakes fakes={[...approvedIconFakes()]}>{children}</Fakes>;
};

const TryIt: FC<TryItProps> = props => {
  const { idea, isInitiallyFull, size, amount, wallpaper } = props;
  const [count, setCount] = useState(isInitiallyFull ? 3 : 0);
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
    setCount(isInitiallyFull ? 3 : 0);
    setGone([]);
    setHeld(undefined);
    setNote(undefined);
    setIsAsking(false);
    setTimes(undefined);
  };

  return (
    <Fakes
      fakes={[
        fake(useDockApps, () => ({ apps, minimized, movingApp: undefined, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onMove: nothing, onKeep: nothing, onDismiss: nothing, onQuit: nothing, onForceQuit: nothing })),
        fake(useDockFolders, () => ({ folders: [downloads], onOpenItem: nothing, onOpenFolder: nothing, onView: nothing, onRemove: nothing })),
        fake(useDockKeys, () => ({ times })),
        fake(useDockTrash, () => ({
          trash: { idea, isFull: count > 0, count, isTarget },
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
                isDestructive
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

/** One wallpaper, one tile size: each idea, empty, full and held over, beside the folder and two apps. */
const SheetRow: FC<SheetRowProps> = props => {
  const { wallpaper, size } = props;
  const drawn = size * DRAWN;
  const w = SHEET_BOX, h = size + 40;

  return (
    <Titles role="none">
      {IDEAS.map(([idea]) => (
        <Screen key={idea} role="none" style={{ w, h, radius: 10 }}>
          <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={w} h={h} /></Fill>
          <Plank role="none" style={{ abs: [8, 8], w: w - 16, h: h - 16 }}>
            <AppIcon icon={approvedIconFile("Photos")} size={drawn} />
            <FolderIcon kind="downloads" size={drawn} />
            <TrashIcon idea={idea} size={drawn} isFull={false} />
            <TrashIcon idea={idea} size={drawn} isFull />
            <TrashIcon idea={idea} size={drawn} isFull={false} isOpen />
          </Plank>
        </Screen>
      ))}
    </Titles>
  );
};

//
// Entries.
//

export const Try = entry("Trash in the dock (T2884): try it", () => {
  const { idea, trash, size, items, wallpaper } = useKnobs({
    idea: knob<TrashIdea>("bin", ["bin", "basket", "swing"]),
    trash: knob<"empty" | "full">("empty", ["empty", "full"]),
    size: knob<DockSize>("regular", ["regular", "small"]),
    items: knob<Amount>("many", ["few", "many"]),
    wallpaper: knob<WallpaperId>("warm", ["warm", "bright", "night"]),
  });
  return (
    <Around>
      <TryIt key={`${trash}-${items}`} idea={idea} isInitiallyFull={trash === "full"} size={size} amount={items} wallpaper={wallpaper} />
    </Around>
  );
}, { group: GROUP, size: "content" });

export const Ideas = entry("Trash in the dock (T2884): the three ideas", () => (
  <Around>
    <Sheet role="none">
      <Titles role="none">
        {IDEAS.map(([idea, title]) => <Title key={idea} role="heading" style={{ w: SHEET_BOX }}>{title}</Title>)}
      </Titles>
      <Words role="none">In each box: an app, the Downloads folder, then the Trash empty, full, and with a file held over it.</Words>
      {[48, 40, 24, 16].map(size => <SheetRow key={`bright-${size}`} wallpaper="bright" size={size} />)}
      {[48, 40].map(size => <SheetRow key={`night-${size}`} wallpaper="night" size={size} />)}
    </Sheet>
  </Around>
), { group: GROUP, size: "content" });
