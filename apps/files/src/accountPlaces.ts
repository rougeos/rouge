// The places of an account above and beside Files (D577): Home, with apps, config, files and trash,
// and what Apps and Config hold. A path without a leading slash is inside Files, as it always was,
// so saved windows, history and transfers keep theirs. No such path can start with a slash.
import { dirname, join } from "node:path";
import { t } from "@rouge-kit/intl";
import { isNameKey } from "./byteNames.ts";
import { TRASH_PATH } from "./trashPath.ts";

export const HOME_PATH = "/home";
export const APPS_PATH = "/apps";
export const CONFIG_PATH = "/config";

/** Home's own rows, by their names on disk. */
export const HOME_NAMES = ["apps", "config", "files", "trash"] as const;

/** Home, Apps, Config and everything below them: nothing there is changed by Files. */
export function isLookOnly(path: string) {
  return path.startsWith("/") && path !== TRASH_PATH;
}

/** A path a window can be saved at. */
export function isWindowPath(path: string) {
  if (path === "" || path === TRASH_PATH || path === HOME_PATH) {
    return true;
  }
  if (!path.startsWith("/")) {
    return path.split("/").every(isNameKey);
  }
  const parts = path.slice(1).split("/");
  return (parts[0] === "apps" || parts[0] === "config") && parts.every(isNameKey);
}

/** Where a folder's row leads. Home's rows are places of their own. */
export function childPath(folder: string, name: string) {
  if (folder === HOME_PATH) {
    return name === "files" ? "" : name === "trash" ? TRASH_PATH : `/${name}`;
  }
  return folder ? `${folder}/${name}` : name;
}

/** The enclosing folder, and the row in it that leads back. A disk and a dialog have no Home. */
export function parentPlace(path: string, hasHome: boolean): { readonly path: string; readonly name: string } | undefined {
  if (path === HOME_PATH) {
    return undefined;
  }
  if (path === "") {
    return hasHome ? { path: HOME_PATH, name: "files" } : undefined;
  }
  if (path === TRASH_PATH) {
    return { path: hasHome ? HOME_PATH : "", name: "trash" };
  }
  if (path === APPS_PATH || path === CONFIG_PATH) {
    return { path: HOME_PATH, name: path.slice(1) };
  }
  const split = path.lastIndexOf("/");
  return { path: split < 0 ? "" : path.slice(0, split), name: path.slice(split + 1) };
}

/** The folders Columns shows up to this one: from Files, or from Home for what is outside Files. */
export function columnPaths(path: string): string[] {
  const paths = [path];
  let at = path;
  while (at && at !== HOME_PATH) {
    at = parentPlace(at, false)!.path;
    paths.unshift(at);
  }
  return paths;
}

/** The translated name of a place that is not called as its folder is on disk. */
export function placeName(path: string) {
  switch (path) {
    case HOME_PATH: return t`Home`;
    case APPS_PATH: return t`Apps`;
    case CONFIG_PATH: return t`Config`;
  }
}

/** A window's path as the system knows it. `filesHome` is the Files folder, and Home is above it. */
export function accountPath(filesHome: string, path: string) {
  if (!path.startsWith("/")) {
    return join(filesHome, path);
  }
  return join(dirname(filesHome), path === HOME_PATH ? "" : path.slice(1));
}
