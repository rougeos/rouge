import { useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { Files } from "../../../../apps/files/src/files.tsx";
import type { FolderEntry } from "../../../../apps/files/src/folderCache.ts";
import { useFolder } from "../../../../apps/files/src/useFolder.ts";
import { useWindowState } from "../../../../apps/files/src/useWindowState.ts";
import type { WindowState } from "../../../../apps/files/src/windowState.ts";
import { resolveShotLocale } from "./locale.ts";

//
// Constants.
//

const SUPPORTED_LOCALES = ["en"] as const;
type ShotLocale = (typeof SUPPORTED_LOCALES)[number];

// Only invented sample names. A trailing slash denotes a directory and @ denotes a link.
const FIXTURES: Record<ShotLocale, ReadonlyMap<string, readonly string[]>> = {
  en: new Map([
    ["", [
      "Desktop/", "Documents/", "Downloads/", "Projects/",
      "Alpine ridge.png", "Book notes.md", "Coastal trail.jpg",
      "Field journal.pdf", "Reading list.txt", "Weekend recordings.zip",
    ]],
    ["Desktop", ["Packing checklist.md", "Trail overview.png"]],
    ["Documents", ["Garden/", "Notes/", "Reading list.txt", "Trip itinerary.pdf"]],
    ["Documents/Garden", ["Planting calendar.pdf", "Seed list.txt", "Sketch.png"]],
    ["Documents/Notes", ["Architecture.md", "Release checklist.md"]],
    ["Downloads", ["City guide.pdf", "Coastal map.png", "Field recordings.zip"]],
    ["Projects", ["Atlas/", "Sketches/", "Notes.md"]],
    ["Projects/Atlas", ["Maps/", "Index.md", "Legend.png"]],
    ["Projects/Atlas/Maps", ["North.png", "South.png"]],
    ["Projects/Sketches", ["Elevation.png", "Plan.png"]],
  ]),
};

function buildFolders(locale: ShotLocale): ReadonlyMap<string, readonly FolderEntry[]> {
  return new Map(Array.from(FIXTURES[locale], ([path, items]) => [
    path,
    items.map((item): FolderEntry => ({
      name: item.replace(/[/@]$/, ""),
      kind: item.endsWith("/") ? "directory" : item.endsWith("@") ? "symlink" : "file",
    })),
  ]));
}

const LOCALE = resolveShotLocale(SUPPORTED_LOCALES);
const FOLDERS = buildFolders(LOCALE);

const FAKES = [
  fake(useWindowState, function useMarketingFilesWindow() {
    const [state, setState] = useState<WindowState>({ path: "", selected: [], direction: "ascending" });
    return { state, get: () => state, update: change => setState(current => ({ ...current, ...change })) };
  }),
  fake(useFolder, path => ({
    snapshot: { entries: FOLDERS.get(path) ?? [] },
    preload: () => {},
    retry: () => {},
  })),
];

//
// Entries.
//

export const FilesShot = entry("Files", () => (
  <Fakes fakes={FAKES}>
    <Files testID="website-files" />
  </Fakes>
), { group: "Website", size: [1028, 648], padding: 24, background: "sunken" });
