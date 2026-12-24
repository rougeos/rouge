// What the real Files app shows on the window animations' desktop (T1116): invented folders in place
// of the disk, and the window's state in memory. A trailing slash is a folder.
import { useState } from "react";
import { fake } from "@rouge-kit/react";
import type { FolderEntry } from "../../../../apps/files/src/folderCache.ts";
import { useFolder } from "../../../../apps/files/src/useFolder.ts";
import { useWindowState } from "../../../../apps/files/src/useWindowState.ts";
import type { WindowState } from "../../../../apps/files/src/windowState.ts";

const CONTENTS: Readonly<Record<string, readonly string[]>> = {
  "": ["Desktop/", "Documents/", "Downloads/", "Projects/", "Book list.txt", "Weekend notes.md"],
  Desktop: ["Checklist.md", "Map.png"],
  Documents: [
    "Garden/", "Letters/", "Receipts/", "Travel/", "Annual report.odt", "Book club.md", "Budget.ods", "Car insurance.pdf",
    "Floor plan.png", "House inventory.ods", "Lease.pdf", "Meeting notes.md", "Packing list.txt", "Presentation.odp",
    "Recipes.zip", "Trip itinerary.pdf",
  ],
  "Documents/Garden": ["Planting calendar.pdf", "Seed list.txt", "Sketch.png"],
  "Documents/Letters": ["To the landlord.odt"],
  "Documents/Receipts": [],
  "Documents/Travel": ["Coastal trail.jpg", "Train times.pdf"],
  Downloads: ["City guide.pdf", "Field recordings.zip", "Lake at dusk.jpg"],
  Projects: ["Index.md", "Legend.png"],
};

const FOLDERS = new Map(Object.entries(CONTENTS).map(([path, items]) => [path, {
  entries: items.map((item): FolderEntry => ({ name: item.replace(/\/$/, ""), kind: item.endsWith("/") ? "directory" : "file" })),
}]));
const EMPTY = { entries: [] };

export const FILES_FAKES = [
  fake(useWindowState, function useSceneWindow() {
    const [state, setState] = useState<WindowState>({ path: "Documents", selected: ["Lease.pdf"], direction: "ascending" });
    return { state, get: () => state, update: change => setState(current => ({ ...current, ...change })) };
  }),
  fake(useFolder, path => ({ snapshot: FOLDERS.get(path) ?? EMPTY, preload: () => {} })),
];
