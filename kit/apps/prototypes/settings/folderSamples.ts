// The made-up apps of the folder access round (T2891): what each asks for, and the choices to try
// it with. The folder names are the permission service's own (`xdg-download`, `files` for all).
import type { ApprovedApp } from "@rouge-kit/components/canvas-icons";
import type { AskedFolder } from "@rouge-kit/system";
import { COMPUTER, type InstalledApp } from "./useSystem.ts";

//
// Types.
//

export type FolderCaseId = "downloads" | "two" | "new" | "newInside" | "newLong" | "five" | "eight" | "long" | "publisher" | "all" | "none";

/** What Add offers in Settings. */
export type FolderOffers = "any" | "asked";

interface FolderCase {
  /** What the canvas's control says. */
  readonly title: string;
  /** Undefined: the app asks for no files. */
  readonly asks: readonly AskedFolder[] | undefined;
  readonly publisher?: string;
}

//
// Constants.
//

const write = (...names: string[]): AskedFolder[] => names.map((name) => ({ name, level: "write" }));

const read = (name: string): AskedFolder => ({ name, level: "read" });

const TWO_FOLDERS: readonly AskedFolder[] = [...write("xdg-download"), read("xdg-documents")];

const FIVE_FOLDERS: readonly AskedFolder[] = [...write("xdg-documents", "xdg-download", "~/files/Projects"), read("xdg-pictures"), read("xdg-music")];

// The first dialog has at most eight.
const EIGHT_FOLDERS: readonly AskedFolder[] = [
  ...FIVE_FOLDERS, ...write("xdg-desktop"), { name: "xdg-videos", level: "write", willBeMade: true }, ...write("~/files/Scans"),
];

const NEW_FOLDER: readonly AskedFolder[] = [...write("xdg-download"), { name: "xdg-videos", level: "write", willBeMade: true }];

export const FOLDER_CASES: Record<FolderCaseId, FolderCase> = {
  downloads: { title: "Downloads only", asks: write("xdg-download") },
  two: { title: "Downloads, and Documents to read", asks: TWO_FOLDERS },
  new: { title: "A folder that will be created", asks: NEW_FOLDER },
  newInside: { title: "Its own folder in Videos", asks: [...write("xdg-download"), { name: "xdg-videos/Photos", level: "write", willBeMade: true }] },
  newLong: { title: "Long names, one of a new folder", asks: [
    ...write("~/files/Photographs from the family reunion in Lisbon"), read("xdg-documents/Everything this application has ever exported for you"),
    { name: "xdg-videos/Photos and recordings from every device you own", level: "write", willBeMade: true },
  ] },
  five: { title: "Five folders", asks: FIVE_FOLDERS },
  eight: { title: "Eight folders", asks: EIGHT_FOLDERS },
  long: { title: "A long folder name", asks: write("xdg-download", "~/files/Photographs from the family reunion in Lisbon") },
  publisher: { title: "A long publisher", asks: TWO_FOLDERS, publisher: "invent.kde.org/teams/flathub" },
  all: { title: "All folders", asks: write("files") },
  none: { title: "No files at all", asks: undefined },
};

/** What the stand-in for the folder dialog offers: folders inside the person's own files, none
 *  hidden, and not all of them at once. */
export const CHOOSABLE: readonly AskedFolder[] = write(
  "xdg-documents", "~/files/Documents/Invoices", "xdg-download", "xdg-pictures", "~/files/Projects", "~/files/Projects/Website/Invoices", "xdg-music",
);

/** The app that was never opened, and one that was, with two folders. */
export const NEW_APP = "photos", SECOND_APP = "studio";

/** An app of the sample computer that asks for no folder. */
export const PLAIN_APP = "music";

/** What the other apps of the sample computer ask for. Apps that are not here ask for no files. */
export const SAMPLE_ASKS: Readonly<Record<string, readonly AskedFolder[] | undefined>> = {
  browser: write("xdg-download"),
  notes: write("files"),
  chat: write("xdg-download"),
  [NEW_APP]: write("xdg-download"),
  [SECOND_APP]: TWO_FOLDERS,
};

/** The sample apps that have an icon of their own in the repository (kit/design/app-icons). */
const ICONS: Readonly<Record<string, ApprovedApp>> = { browser: "Browser", music: "Music", notes: "Notes", [NEW_APP]: "Photos", terminal: "Terminal" };

/** The sample computer's apps, with the two of this round. */
export const flowApps = (hasNotifications: boolean): readonly InstalledApp[] => [
  ...COMPUTER.apps.map((a) => ({ ...(a.id === NEW_APP ? { id: NEW_APP, name: "Photos", size: a.size, notifications: hasNotifications } : a), icon: ICONS[a.id] })),
  { id: SECOND_APP, name: "Frame Studio", size: "640 MB", notifications: true },
];
