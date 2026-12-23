// The icon grid (iconGrid.tsx) over made-up files, for the design round of Files' large icon view:
// one to try, and the choices put to the owner side by side. Every picture is painted in code.
import { useCallback, useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { decodedImage, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { appWindow, file, fileImage, fileMusic, fileSpreadsheet, fileText, folder, type Icon as IconData } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { IconGrid, type IconGridSelectedLook, type IconGridSize } from "./iconGrid.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import type { SelectionLook } from "./selection-look.ts";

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
type NameCut = "end" | "middle";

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

const SIZES = [{ value: "48", label: "48" }, { value: "64", label: "64" }, { value: "96", label: "96" }] as const;
const SELECTED = [{ value: "item", label: "Whole Item" }, { value: "parts", label: "Icon and Name" }] as const;
const LOOKS = [{ value: "fill", label: "Gray" }, { value: "accent", label: "Accent" }, { value: "tint", label: "Tint" }] as const;
const CUTS = [{ value: "end", label: "At the End" }, { value: "middle", label: "In the Middle" }] as const;
const COUNTS = [{ value: "few", label: "18" }, { value: "many", label: "12,000" }] as const;

const LOOK_CASES = [
  { selectedLook: "item", look: "fill", caption: "The Whole Item, Gray" },
  { selectedLook: "parts", look: "fill", caption: "The Icon and the Name, Gray" },
  { selectedLook: "item", look: "accent", caption: "The Whole Item, Accent While It Has the Focus" },
  { selectedLook: "parts", look: "accent", caption: "The Icon and the Name, Accent While It Has the Focus" },
] as const;

//
// Props.
//

interface FileGridProps {
  readonly items?: readonly FileItem[];
  readonly iconSize?: IconGridSize;
  readonly selectedLook?: IconGridSelectedLook;
  readonly look?: SelectionLook;
  readonly nameCut?: NameCut;
  readonly defaultSelected?: readonly string[];
  readonly forceState?: readonly ForcedState[];
  readonly testID: string;
  readonly onSelectionChange?: (keys: string[]) => void;
  readonly onOpen?: (keys: string[]) => void;
  readonly onItemsInView?: (keys: readonly string[]) => void;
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
  items-end
  gap-4
  p-3
  border-b
  border-line-1
`;

const Choice = tiwi(Column)`
  gap-1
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

/** A stand-in for a cut in the middle, by a count of characters, to judge the look of one: the
 *  library cuts a text at its end only. */
const cutInMiddle = (name: string) => (name.length <= 26 ? name : `${name.slice(0, 12).trimEnd()}…${name.slice(-9).trimStart()}`);

const keyOf = (f: FileItem) => f.id;
const iconOf = (f: FileItem) => f.icon;
const toneOf = (f: FileItem) => f.tone;
const isArriving = (f: FileItem) => !!f.isArriving;

const FileGrid: FC<FileGridProps> = props => {
  const { items = FILES, iconSize, selectedLook, look, nameCut = "end", defaultSelected, forceState, testID, onSelectionChange, onOpen, onItemsInView } = props;
  const pictures = usePictures();
  const title = useCallback((f: FileItem) => (nameCut === "middle" ? cutInMiddle(f.name) : f.name), [nameCut]);
  const picture = useCallback((f: FileItem) => (f.scene ? pictures.get(f.scene) : undefined), [pictures]);

  return (
    <IconGrid
      label="Files"
      items={items}
      itemKey={keyOf}
      title={title}
      icon={iconOf}
      isIconFilled
      iconTone={toneOf}
      picture={picture}
      isDisabled={isArriving}
      iconSize={iconSize}
      selectedLook={selectedLook}
      look={look}
      defaultSelected={defaultSelected}
      forceState={forceState}
      testID={testID}
      onSelectionChange={onSelectionChange}
      onOpen={onOpen}
      onItemsInView={onItemsInView}
    />
  );
};

const Trial: FC = () => {
  const [size, setSize] = useState<(typeof SIZES)[number]["value"]>("64");
  const [selectedLook, setSelectedLook] = useState<IconGridSelectedLook>("item");
  const [look, setLook] = useState<SelectionLook>("accent");
  const [nameCut, setNameCut] = useState<NameCut>("end");
  const [count, setCount] = useState<(typeof COUNTS)[number]["value"]>("few");
  const [selection, setSelection] = useState<readonly string[]>([]);
  const [opened, setOpened] = useState<string | undefined>(undefined);
  const [inView, setInView] = useState(0);

  return (
    <Screen>
      <Choices role="none">
        <Choice role="none"><Caption>Icon Size</Caption><SegmentedControl label="Icon Size" options={[...SIZES]} value={size} size="small" testID="ig-size" onChange={setSize} /></Choice>
        <Choice role="none"><Caption>Selection Behind</Caption><SegmentedControl label="Selection Behind" options={[...SELECTED]} value={selectedLook} size="small" testID="ig-selected" onChange={setSelectedLook} /></Choice>
        <Choice role="none"><Caption>Selection Color</Caption><SegmentedControl label="Selection Color" options={[...LOOKS]} value={look} size="small" testID="ig-look" onChange={setLook} /></Choice>
        <Choice role="none"><Caption>Long Names Cut</Caption><SegmentedControl label="Long Names Cut" options={[...CUTS]} value={nameCut} size="small" testID="ig-cut" onChange={setNameCut} /></Choice>
        <Choice role="none"><Caption>Files</Caption><SegmentedControl label="Files" options={[...COUNTS]} value={count} size="small" testID="ig-count" onChange={setCount} /></Choice>
      </Choices>
      <FileGrid
        // The icons' size and the selection's shape are fixed for a grid's life.
        key={`${size}-${selectedLook}`}
        items={count === "few" ? FILES : MANY}
        iconSize={Number(size) as IconGridSize}
        selectedLook={selectedLook}
        look={look}
        nameCut={nameCut}
        testID="ig"
        onSelectionChange={setSelection}
        onOpen={(keys) => setOpened(keys[0])}
        onItemsInView={(keys) => setInView(keys.length)}
      />
      <Foot role="none"><Caption testID="ig-foot">{`${selection.length} selected, ${inView} in view or beside it, last opened: ${opened ?? "none"}`}</Caption></Foot>
    </Screen>
  );
};

//
// Entries.
//

export const Grid = entry("Icon grid", () => <Trial />, { group: "Components/Icon Grid", size: [900, 640], padding: 0 });

export const SelectedLooks = entry("Icon grid: a selected item (compare)", () => (
  <Preview>
    <Cases role="none">
      {LOOK_CASES.map((c) => (
        <Labeled key={c.caption} role="none">
          <Caption>{c.caption}</Caption>
          <Pane role="none" style={{ w: 590, h: 430 }}>
            <FileGrid items={FILES.slice(3)} selectedLook={c.selectedLook} look={c.look} defaultSelected={["harbor", "lighthouse", "scan", "figures"]} forceState={["focus"]} testID={`igl-${c.selectedLook}-${c.look}`} />
          </Pane>
        </Labeled>
      ))}
    </Cases>
  </Preview>
), { group: "Components/Icon Grid", size: "content" });

export const Sizes = entry("Icon grid: sizes (compare)", () => (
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
    {([250, 400, 510] as const).map((w, i) => (
      <Labeled key={w} role="none">
        <Caption>{`${w} pt Wide, Names Cut ${i === 1 ? "in the Middle" : "at the End"}`}</Caption>
        <Pane role="none" style={{ w, h: 560 }}>
          <FileGrid nameCut={i === 1 ? "middle" : "end"} defaultSelected={["figures"]} testID={`igw-${w}`} />
        </Pane>
      </Labeled>
    ))}
  </Cases>
), { group: "Components/Icon Grid", size: "content" });
