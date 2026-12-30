// Opening what is in a folder of the dock (T774), as Files opens it: in the app that is the default for
// its kind. One that no app opens by itself is shown in Files, which asks.
//
// Nothing here writes a name or a path to the log: they are the person's.
import { appsForFile, openFile, openFileWith, showInFiles, type OpenOptions, type OpenResult } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import { log } from "@rouge-kit/react";
import type { FolderPath } from "@rouge-kit/system";

//
// Types.
//

export interface FolderPlace {
  /** From Home, as `folders.standard` gives it. */
  readonly fromHome: FolderPath;
  /** Whole, as bytes. */
  readonly path: Buffer;
}

//
// Functions.
//

/** Home is where the person's files are, `$HOME/user`. */
export const home = (): string => `${process.getBuiltinModule("node:os").homedir()}/user`;

/** A folder's place on this disk. */
export const folderPlace = (fromHome: FolderPath): FolderPlace => ({ fromHome, path: Buffer.concat([Buffer.from(`${home()}/`), Buffer.from(fromHome)]) });

/** An item's whole path. */
export const itemPath = ({ path }: FolderPlace, name: string | Uint8Array): Buffer => Buffer.concat([path, Buffer.from("/"), Buffer.from(name)]);

export async function openItem(place: FolderPlace, name: string | Uint8Array): Promise<void> {
  const result = await openNamed(itemPath(place, name));
  if (needsFiles(result)) {
    if (!(await isShownInFiles(place, name))) {
      await openPlace(place);
    }
  } else if (result.kind !== "delivered") {
    log(`[dock] a file did not open: ${result.kind}`);
  }
}

/** The folder itself, in Files, in a new window: what the person has open stays as it is (T2760). */
export async function openPlace({ path }: FolderPlace): Promise<void> {
  const { kind } = await openNamed(path, { isInNewWindow: true });
  if (kind !== "delivered") {
    log(`[dock] a folder did not open: ${kind}`);
  }
}

/** In the default app for its kind, by that app's name. A press on a piece of the desktop goes with what
 *  is opened at once, before it is known which app that is: the dock then had no sign that the app opens,
 *  nor that it could not. */
async function openNamed(path: Buffer, options?: OpenOptions): Promise<OpenResult> {
  const found = await appsForFile(path);
  const app = found.kind === "apps" ? found.defaultId : undefined;
  return app === undefined ? openFile(path, options) : openFileWith(path, app, options);
}

/** Whether the person is to choose an app, or to see that there is none. */
const needsFiles = ({ kind }: OpenResult): boolean => kind === "needsChoice" || kind === "noApp" || kind === "kindNotOpened" || kind === "nameNotCarried";

async function isShownInFiles({ fromHome, path }: FolderPlace, name: string | Uint8Array): Promise<boolean> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open } = process.getBuiltinModule("node:fs/promises");
  try {
    const directory = await open(path, constants.O_RDONLY | constants.O_DIRECTORY);
    try {
      const { directory: folder, entries: [item] } = await identifyEntries(directory, [name]);
      if (folder.kind !== "identified" || item?.kind !== "identified") {
        return false;
      }
      return (await showInFiles({ folder: fromHome, name, was: { folder, item } })).kind === "shown";
    } finally {
      await directory.close();
    }
  } catch {
    return false; // The folder went, or may not be read.
  }
}
