// What one app holds of the person's folders in the round (T2891), and how adding one changes it: a
// folder inside one that is there already changes nothing, and one that holds others takes their
// place.
import type { AskedFolder } from "@rouge-kit/system";
import { folderPath } from "./folderNames.ts";

export interface FolderHeld {
  /** All folders, as a yes given before allowed, or an app that asks for all was given. */
  readonly isAll: boolean;
  readonly folders: readonly AskedFolder[];
}

const isWithin = (inner: AskedFolder, outer: AskedFolder): boolean =>
  (folderPath(inner.name) === folderPath(outer.name) || folderPath(inner.name).startsWith(`${folderPath(outer.name)}/`))
  && (outer.level === "write" || inner.level === "read");

export function withFolder(held: FolderHeld, folder: AskedFolder): FolderHeld {
  if (held.folders.some((other) => isWithin(folder, other))) {
    return held;
  }
  return { ...held, folders: [...held.folders.filter((other) => !isWithin(other, folder)), folder] };
}
