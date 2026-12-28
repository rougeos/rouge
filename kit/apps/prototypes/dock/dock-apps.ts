// The dock's made-up apps, windows and downloads (T780), with the apps' own icons (kit/design/app-icons,
// T224). The documents' names are invented.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { plural, t, type Text } from "@rouge-kit/intl";
import type { Scene } from "./painted-pictures.ts";

//
// Types.
//

export type AppId =
  | "files" | "browser" | "mail" | "messages" | "calendar" | "notes" | "photos" | "music" | "videos" | "terminal" | "settings"
  | "agents";

export interface DockApp {
  readonly id: AppId;
  readonly name: Text;
  /** What its window shows, which is the window's name: a folder, a conversation, a month. */
  readonly windowTitle: Text;
  readonly icon: string;
  /** Photos never opens its window: how a start that hangs looks. */
  readonly neverOpens?: boolean;
}

export type FileKind = "image" | "document" | "sheet" | "archive" | "audio" | "video";

export interface FolderItem {
  readonly id: string;
  readonly name: Text;
  readonly kind: FileKind;
  /** What its picture shows, for a file that has one: a photo, or a document's first page. */
  readonly scene?: Scene;
}

export interface PinnedFolder {
  readonly id: string;
  readonly name: Text;
  /** `downloads` is the role, wherever the person's Downloads is set to be; `folder` is one folder. */
  readonly role: "downloads" | "folder";
  /** A download under way, 0 to 1. */
  readonly download?: { readonly name: Text; readonly kind: FileKind; readonly share: number };
  /** What is in it, the newest first. */
  readonly items: readonly FolderItem[];
}

//
// Constants.
//

// The bundle is built elsewhere: the pictures are found from the folder the canvas was started in.
const KIT = (() => {
  for (let at = process.cwd(); ; at = dirname(at)) {
    const found = [at, join(at, "kit")].find(p => existsSync(join(p, "design", "app-icons")));
    if (found) {
      return found;
    }
    if (at === dirname(at)) {
      return "";
    }
  }
})();
const icon = (name: string) => join(KIT, "design", "app-icons", `com.rougeos.${name}.svg`);
const standIn = (name: string) => join(KIT, "apps", "prototypes", "dock", "icons", `${name}.svg`);

/** A folder's picture: stand-ins, one for the Downloads role and one for any other folder. */
export const FOLDER_PICTURES: Record<PinnedFolder["role"], string> = { downloads: standIn("folder-downloads"), folder: standIn("folder") };

export const APPS: Record<AppId, DockApp> = {
  files: { id: "files", name: t`Files`, windowTitle: t`Documents`, icon: icon("Files") },
  browser: { id: "browser", name: t`Browser`, windowTitle: t`New Tab`, icon: icon("Browser") },
  mail: { id: "mail", name: t`Mail`, windowTitle: t`Inbox`, icon: icon("Mail") },
  messages: { id: "messages", name: t`Messages`, windowTitle: t`Jonah Becker`, icon: icon("Messages") },
  calendar: { id: "calendar", name: t`Calendar`, windowTitle: t`December 2026`, icon: icon("Calendar") },
  notes: { id: "notes", name: t`Notes`, windowTitle: t`Reading List`, icon: icon("Notes") },
  photos: { id: "photos", name: t`Photos`, windowTitle: t`Library`, icon: icon("Photos"), neverOpens: true },
  music: { id: "music", name: t`Music`, windowTitle: t`Albums`, icon: icon("Music") },
  videos: { id: "videos", name: t`Videos`, windowTitle: t`Library`, icon: icon("Videos") },
  terminal: { id: "terminal", name: t`Terminal`, windowTitle: t`Home`, icon: icon("Terminal") },
  settings: { id: "settings", name: t`Settings`, windowTitle: t`General`, icon: icon("Settings") },
  agents: { id: "agents", name: t`Agents`, windowTitle: t`All Agents`, icon: icon("Agents") },
};

/** The apps the person keeps in the dock, in their order. */
export const KEPT: readonly AppId[] = ["files", "browser", "mail", "messages", "calendar", "notes", "photos", "music", "videos", "terminal", "settings"];

/** The second folder's files. In the dock it has only the first of them; the card's own pages show more. */
export const INVOICE_FILES: readonly FolderItem[] = [
  { id: "i1", name: t`Invoice 2026-118.pdf`, kind: "document", scene: "page" },
  { id: "i2", name: t`Invoice 2026-117.pdf`, kind: "document", scene: "page" },
  { id: "i3", name: t`Invoice 2026-116.pdf`, kind: "document", scene: "page" },
  { id: "i4", name: t`Totals by month.csv`, kind: "sheet" },
  { id: "i5", name: t`Invoice 2026-115.pdf`, kind: "document", scene: "page" },
];

const SCENES: Scene[] = ["garden", "boat", "night"];
/** Older photos, so that Downloads has more than a card shows at once. */
const PHOTOS: FolderItem[] = Array.from({ length: 26 }, (_, i) => {
  const number = 126 - i;
  return { id: `p${number}`, name: t`Photo ${number}.jpg`, kind: "image", scene: SCENES[i % SCENES.length] };
});

export const FOLDERS: readonly PinnedFolder[] = [
  {
    id: "downloads", name: t`Downloads`, role: "downloads", download: { name: t`Lecture recording.mp4`, kind: "video", share: 0.62 }, items: [
      { id: "d1", name: t`Boat trip 014.jpg`, kind: "image", scene: "boat" },
      { id: "d2", name: t`Invoice 2026-118.pdf`, kind: "document", scene: "page" },
      { id: "d3", name: t`Rental agreement, signed copy.pdf`, kind: "document", scene: "page" },
      { id: "d4", name: t`Concert poster.png`, kind: "image", scene: "poster" },
      { id: "d5", name: t`Quarter budget.csv`, kind: "sheet" },
      { id: "d6", name: t`Interview, take 2.m4a`, kind: "audio" },
      { id: "d7", name: t`Typeface specimens.zip`, kind: "archive" },
      { id: "d8", name: t`Harbor at night.png`, kind: "image", scene: "night" },
      { id: "d9", name: t`Floor plan, third version.pdf`, kind: "document", scene: "page" },
      { id: "d10", name: t`Garden in May.jpg`, kind: "image", scene: "garden" },
      { id: "d11", name: t`Recipe cards.pdf`, kind: "document", scene: "page" },
      ...PHOTOS,
    ],
  },
  {
    id: "invoices", name: t`Invoices`, role: "folder", items: INVOICE_FILES.slice(0, 1),
  },
];

//
// Functions.
//

/** What is in the folder, in Files' own words. A download under way is a file there too. */
export function itemCount(folder: PinnedFolder): Text {
  const count = folder.items.length + (folder.download ? 1 : 0);
  return t`${plural(count, { one: "# item", other: "# items" })}`;
}
