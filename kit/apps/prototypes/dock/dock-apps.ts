// The dock's made-up apps, windows and downloads (T780). The icons are the drawn set of T224, which
// the owner judges there and not in this round: they are here so that the dock is judged with icons
// as rich as the real ones will be. The documents' names are invented.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { t, type Text } from "@rouge-kit/intl";

//
// Types.
//

export type AppId =
  | "files" | "browser" | "mail" | "messages" | "calendar" | "notes" | "photos" | "music" | "terminal" | "settings"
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

export type FileKind = "image" | "document" | "sheet" | "archive" | "audio";

export interface FolderItem {
  readonly id: string;
  readonly name: Text;
  readonly kind: FileKind;
  readonly when: Text;
  readonly size: Text;
  /** An image's colors, top to bottom. */
  readonly colors?: readonly [string, string, string];
}

export interface PinnedFolder {
  readonly id: string;
  readonly name: Text;
  /** `downloads` is the role, wherever the person's Downloads is set to be; `folder` is one folder. */
  readonly role: "downloads" | "folder";
  readonly count: number;
  /** A download under way, 0 to 1. */
  readonly download?: { readonly name: Text; readonly share: number; readonly left: Text };
  readonly items: readonly FolderItem[];
}

//
// Constants.
//

// The bundle is built elsewhere: the icons are found from the folder the canvas was started in.
const ICONS = (() => {
  const inside = join("apps", "prototypes", "dock", "icons");
  for (let at = process.cwd(); ; at = dirname(at)) {
    const found = [join(at, inside), join(at, "kit", inside)].find(p => existsSync(p));
    if (found) {
      return found;
    }
    if (at === dirname(at)) {
      return inside;
    }
  }
})();
const icon = (name: string) => join(ICONS, `com.rougeos.${name}.svg`);

/** A folder's picture: stand-ins, one for the Downloads role and one for any other folder. */
export const FOLDER_PICTURES: Record<PinnedFolder["role"], string> = { downloads: join(ICONS, "folder-downloads.svg"), folder: join(ICONS, "folder.svg") };

export const APPS: Record<AppId, DockApp> = {
  files: { id: "files", name: t`Files`, windowTitle: t`Documents`, icon: icon("Files") },
  browser: { id: "browser", name: t`Browser`, windowTitle: t`New Tab`, icon: icon("Browser") },
  mail: { id: "mail", name: t`Mail`, windowTitle: t`Inbox`, icon: icon("Mail") },
  messages: { id: "messages", name: t`Messages`, windowTitle: t`Jonah Becker`, icon: icon("Messages") },
  calendar: { id: "calendar", name: t`Calendar`, windowTitle: t`December 2026`, icon: icon("Calendar") },
  notes: { id: "notes", name: t`Notes`, windowTitle: t`Reading List`, icon: icon("Notes") },
  photos: { id: "photos", name: t`Photos`, windowTitle: t`Library`, icon: icon("Photos"), neverOpens: true },
  music: { id: "music", name: t`Music`, windowTitle: t`Albums`, icon: icon("Music") },
  terminal: { id: "terminal", name: t`Terminal`, windowTitle: t`Home`, icon: icon("Terminal") },
  settings: { id: "settings", name: t`Settings`, windowTitle: t`General`, icon: icon("Settings") },
  agents: { id: "agents", name: t`Agents`, windowTitle: t`All Agents`, icon: icon("Agents") },
};

/** The apps the person keeps in the dock, in their order. */
export const KEPT: readonly AppId[] = ["files", "browser", "mail", "messages", "calendar", "notes", "photos", "music", "terminal", "settings"];

export const FOLDERS: readonly PinnedFolder[] = [
  {
    id: "downloads", name: t`Downloads`, role: "downloads", count: 214, download: { name: t`Lecture recording.mp4`, share: 0.62, left: t`2 minutes left` }, items: [
      { id: "d1", name: t`Boat trip 014.jpg`, kind: "image", when: t`2 minutes ago`, size: t`4.2 MB`, colors: ["#8ec5ea", "#4f93c0", "#1d4a68"] },
      { id: "d2", name: t`Invoice 2026-118.pdf`, kind: "document", when: t`1 hour ago`, size: t`88 KB` },
      { id: "d3", name: t`Rental agreement, signed copy.pdf`, kind: "document", when: t`3 hours ago`, size: t`1.4 MB` },
      { id: "d4", name: t`Concert poster.png`, kind: "image", when: t`Yesterday`, size: t`2.8 MB`, colors: ["#f2b04c", "#d9553f", "#5b2350"] },
      { id: "d5", name: t`Quarter budget.csv`, kind: "sheet", when: t`Yesterday`, size: t`36 KB` },
      { id: "d6", name: t`Interview, take 2.m4a`, kind: "audio", when: t`Yesterday`, size: t`31 MB` },
      { id: "d7", name: t`Typeface specimens.zip`, kind: "archive", when: t`Monday`, size: t`12 MB` },
      { id: "d8", name: t`Harbor at night.png`, kind: "image", when: t`Monday`, size: t`5.1 MB`, colors: ["#141f36", "#2c3350", "#8a5a2c"] },
      { id: "d9", name: t`Floor plan, third version.pdf`, kind: "document", when: t`Sunday`, size: t`640 KB` },
      { id: "d10", name: t`Garden in May.jpg`, kind: "image", when: t`Sunday`, size: t`3.9 MB`, colors: ["#cfe39a", "#6ea84f", "#2f5d35"] },
      { id: "d11", name: t`Recipe cards.pdf`, kind: "document", when: t`Dec 18`, size: t`2.1 MB` },
      { id: "d12", name: t`Old site backup.tar.gz`, kind: "archive", when: t`Dec 16`, size: t`148 MB` },
    ],
  },
  {
    id: "invoices", name: t`Invoices`, role: "folder", count: 5, items: [
      { id: "i1", name: t`Invoice 2026-118.pdf`, kind: "document", when: t`1 hour ago`, size: t`88 KB` },
      { id: "i2", name: t`Invoice 2026-117.pdf`, kind: "document", when: t`Dec 12`, size: t`91 KB` },
      { id: "i3", name: t`Invoice 2026-116.pdf`, kind: "document", when: t`Dec 2`, size: t`84 KB` },
      { id: "i4", name: t`Totals by month.csv`, kind: "sheet", when: t`Nov 30`, size: t`12 KB` },
      { id: "i5", name: t`Invoice 2026-115.pdf`, kind: "document", when: t`Nov 21`, size: t`86 KB` },
    ],
  },
];
