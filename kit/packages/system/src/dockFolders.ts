// The folders that the person keeps in the dock (T780, T2417): which they are, followed, and one kept
// there or let go. The desktop's own program serves it (desktop/apps/shell-dock, foldersService.ts), so
// there is nothing to ask where no dock runs, or in a sandbox.
import { followAlways } from "./followAlways.ts";
import { callService, type ServiceAddress, type ServiceMethod } from "./serviceCall.ts";
import type { OwnSource } from "./sources.ts";
import type { FolderPath, StandardFolders } from "./standardFolders.ts";

//
// Types.
//

/** A folder in the dock: a standard one, wherever it is, or the one at a path from Files. */
export type DockFolder =
  | { readonly word: keyof StandardFolders }
  | { readonly path: FolderPath };

/** What came of `keepInDock`.
 *
 *  - `full`: the dock holds as many folders as it may, and this one was not added.
 *  - `notAllowed`: no folder of Files's own disk, or Files itself.
 *  - `notThere`: it is gone, or is no folder any more.
 *  - `noDock`: there is no dock to ask.
 *  - `unknown`: it did not say. `dockFolders` has what is so. */
export type KeepInDockResult = "kept" | "letGo" | "full" | "notAllowed" | "notThere" | "noDock" | "unknown";

//
// Constants.
//

const DOCK: ServiceAddress = { interface: "com.rougeos.Dock", socket: { perPerson: "com.rougeos.Dock" } };
const WORDS: readonly string[] = ["documents", "downloads", "projects"] satisfies readonly (keyof StandardFolders)[];
const OUTCOMES: readonly string[] = ["kept", "letGo", "full", "notAllowed", "notThere"] satisfies readonly KeepInDockResult[];

const GET_FOLDERS: ServiceMethod<Record<string, never>, readonly DockFolder[]> = {
  service: DOCK,
  method: "GetFolders",
  read: readFolders,
  isSubscription: true,
};

const KEEP_FOLDER: ServiceMethod<{ readonly path: string; readonly isKept: boolean }, KeepInDockResult> = {
  service: DOCK,
  method: "KeepFolder",
  read: parameters => {
    const { outcome } = parameters as { readonly outcome?: unknown };
    if (typeof outcome !== "string" || !OUTCOMES.includes(outcome)) {
      throw new Error("not an outcome");
    }
    return outcome as KeepInDockResult;
  },
};

/** The folders in the dock, in its order. */
export const dockFolders: OwnSource<readonly DockFolder[]> = {
  family: "dock-folders",
  name: "folders",
  observe: (onValue, onNoService, onUnknown) => {
    // An answer may be the same as the last, and nobody is to draw for it.
    let last: string | undefined;
    return followAlways(GET_FOLDERS, {
      name: "the dock's folders",
      onValue: folders => {
        const text = JSON.stringify(folders.map(folder => ("word" in folder ? folder.word : [keyOf(folder.path)])));
        if (text !== last) {
          last = text;
          onValue(folders);
        }
      },
      onLost: () => {
        last = undefined;
      },
      onNoService,
      onUnknown,
    });
  },
};

//
// Functions.
//

/** Whether the folder at `path` is in the dock, by its own path or as a standard folder. `standard` is
 *  what `folders.standard` holds; undefined while it is not known. */
export function isInDock(folders: readonly DockFolder[], standard: StandardFolders | undefined, path: FolderPath): boolean {
  const key = keyOf(path);
  return folders.some(folder => {
    const at = "word" in folder ? standard?.[folder.word] : folder.path;
    return at !== undefined && keyOf(at) === key;
  });
}

/** Keeps the folder at `path`, from Files as `folders.standard` has it, or lets it go. A standard folder is
 *  given by its path too. */
export async function keepInDock(path: FolderPath, isKept: boolean): Promise<KeepInDockResult> {
  const result = await callService(KEEP_FOLDER, { path: Buffer.from(path).toString("base64"), isKept });
  switch (result.kind) {
    case "done":
      return result.value;
    case "failed":
      return result.error === "org.varlink.service.InvalidParameter" ? "notAllowed" : "unknown";
    case "notSent":
      // A path that is longer than a call may be is none that the dock takes.
      return result.reason === "tooLong" ? "notAllowed" : result.reason === "noService" || result.reason === "notAllowed" ? "noDock" : "unknown";
    case "unknown":
      return "unknown";
  }
}

/** A path as text that can be compared, a character a byte. */
const keyOf = (path: FolderPath): string => Buffer.from(path).toString("latin1");

function readFolders(parameters: unknown): readonly DockFolder[] {
  const { folders } = parameters as { readonly folders?: unknown };
  if (!Array.isArray(folders)) {
    throw new Error("not a list");
  }
  // One of a kind that this app does not know is left out: a dock may say more than it used to.
  return folders.flatMap((folder: { readonly word?: unknown; readonly path?: unknown } | null): DockFolder[] => {
    if (typeof folder?.word === "string") {
      return WORDS.includes(folder.word) ? [{ word: folder.word as keyof StandardFolders }] : [];
    }
    return typeof folder?.path === "string" ? [{ path: pathFrom(folder.path) }] : [];
  });
}

function pathFrom(base64: string): FolderPath {
  const { isUtf8 } = process.getBuiltinModule("node:buffer");
  const bytes = Buffer.from(base64, "base64");
  if (bytes.length === 0 || bytes.includes(0) || bytes.toString("base64") !== base64) {
    throw new Error("not a path");
  }
  return isUtf8(bytes) ? bytes.toString() : Uint8Array.from(bytes);
}
