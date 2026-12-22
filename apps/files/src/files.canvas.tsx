import { useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { Files } from "./files.tsx";
import type { FolderEntry } from "./folderCache.ts";
import { useFolder } from "./useFolder.ts";
import { useWindowState } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

//
// Constants.
//

// Only invented names. A trailing slash denotes a directory and @ denotes a link.
const CONTENTS = new Map<string, readonly string[]>([
  ["", [
    ".archive/", ".profile", "Desktop/", "Documents/", "Downloads/", "Music/", "Pictures/",
    "Projects/", "Book list.txt", "Garden plan.pdf", "Lake at dusk.jpg", "Latest sketches@",
    "Recordings.zip", "Weekend notes.md",
  ]],
  [".archive", ["2025.zip", "2026.zip"]],
  ["Desktop", ["Checklist.md", "Map.png"]],
  ["Documents", ["Garden/", "Receipts/", "Reading list.txt", "Trip itinerary.pdf", ".index"]],
  ["Documents/Garden", ["Planting calendar.pdf", "Seed list.txt", "Sketch.png"]],
  ["Documents/Receipts", []],
  ["Downloads", ["City guide.pdf", "Coastal trail.jpg", "Field recordings.zip"]],
  ["Music", ["Evening walk.flac", "Rain on the roof.wav"]],
  ["Pictures", ["Beach.jpg", "Cliffs.jpg", "Harbor.jpg", "Winter sunrise.png"]],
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

const FAKES = [
  fake(useWindowState, function usePreviewWindow() {
    const [state, setState] = useState<WindowState>({ path: "", selected: [], direction: "ascending" });
    return { state, update: change => setState(current => ({ ...current, ...change })) };
  }),
  fake(useFolder, path => ({
    snapshot: { entries: FOLDERS.get(path) ?? [] },
    preload: () => {},
  })),
];

//
// Entries.
//

export const Home = entry("Browse Home", () => (
  <Fakes fakes={FAKES}>
    <Files testID="files" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });
