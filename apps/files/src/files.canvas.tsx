import { useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { Files } from "./files.tsx";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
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

const FOLDERS = new Map(Array.from(CONTENTS, ([path, items]) => [
  path,
  items.map((item): FolderEntry => ({
    name: item.replace(/[/@]$/, ""),
    kind: item.endsWith("/") ? "directory" : item.endsWith("@") ? "symlink" : "file",
  })),
]));

// T1133. Local calendar times in a generated batch of downloads. These
// figures describe the entries themselves, without reading a real folder.
const stamp = (day: number, hour: number, minute: number) => new Date(2026, 11, day, hour, minute).getTime();
const DOWNLOADS: readonly (FolderEntry & { readonly modified?: number; readonly size?: number })[] = [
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
  { name: "Trail photos.zip", kind: "file" },
  { name: "Weather.csv", kind: "file", modified: stamp(21, 14, 0), size: 12200 },
];

const READINGS = new Map(DOWNLOADS.map(({ name, modified, size }) => [name, modified === undefined ? undefined : {
  mtimeNs: BigInt(modified) * 1_000_000n, size: size === undefined ? undefined : BigInt(size),
}]));

function readings(path: string, snapshot: FolderSnapshot | undefined) {
  if (path === "Downloads") return READINGS;
  const result = new Map<string, EntryDetails>();
  snapshot?.entries.forEach(({ name, kind }, index) => result.set(name, {
    mtimeNs: BigInt(stamp(21, 10, index)) * 1_000_000n,
    size: kind === "file" ? BigInt(127000 * (index + 1)) : undefined,
  }));
  return result;
}

function examples(initial: WindowState) {
  return [
    fake(useWindowState, function usePreviewWindow() {
      const [state, setState] = useState(initial);
      return { state, get: () => state, update: change => setState(current => ({ ...current, ...change })) };
    }),
    fake(useFolder, path => ({
      snapshot: { entries: path === "Downloads" ? DOWNLOADS : FOLDERS.get(path) ?? [] },
      preload: () => {},
    })),
    fake(useListOrder, (_, path, listing, search, column, direction) => listing
      ? listOrder(listing, search, column, direction, readings(path, listing)) : { kind: "pending" }),
    fake(useVisibleDetails, (_, path, listing) => ({ details: readings(path, listing), onRowsInView: () => {} })),
  ];
}

const FAKES = examples({ path: "", selected: [], direction: "ascending" });
const LIST = examples({ path: "Downloads", selected: ["Coast map 11.pdf"], direction: "ascending" });

//
// Entries.
//

export const Home = entry("Browse Home", () => (
  <Fakes fakes={FAKES}>
    <Files testID="files" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const Downloads = entry("List by name", () => (
  <Fakes fakes={LIST}>
    <Files testID="files" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const Recent = entry("List by modified date", () => (
  <Fakes fakes={LIST}>
    <Files initialColumn="modified" testID="files" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const Largest = entry("List by size at minimum width", () => (
  <Fakes fakes={LIST}>
    <Files initialColumn="size" width={680} testID="files" />
  </Fakes>
), { group: "Apps/Files", size: [728, 648], padding: 24, background: "sunken" });
