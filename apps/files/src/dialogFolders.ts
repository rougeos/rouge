// What dialogStart.ts decides over: the folder each app last used, kept in Files' database (D501),
// the account's folders and the MIME database.
import { matchFilters } from "@rouge-kit/apps";
import type { LiveDb } from "@rouge-kit/live-query";
import { log } from "@rouge-kit/react";
import { current, folders, watch, type AccountFolders } from "@rouge-kit/system";
import type { Dialog } from "./dialogRequest.ts";
import {
  folderOfChoice, folderOfMatches, kindFolder, NAME_FILTERS, startFolders, type KindFolder,
} from "./dialogStart.ts";
import { folderKey } from "./useStandardFolders.ts";
import { writeFilesDb } from "./writeFilesDb.ts";

async function kindsOfNames(names: readonly string[], match = matchFilters, signal?: AbortSignal) {
  const result = await match(names, NAME_FILTERS, { signal });
  if (result.kind !== "matched") return [];
  return names.map((_, name) => folderOfMatches(NAME_FILTERS.map((_, filter) => result.matches.fits(name, filter))));
}

// The account's folders once they are read, which takes a moment the first time.
function accountFolders(signal: AbortSignal): Promise<AccountFolders | undefined> {
  return new Promise(resolve => {
    let stop: (() => void) | undefined;
    let isOver = false;
    const end = (value?: AccountFolders) => {
      if (isOver) return;
      isOver = true;
      signal.removeEventListener("abort", abort);
      stop?.();
      resolve(value);
    };
    const abort = () => end();
    const read = () => {
      const now = current(folders.standard);
      if (now.kind !== "unknown") end(now.kind === "value" ? now.value : undefined);
    };
    signal.addEventListener("abort", abort, { once: true });
    stop = watch(folders.standard, read);
    if (isOver) stop();
    else read();
  });
}

function nameOf(dialog: Dialog) {
  if (dialog.kind !== "save") return undefined;
  return dialog.name || (dialog.file === undefined ? undefined : Buffer.from(dialog.file).toString().split("/").at(-1));
}

// The table stands beside the versioned schema, as quit_windows does: an older Files passes over it.
export function dialogFolders(db: LiveDb, match = matchFilters) {
  function remembered(app: string): string | undefined {
    try {
      if (!db.get("SELECT 1 FROM sqlite_master WHERE name = 'dialog_folders'")) return;
      const row = db.get<{ path: string }>("SELECT path FROM dialog_folders WHERE app = ?", [app]);
      return row && String(JSON.parse(row.path));
    } catch {
      return;
    }
  }

  return {
    /** The folders to try for a request that names none that opens. `app` is who asks, if known. */
    async candidates(dialog: Dialog, app: string | undefined, signal: AbortSignal): Promise<string[]> {
      const { filters = [], filter } = dialog;
      // A kind that cannot be found out leaves the other rules.
      const [account, byKind] = await Promise.all([
        accountFolders(signal),
        kindFolder({ filters, filter, name: nameOf(dialog) }, names => kindsOfNames(names, match, signal))
          .catch(() => undefined),
      ]);
      const places: Partial<Record<KindFolder, string>> = {};
      for (const kind of ["documents", "projects", "pictures", "music", "videos"] as const) {
        const path = account?.[kind];
        if (path !== undefined) places[kind] = folderKey(path);
      }
      // A folder that an app asks for, with nothing said of any kind, is most likely a project.
      const isFolderPick = "allowsCurrentFolder" in dialog;
      return startFolders({
        remembered: app ? remembered(app) : undefined,
        kind: byKind ?? (isFolderPick && !filters.length ? "projects" : undefined),
        isSaving: dialog.kind === "save",
        folders: places,
      });
    },
    /** Called once the person has confirmed an Open or a Save. */
    remember(app: string | undefined, target: string) {
      const folder = folderOfChoice(target);
      if (!app || folder === undefined) return;
      try {
        writeFilesDb(db, () => {
          db.raw.exec("CREATE TABLE IF NOT EXISTS dialog_folders (app TEXT PRIMARY KEY, path TEXT NOT NULL) STRICT");
          db.run("INSERT OR REPLACE INTO dialog_folders (app, path) VALUES (?, ?)",
            [app, JSON.stringify(folder)], ["dialog_folders"]);
        });
      } catch {
        log("[Files] Unable to remember a dialog's folder");
      }
    },
  };
}
