// The icon grid (iconGrid.tsx) over made-up files:
// one to try (press the empty ground and move to draw a rectangle), then a selected item, the icons' sizes and widths. Every picture is painted in code.
import { useCallback, useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { decodedImage, Fakes, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { tiwi } from "@rouge-kit/style";
import { appWindow, file, fileImage, fileMusic, fileSpreadsheet, fileText, folder, folderLock, folderOpen, searchX, type Icon as IconData } from "@rouge-kit/icons";
import { approvedIconFakes, approvedIconFile } from "../canvas/approvedIcons.ts";
import { Column } from "./column.tsx";
import type { ItemEdit } from "./cellField.tsx";
import { IconGrid, type IconGridSize } from "./iconGrid.tsx";
import type { SweepBox } from "./useSweep.ts";
import { List } from "./list.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Button } from "./button.tsx";
import { EmptyState } from "./emptyState.tsx";

//
// Types.
//

/** A pixel's red, green and blue (0 to 255) at `x`, `y`, each from 0 to 1 across the picture. */
type Paint = (x: number, y: number) => readonly [number, number, number];
type Scene = "harbor" | "lighthouse" | "study" | "panorama" | "page" | "night";
interface FileItem {
  readonly id: string;
  readonly name: string;
  readonly icon: IconData;
  readonly tone: "secondary" | "accent" | "primary";
  readonly scene?: Scene;
  /** Still being copied here: it cannot be selected yet. */
  readonly isArriving?: boolean;
}

interface AppItem {
  readonly id: string;
  readonly name: string;
  readonly app: { readonly icon: AppIconFile | undefined };
  readonly isUninstalled?: boolean;
  readonly isLocked?: boolean;
}

//
// Constants.
//

const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const SCENES: Record<Scene, { readonly width: number; readonly height: number; readonly paint: Paint }> = {
  harbor: { width: 192, height: 128, paint: (x, y) => {
    const isSun = Math.hypot((x - 0.68) * 1.5, y - 0.5) < 0.16;
    if (y > 0.68) return Math.floor(y * 40 + x * 3) % 5 === 0 && Math.abs(x - 0.68) < 0.14 ? [236, 170, 110] : [28, 44, 84];
    return isSun ? [255, 226, 150] : [mix(72, 246, y / 0.68), mix(60, 148, y / 0.68), mix(130, 96, y / 0.68)];
  } },
  lighthouse: { width: 96, height: 192, paint: (x, y) => {
    if (y > 0.2 && Math.abs(x - 0.5) < 0.12 + y * 0.12) return Math.floor(y * 8) % 2 === 0 ? [214, 60, 52] : [244, 240, 232];
    return [mix(116, 196, y), mix(176, 222, y), 236];
  } },
  study: { width: 192, height: 192, paint: (x, y) => [mix(230, 40, x), mix(70, 190, y), mix(120, 220, (x + y) / 2)] },
  panorama: { width: 192, height: 48, paint: (x, y) => (y > 0.75 - 0.2 * Math.sin(x * 9) ? [46, 92, 70] : [mix(150, 240, x), mix(190, 214, x), 236]) },
  page: { width: 144, height: 192, paint: (x, y) => (y > 0.1 && y < 0.9 && Math.floor(y * 60) % 3 === 0 && x > 0.14 && x < (Math.floor(y * 20) % 4 === 3 ? 0.55 : 0.86) ? [176, 176, 180] : [252, 252, 252]) },
  night: { width: 192, height: 144, paint: (x, y) => ((Math.floor(x * 192) * 7 + Math.floor(y * 144) * 13) % 401 === 0 ? [220, 224, 240] : [12, 14, 24]) },
};

const FILES: readonly FileItem[] = [
  { id: "projects", name: "Projects", icon: folder, tone: "accent" },
  { id: "receipts", name: "Receipts and Invoices", icon: folder, tone: "accent" },
  { id: "travel", name: "Travel", icon: folder, tone: "accent" },
  { id: "archive", name: "Archive of Everything From the Old Laptop, Unsorted", icon: folder, tone: "accent" },
  { id: "harbor", name: "Harbor at Dusk.jpg", icon: fileImage, tone: "secondary", scene: "harbor" },
  { id: "lighthouse", name: "Lighthouse.png", icon: fileImage, tone: "secondary", scene: "lighthouse" },
  { id: "study", name: "Color Study.png", icon: fileImage, tone: "secondary", scene: "study" },
  { id: "panorama", name: "Valley Panorama, Stitched.tiff", icon: fileImage, tone: "secondary", scene: "panorama" },
  { id: "page", name: "Letter to the Landlord.pdf", icon: fileText, tone: "secondary", scene: "page" },
  { id: "night", name: "Night Sky.png", icon: fileImage, tone: "secondary", scene: "night" },
  { id: "scan", name: "Damaged Scan.png", icon: fileImage, tone: "secondary" },
  { id: "notes", name: "Meeting Notes.txt", icon: fileText, tone: "secondary" },
  { id: "figures", name: "Quarterly Figures and Forecast for the Northern Region, Final Version 3.xlsx", icon: fileSpreadsheet, tone: "secondary" },
  { id: "figures2", name: "Quarterly Figures and Forecast for the Northern Region, Final Version 4.xlsx", icon: fileSpreadsheet, tone: "secondary" },
  { id: "theme", name: "Opening Theme.mp3", icon: fileMusic, tone: "secondary" },
  { id: "sketch", name: "Sketchbook", icon: appWindow, tone: "primary" },
  { id: "backup", name: "backup_2026-12-21T23-59-59_full_system_snapshot.tar.zst", icon: file, tone: "secondary", isArriving: true },
  { id: "readme", name: "README", icon: file, tone: "secondary" },
];
// A large folder: the same files, over and over, under names of their own.
const MANY: readonly FileItem[] = Array.from({ length: 12_000 }, (_, i) => {
  const f = FILES[i % FILES.length]!, round = Math.floor(i / FILES.length);
  return round === 0 ? f : { ...f, id: `${f.id}-${round}`, name: `${round} ${f.name}` };
});

// Two made-up icons beside ours: a full square, and one that is round.
const FLAT_SQUARE: DecodedPixels = { width: 32, height: 32, rgba: new Uint8Array(32 * 32 * 4).map((_, i) => [40, 120, 90, 255][i % 4]!) };
const DISC: DecodedPixels = { width: 32, height: 32, rgba: new Uint8Array(32 * 32 * 4).map((_, i) => [190, 80, 50, Math.hypot((Math.floor(i / 4) % 32) - 15.5, Math.floor(i / 128) - 15.5) < 14 ? 255 : 0][i % 4]!) };
const made = (file: string): AppIconFile => ({ folder: "made", file, stamp: "1" });
const APPS: readonly AppItem[] = [
  { id: "files", name: "Files", app: { icon: approvedIconFile("Files") } },
  { id: "terminal", name: "Terminal", app: { icon: approvedIconFile("Terminal") } },
  { id: "square", name: "Full Square", app: { icon: made("square") } },
  { id: "disc", name: "Round", app: { icon: made("disc") } },
  { id: "bare", name: "An App With No Icon", app: { icon: undefined } },
  { id: "mail", name: "Mail", app: { icon: approvedIconFile("Mail") }, isUninstalled: true },
  { id: "music", name: "Music", app: { icon: approvedIconFile("Music") }, isUninstalled: true },
  { id: "removedBare", name: "Removed, No Icon", app: { icon: undefined }, isUninstalled: true },
  { id: "locked", name: "Disabled", app: { icon: approvedIconFile("Files") }, isLocked: true },
];

const Rename = command("file.rename", { title: "Rename" });
const KEYMAP = defineShortcuts([Rename], { "file.rename": "Enter" });

const NOTHING = () => {};

/** An edit held still. */
const stillEdit = (item: string, text: string, error?: string): ItemEdit =>
  ({ item, label: "Name", text, initialSelection: stem(text), error, onCommit: NOTHING, onCancel: NOTHING });
/** The name without its ending. */
function stem(name: string) {
  const dot = name.lastIndexOf(".");
  return { start: 0, end: dot > 0 ? dot : name.length };
}

const SIZES = [{ value: "48", label: "48" }, { value: "64", label: "64" }, { value: "96", label: "96" }] as const;
const COUNTS = [{ value: "few", label: "18" }, { value: "many", label: "12,000" }] as const;

//
// Props.
//

interface FileGridProps {
  readonly items?: readonly FileItem[];
  readonly iconSize?: IconGridSize;
  readonly defaultSelected?: readonly string[];
  readonly forceState?: readonly ForcedState[];
  readonly forcedSweep?: SweepBox;
  readonly testID: string;
  readonly edit?: ItemEdit;
  readonly selected?: readonly string[];
  readonly onSelectionChange?: (keys: string[]) => void;
  readonly onOpen?: (keys: string[]) => void;
}

interface RenameKeyProps {
  readonly isEnabled: boolean;
  readonly onRename: () => void;
}

interface EditStillProps {
  readonly caption: string;
  readonly edit: ItemEdit;
}

//
// Style.
//

const Screen = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Choices = tiwi(Row)`
  items-center
  gap-4
  p-3
  border-b
  border-line-1
`;

const Choice = tiwi(Row)`
  items-center
  gap-controls
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Foot = tiwi(Row)`
  shrink-0
  px-3
  py-2
  border-t
  border-line-1
`;

const Cases = tiwi(Row)`
  flex-wrap
  gap-4
  w-[1196px]
`;

const Labeled = tiwi(Column)`
  gap-2
`;

const Pane = tiwi(Column)`
  bg-surface-1
  border-hairline
  border-line-1
  rounded-lg
  corner-continuous
  overflow-hidden
`;

const EmptyBox = tiwi(Column)`
  w-[344px]
  h-[260px]
  border-hairline
  border-line-1
  bg-surface-1
`;

const Empties = tiwi(Row)`
  gap-4
`;

//
// Component.
//

/** What an app keeps of the pictures its decoder has handed over, by scene. */
function usePictures(): ReadonlyMap<Scene, DecodedImage> {
  return useMemo(() => {
    const pictures = new Map<Scene, DecodedImage>();
    for (const [scene, { width, height, paint }] of Object.entries(SCENES)) {
      const rgba = new Uint8Array(width * height * 4);
      for (let i = 0; i < width * height; i++) {
        rgba.set([...paint(((i % width) + 0.5) / width, (Math.floor(i / width) + 0.5) / height).map(Math.round), 255], i * 4);
      }
      const made = decodedImage({ width, height, rgba });
      if (made.kind === "decoded") {
        pictures.set(scene as Scene, made.image);
      }
    }
    return pictures;
  }, []);
}

const keyOf = (f: FileItem) => f.id;
const titleOf = (f: FileItem) => f.name;
const iconOf = (f: FileItem) => f.icon;
const toneOf = (f: FileItem) => f.tone;
const isArriving = (f: FileItem) => !!f.isArriving;

const appOf = (a: AppItem) => a.app;
const appName = (a: AppItem) => a.name;
const appGlyph = () => appWindow;
const isUninstalled = (a: AppItem) => !!a.isUninstalled;
const appSaid = (a: AppItem) => (a.isUninstalled ? "Uninstalled, data kept" : undefined);
const isLockedApp = (a: AppItem) => !!a.isLocked;

const FileGrid: FC<FileGridProps> = props => {
  const { items = FILES, iconSize, defaultSelected, selected, edit, forceState, forcedSweep, testID, onSelectionChange, onOpen } = props;
  const pictures = usePictures();
  const picture = useCallback((f: FileItem) => (f.scene ? pictures.get(f.scene) : undefined), [pictures]);

  return (
    <IconGrid
      label="Files"
      items={items}
      itemKey={keyOf}
      title={titleOf}
      icon={iconOf}
      isIconFilled
      iconTone={toneOf}
      picture={picture}
      isDisabled={isArriving}
      iconSize={iconSize}
      defaultSelected={defaultSelected}
      selected={selected}
      edit={edit}
      forceState={forceState}
      forcedSweep={forcedSweep}
      testID={testID}
      onSelectionChange={onSelectionChange}
      onOpen={onOpen}
    />
  );
};

const Trial: FC = () => {
  const [size, setSize] = useState<(typeof SIZES)[number]["value"]>("64");
  const [count, setCount] = useState<(typeof COUNTS)[number]["value"]>("few");
  const [selection, setSelection] = useState<readonly string[]>([]);
  const [opened, setOpened] = useState<string | undefined>(undefined);

  return (
    <Screen>
      <Choices role="none">
        <Choice role="group"><Caption>Icon Size</Caption><SegmentedControl label="Icon Size" options={[...SIZES]} value={size} size="small" testID="ig-size" onChange={setSize} /></Choice>
        <Choice role="group"><Caption>Files</Caption><SegmentedControl label="Files" options={[...COUNTS]} value={count} size="small" testID="ig-count" onChange={setCount} /></Choice>
      </Choices>
      <FileGrid
        // The icons' size is fixed for a grid's life.
        key={size}
        items={count === "few" ? FILES : MANY}
        iconSize={Number(size) as IconGridSize}
        testID="ig"
        onSelectionChange={setSelection}
        onOpen={(keys) => setOpened(keys[0])}
      />
      <Foot role="none"><Caption testID="ig-foot">{`${selection.length} selected, last opened: ${opened ?? "none"}`}</Caption></Foot>
    </Screen>
  );
};

const RenameKey: FC<RenameKeyProps> = props => {
  const { isEnabled, onRename } = props;
  useCommandHandler(Rename, onRename, { isEnabled });
  return null;
};

const EditTrial: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [items, setItems] = useState(FILES);
  const [selected, setSelected] = useState<readonly string[]>(["lighthouse"]);
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const [problem, setProblem] = useState<string | undefined>(undefined);
  const item = items.find(({ id }) => id === editing);

  const end = () => {
    setEditing(undefined);
    setProblem(undefined);
  };
  const edit: ItemEdit | undefined = item && {
    item: item.id,
    label: "Name",
    text: item.name,
    initialSelection: stem(item.name),
    error: problem,
    onChange: () => setProblem(undefined),
    onCommit: name => {
      const isTaken = items.some(other => other.id !== item.id && other.name.toLowerCase() === name.toLowerCase());
      if (name.trim() === "" || isTaken) {
        setProblem(isTaken ? "Name already in use." : "A name cannot be empty.");
        return;
      }
      setItems(items.map(other => (other.id === item.id ? { ...item, name } : other)));
      end();
    },
    onCancel: end,
  };

  return (
    <CommandWindow registry={registry}>
      <RenameKey isEnabled={selected.length === 1 && !edit} onRename={() => setEditing(selected[0])} />
      <Labeled role="group">
        <Caption>Select One and Press Return</Caption>
        <Pane role="none" style={{ w: 560, h: 430 }}>
          <FileGrid items={items} selected={selected} edit={edit} testID="ige" onSelectionChange={setSelected} />
        </Pane>
      </Labeled>
    </CommandWindow>
  );
};

const EditStill: FC<EditStillProps> = props => {
  const { caption, edit } = props;

  return (
    <Labeled role="group">
      <Caption>{caption}</Caption>
      <Pane role="none" style={{ w: 300, h: 180 }}>
        <FileGrid items={[FILES.find(({ id }) => id === edit.item)!, FILES[9]!]} selected={[edit.item]} edit={edit} forceState={["focus"]} testID={`ige-${caption}`} />
      </Pane>
    </Labeled>
  );
};

//
// Entries.
//

export const Grid = entry("Icon grid", () => <Trial />, { group: "Components/Icon Grid", size: [900, 640], padding: 0 });

export const Selected = entry("Icon grid: a selected item", () => (
  <Preview>
    <Cases role="none">
      {([true, false] as const).map((isFocused) => (
        <Labeled key={String(isFocused)} role="none">
          <Caption>{isFocused ? "With the Focus" : "Without the Focus"}</Caption>
          <Pane role="none" style={{ w: 590, h: 430 }}>
            <FileGrid items={FILES.slice(3)} defaultSelected={["archive", "lighthouse", "scan", "figures"]} forceState={isFocused ? ["focus"] : undefined} testID={`igl-${isFocused ? "focused" : "unfocused"}`} />
          </Pane>
        </Labeled>
      ))}
    </Cases>
  </Preview>
), { group: "Components/Icon Grid", size: "content" });

export const Sizes = entry("Icon grid: sizes", () => (
  <Cases role="none">
    {([48, 64, 96] as const).map((iconSize) => (
      <Labeled key={iconSize} role="none">
        <Caption>{`Icons of ${iconSize} pt`}</Caption>
        <Pane role="none" style={{ w: 1196, h: 300 }}>
          <FileGrid iconSize={iconSize} defaultSelected={["travel"]} testID={`igs-${iconSize}`} />
        </Pane>
      </Labeled>
    ))}
  </Cases>
), { group: "Components/Icon Grid", size: "content" });

export const Widths = entry("Icon grid: widths and long names", () => (
  <Cases role="none">
    {([250, 400, 510] as const).map((w) => (
      <Labeled key={w} role="none">
        <Caption>{`${w} pt Wide`}</Caption>
        <Pane role="none" style={{ w, h: 560 }}>
          <FileGrid defaultSelected={["figures"]} testID={`igw-${w}`} />
        </Pane>
      </Labeled>
    ))}
  </Cases>
), { group: "Components/Icon Grid", size: "content" });

// A rectangle being drawn from the empty ground: what it touches is selected (useSweep.ts). Held
// still here; draw one in the first entry.
export const Sweep = entry("Icon grid: selecting with a rectangle", () => (
  <Preview>
    <Cases role="none">
      {([true, false] as const).map((isFocused) => (
        <Labeled key={String(isFocused)} role="none">
          <Caption>{isFocused ? "With the Keyboard" : "In a Window Behind"}</Caption>
          <Pane role="none" style={{ w: 640, h: 400 }}>
            <FileGrid defaultSelected={["receipts", "travel", "archive", "lighthouse", "study", "panorama"]} forcedSweep={[200, 80, 300, 170]}
              forceState={isFocused ? ["focus"] : undefined} testID={`igs-${isFocused}`} />
          </Pane>
        </Labeled>
      ))}
    </Cases>
  </Preview>
), { group: "Components/Icon Grid", size: "content" });

// The three cases of a folder (T2440): empty, a search with no matches, one that could not be read.
export const GridEmpty = entry("Icon grid: empty, no matches, failed", () => (
  <Empties>
    <EmptyBox>
      <IconGrid label="Receipts" items={[] as FileItem[]} itemKey={f => f.id} title={f => f.name} icon={f => f.icon} emptyContent={<EmptyState title="This Folder Is Empty" icon={folderOpen} />} />
    </EmptyBox>
    <EmptyBox>
      <IconGrid label="Results" items={[] as FileItem[]} itemKey={f => f.id} title={f => f.name} icon={f => f.icon} emptyContent={
        <EmptyState title="No Matching Items" icon={searchX}>
          <Button onPress={() => {}}>Clear Search</Button>
        </EmptyState>
      } />
    </EmptyBox>
    <EmptyBox>
      <IconGrid label="Documents" items={[] as FileItem[]} itemKey={f => f.id} title={f => f.name} icon={f => f.icon} emptyContent={
        <EmptyState title="Can’t Open This Folder" description="You don’t have permission to open this folder." icon={folderLock}>
          <Button variant="primary" onPress={() => {}}>Try Again</Button>
        </EmptyState>
      } />
    </EmptyBox>
  </Empties>
), { group: "Components/Icon Grid", size: [1112, 308], padding: 24 });

export const Editing = entry("Icon grid: a name being edited", () => (
  <Cases role="none">
    <EditTrial />
    <Preview>
      <Cases role="none" className="w-[616px]">
        <EditStill caption="Open" edit={stillEdit("lighthouse", "Lighthouse.png")} />
        <EditStill caption="Refused" edit={stillEdit("lighthouse", "Harbor at Dusk.jpg", "Name already in use.")} />
        <EditStill caption="A Long Name" edit={stillEdit("panorama", "Valley Panorama, Stitched.tiff")} />
        <Labeled role="group">
          <Caption>A List Row</Caption>
          <Pane role="none" style={{ w: 300, h: 180 }}>
            <List label="Files" testID="ige-rows" selected={["b"]} forceState={["focus"]} edit={stillEdit("b", "Garden plan.pdf")}
              items={[{ id: "a", title: "Book list.txt", icon: fileText }, { id: "b", title: "Garden plan.pdf", icon: fileText }, { id: "c", title: "Packing.txt", icon: fileText }]} />
          </Pane>
        </Labeled>
      </Cases>
    </Preview>
  </Cases>
), { group: "Components/Icon Grid", size: "content", padding: 24 });

// Installed apps as icons (T3248): the app's icon in our shape and shadow, the plate for one with
// none, and paler for one that is uninstalled, selected or not. A screen reader hears the words of
// `description`, which are not drawn.
export const Apps = entry("Icon grid: apps", () => (
  <Fakes fakes={approvedIconFakes({ square: FLAT_SQUARE, disc: DISC })}>
    <Preview>
      <Cases role="none">
        {([64, 96] as const).map((iconSize) => (["light", "dark"] as const).map((appearance) => (
          <Labeled key={`${iconSize}-${appearance}`} role="none">
            <Caption>{`Icons of ${iconSize} pt, ${appearance}`}</Caption>
            <Pane role="none" appearance={appearance} style={{ w: 590, h: iconSize === 64 ? 400 : 500 }}>
              <IconGrid label="Apps" items={APPS} itemKey={(a) => a.id} title={appName} icon={appGlyph} app={appOf} isAbsent={isUninstalled} description={appSaid}
                isDisabled={isLockedApp} iconSize={iconSize} defaultSelected={["terminal", "mail"]} forceState={["focus"]} testID={`iga-${iconSize}-${appearance}`} />
            </Pane>
          </Labeled>
        )))}
      </Cases>
    </Preview>
  </Fakes>
), { group: "Components/Icon Grid", size: "content" });
