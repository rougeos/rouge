// What the chooser's entries are drawn with (T625): made-up apps, those of the app grid's sets with a
// viewer beside them, and files of the Files prototype's fixture.
import { eye } from "@rouge-kit/icons";
import { APP_SETS, type LauncherApp } from "../app-grid/apps.ts";

//
// Types.
//

/** What a chooser is asked about. */
export interface Asked {
  readonly fileName: string;
  /** The kind's name, as the system gives it: one thing, in the session's language. */
  readonly fileType: string;
  /** The apps that say they open the kind, by name. */
  readonly suggested: readonly LauncherApp[];
  /** Every other app that takes files, by name. */
  readonly others: readonly LauncherApp[];
  readonly defaultId?: string;
}

//
// Constants.
//

const PREVIEW: LauncherApp = { id: "preview", name: "Preview", icon: eye, tint: "teal", category: "system" };

const EVERYDAY = [PREVIEW, ...APP_SETS.everyday.apps];

/** What takes no file at all is in neither list. */
const NO_FILES = new Set(["clock", "weather", "settings", "software", "monitor", "camera", "calculator"]);

/** `ids` as the suggested apps of `from`, with every other one after them. */
const among = (ids: readonly string[], from: readonly LauncherApp[] = EVERYDAY) => ({
  suggested: from.filter(a => ids.includes(a.id)).sort((a, b) => a.name.localeCompare(b.name, "en")),
  others: from.filter(a => !ids.includes(a.id) && !NO_FILES.has(a.id)).sort((a, b) => a.name.localeCompare(b.name, "en")),
});

/** The file's row in the Files prototype's Documents. */
export const LEASE_ROW = 279;

/** Nobody chose an app for the kind, and three say they open it. */
export const NO_DEFAULT: Asked = { fileName: "Lease.pdf", fileType: "PDF document", ...among(["preview", "books", "quill"]) };

/** The same file from Open With > Other: Preview is the default. */
export const OTHER: Asked = { ...NO_DEFAULT, defaultId: "preview" };

/** An app whose name is longer than its row, and a file whose name is longer than its line. */
export const LONG_NAMES: Asked = {
  fileName: "Quarterly Household Accounts, Final Version, Reviewed Twice and Corrected (2).ods",
  fileType: "OpenDocument spreadsheet",
  ...among(["ledger", "budget"]),
  defaultId: "ledger",
};

/** Fourteen that say they open it, on a machine with a hundred and fifty. */
export const MANY: Asked = {
  fileName: "Harbor at Dawn.png",
  fileType: "PNG image",
  ...among(["preview", "photos", "darkroom", "sketchpad", "brushwork", "layers", "mosaic", "glyphs", "books", "browser", "atlas-painter", "ember-painter", "juniper-painter", "maple-painter"],
    [PREVIEW, ...APP_SETS.loaded.apps]),
};

/** No app says it opens the kind. */
export const NO_APP: Asked = { fileName: "scan 0042.xcf", fileType: "GIMP image", ...among([]) };
