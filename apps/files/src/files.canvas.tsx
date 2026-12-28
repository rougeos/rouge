import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { Files, type FilesProps } from "./files.tsx";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { useFileEdits } from "./useFileEdits.ts";
import { useFolder } from "./useFolder.ts";
import { listOrder, useListOrder } from "./useListOrder.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useWindowState } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

//
// Constants.
//

// Only invented names. A trailing slash denotes a directory and @ denotes a link.
const CONTENTS = new Map<string, readonly string[]>([
  ["", [
    ".archive/", ".profile", "Desktop/", "Documents/", "Downloads/",
    "Projects/", "Book list.txt", "Garden plan.pdf", "Lake at dusk.jpg", "Latest sketches@",
    "Recordings.zip", "Weekend notes.md",
  ]],
  [".archive", ["2025.zip", "2026.zip"]],
  ["Desktop", ["Checklist.md", "Map.png"]],
  ["Documents", ["Garden/", "Receipts/", "Reading list.txt", "Trip itinerary.pdf", ".index"]],
  ["Documents/Garden", ["Planting calendar.pdf", "Seed list.txt", "Sketch.png"]],
  ["Documents/Receipts", []],
  ["Projects", ["Atlas/", "Sketches/", ".gitignore", "Notes.md"]],
  ["Projects/Atlas", ["Maps/", "Index.md", "Legend.png"]],
  ["Projects/Atlas/Maps", ["North.png", "South.png"]],
  ["Projects/Sketches", ["Front.png", "Side.png"]],
]);

const FOLDERS = new Map<string, readonly FolderEntry[]>(Array.from(CONTENTS, ([path, items]) => [
  path,
  items.map((item): FolderEntry => ({
    name: item.replace(/[/@]$/, ""),
    kind: item.endsWith("/") ? "directory" : item.endsWith("@") ? "symlink" : "file",
  })),
]));

// T1133. Local calendar times in a generated batch of downloads. These
// figures describe the entries themselves, without reading a real folder.
const stamp = (day: number, hour: number, minute: number) => new Date(2026, 11, day, hour, minute).getTime();
interface SampleEntry extends FolderEntry {
  readonly modified?: number | "unknown";
  readonly size?: number;
}

const DOWNLOADS: readonly SampleEntry[] = [
  { name: "Field notes", kind: "directory", modified: stamp(20, 15, 27) },
  { name: "Coast map 2.pdf", kind: "file", modified: stamp(21, 11, 36), size: 2170000 },
  { name: "Coast map 10.pdf", kind: "file", modified: stamp(23, 14, 7), size: 3940000 },
  { name: "Coast map 11.pdf", kind: "file", modified: stamp(23, 16, 19), size: 3650000 },
  { name: "Coast at dusk.jpg", kind: "file", modified: stamp(22, 9, 3), size: 6240000 },
  { name: "City guide.pdf", kind: "file", modified: stamp(17, 9, 8), size: 16700000 },
  { name: "Cliff walk.gpx", kind: "file", modified: stamp(19, 8, 20), size: 24000 },
  { name: "Ferry times.pdf", kind: "file", modified: stamp(21, 17, 4), size: 194000 },
  { name: "Field recordings.zip", kind: "file", modified: stamp(22, 11, 32), size: 1840000000 },
  { name: "Harbor plan.png", kind: "file", modified: stamp(22, 11, 32), size: 940000 },
  { name: "Packing list.txt", kind: "file", modified: stamp(18, 10, 2), size: 285 },
  { name: "Route notes.md", kind: "file", modified: stamp(23, 9, 48), size: 0 },
  { name: "Survey of the north coast and surrounding islands.pdf", kind: "file", modified: stamp(16, 13, 41), size: 24500000 },
  { name: "Tide chart.pdf", kind: "file", modified: stamp(20, 8, 47), size: 194000 },
  { name: "Trail photos.zip", kind: "file", modified: "unknown" },
  { name: "Weather.csv", kind: "file", modified: stamp(21, 14, 0), size: 12200 },
];

FOLDERS.set("Downloads", DOWNLOADS);
const EXAMPLES = new Map(FOLDERS);
EXAMPLES.set("", [
  ...(FOLDERS.get("") ?? []),
  ...["Map.jpg", "Map.pdf", "Report.pdf.sh", "Setup.sh", "Sunset.edit.jpg", "Trail.png.jpg", "Work.sample"]
    .map((name): FolderEntry => ({ name, kind: "file" })),
]);

function readings(snapshot: FolderSnapshot | undefined) {
  const result = new Map<string, EntryDetails | undefined>();
  snapshot?.entries.forEach(({ name, kind, modified, size }: SampleEntry, index) => {
    result.set(name, modified === "unknown" ? undefined : {
      mtimeNs: BigInt(modified ?? stamp(21, 10, index)) * 1_000_000n,
      size: kind === "file" ? BigInt(size ?? 127000 * (index + 1)) : undefined,
    });
  });
  return result;
}

const HOME: WindowState = { path: "", selected: [], direction: "ascending" };
const LIST: WindowState = { path: "Downloads", selected: ["Coast map 11.pdf"], direction: "ascending" };
const WINDOW = { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" } as const;

//
// Props.
//

interface SampleFilesProps {
  readonly initial: WindowState;
  readonly folders?: ReadonlyMap<string, readonly FolderEntry[]>;
  readonly initialColumn?: FilesProps["initialColumn"];
  readonly width?: number;
}

//
// Component.
//

// Each preview owns a tree shared by Home and the current folder. All
// changes, including moving a directory's children, stay in this tree.
const SampleFiles: FC<SampleFilesProps> = props => {
  const { initial, folders: source = FOLDERS, initialColumn, width } = props;
  const [state, setState] = useState(initial);
  const [folders, setFolders] = useState(source);
  const [editing, setEditing] = useState<FolderEntry | "newFolder">();
  const fakes = [
    fake(useWindowState, () => ({
      state, get: () => state, update: change => setState(current => ({ ...current, ...change })),
    })),
    fake(useFolder, path => ({
      snapshot: { entries: folders.get(path) ?? [] },
      preload: () => {},
    })),
    fake(useFileEdits, ({ path, selected }, listing, navigation, byName) => {
      const single = selected.length === 1 ? byName.get(selected[0]) : undefined;
      const canRename = !editing && (single?.kind === "file" || single?.kind === "directory");
      const child = (name: string) => path ? `${path}/${name}` : name;
      return {
        canCreate: !editing,
        canRename,
        editing,
        isSaving: false,
        problem: undefined,
        beginCreate() {
          if (editing) return false;
          setEditing("newFolder");
          return true;
        },
        beginRename() {
          if (!canRename) return false;
          setEditing(single);
          return true;
        },
        cancel: () => setEditing(undefined),
        clearProblem: () => {},
        confirm(name) {
          if (!editing || !listing) return;
          const next = new Map(folders);
          const old = editing === "newFolder" ? undefined : editing;
          if (old) {
            const previous = child(old.name);
            next.set(path, listing.entries.map(entry => entry === old ? { ...entry, name } : entry));
            folders.forEach((items, folder) => {
              if (folder === previous || folder.startsWith(`${previous}/`)) {
                next.delete(folder);
                next.set(child(name) + folder.slice(previous.length), items);
              }
            });
          } else {
            next.set(path, [...listing.entries, { name, kind: "directory" }]);
            next.set(child(name), []);
          }
          navigation.recordEdit(old, name);
          setFolders(next);
          setState(current => ({ ...current, selected: [name] }));
          setEditing(undefined);
        },
      };
    }),
    fake(useListOrder, (_, _path, listing, search, column, direction) => listing
      ? listOrder(listing, search, column, direction, readings(listing)) : { kind: "pending" }),
    fake(useVisibleDetails, (_, _path, listing) => ({ details: readings(listing), onRowsInView: () => {} })),
  ];

  return (
    <Fakes fakes={fakes}>
      <Files initialColumn={initialColumn} width={width} testID="files" />
    </Fakes>
  );
};

//
// Entries.
//

export const Home = entry("Browse Home", () => <SampleFiles initial={HOME} />, WINDOW);

export const Actions = entry("New folder and rename", () => (
  <SampleFiles initial={{ ...HOME, selected: ["Lake at dusk.jpg"] }} folders={EXAMPLES} />
), WINDOW);

export const Downloads = entry("List by name", () => <SampleFiles initial={LIST} />, WINDOW);

export const Recent = entry("List by modified date", () => (
  <SampleFiles initial={LIST} initialColumn="modified" />
), WINDOW);

export const Largest = entry("List by size at minimum width", () => (
  <SampleFiles initial={LIST} initialColumn="size" width={680} />
), { ...WINDOW, size: [728, 648] });
