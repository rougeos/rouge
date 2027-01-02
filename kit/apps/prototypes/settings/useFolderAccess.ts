// What one app may use of the person's folders (T2891): what its installed build asks for, and what
// the person holds it to. The real one reads Apps.Access and saves through the permission service;
// the prototype keeps it in memory, from the sample apps. The canvas's round fakes it, so that the
// first-start dialog and the page share one answer.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { isEveryFolder, type AskedFolder } from "@rouge-kit/system";
import { CHOOSABLE, SAMPLE_ASKS } from "./folderSamples.ts";
import { withFolder, type FolderHeld } from "./folderHeld.ts";

export interface FolderAccessController {
  /** Whether the page has the section at all. */
  readonly isShown: boolean;
  readonly folders: readonly AskedFolder[];
  /** All folders are allowed, above the ones listed. */
  readonly isAllHeld: boolean;
  /** Whether there is the row that adds a folder. */
  readonly canAdd: boolean;
  /** What the stand-in for the system's folder dialog has to choose from. */
  readonly offered: readonly AskedFolder[];
  /** The app is open with what it had: a change reaches it when it is next opened. */
  readonly isForNextStart: boolean;
  readonly onAdd: (folder: AskedFolder) => void;
  readonly onRemove: (name: string) => void;
  readonly onRemoveAll: () => void;
}

export const useFolderAccess = controller(function useFolderAccess(appId: string): FolderAccessController {
  const asks = SAMPLE_ASKS[appId];
  const [held, setHeld] = useState<FolderHeld>(() => ({
    isAll: asks !== undefined && isEveryFolder(asks),
    folders: asks === undefined || isEveryFolder(asks) ? [] : asks,
  }));
  return {
    isShown: asks !== undefined, folders: held.folders, isAllHeld: held.isAll, canAdd: true, offered: CHOOSABLE, isForNextStart: false,
    onAdd: (folder) => setHeld((now) => withFolder(now, folder)),
    onRemove: (name) => setHeld((now) => ({ ...now, folders: now.folders.filter((other) => other.name !== name) })),
    onRemoveAll: () => setHeld((now) => ({ ...now, isAll: false })),
  };
});
