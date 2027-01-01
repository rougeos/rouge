// The made-up apps of the folder access round (T2891): what each asks for, and the choices to try
// it with. The folder names are the permission service's own (`xdg-download`, `files` for all).
import type { ApprovedApp } from "@rouge-kit/components/canvas-icons";
import type { AskedFolder } from "@rouge-kit/system";
import { COMPUTER, type InstalledApp } from "./useSystem.ts";

//
// Types.
//

export type FolderCaseId = "downloads" | "two" | "four" | "all" | "none";

interface FolderCase {
  /** What the canvas's control says. */
  readonly title: string;
  /** Undefined: the app asks for no files. */
  readonly asks: readonly AskedFolder[] | undefined;
}

//
// Constants.
//

const write = (...names: string[]): AskedFolder[] => names.map((name) => ({ name, level: "write" }));

const TWO_FOLDERS: readonly AskedFolder[] = [...write("xdg-download"), { name: "xdg-documents", level: "read" }];

export const FOLDER_CASES: Record<FolderCaseId, FolderCase> = {
  downloads: { title: "Downloads only", asks: write("xdg-download") },
  two: { title: "Downloads, and Documents to read", asks: TWO_FOLDERS },
  four: { title: "Four folders", asks: write("xdg-documents", "xdg-download", "~/files/Projects", "xdg-pictures") },
  all: { title: "All folders", asks: write("files") },
  none: { title: "No files at all", asks: undefined },
};

/** The app that was never opened, and one that was, with two folders. */
export const NEW_APP = "photos", SECOND_APP = "studio";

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
