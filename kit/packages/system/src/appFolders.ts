// The app's own folders, ~/apps/<id>/{data,cache,tmp} (D513, T757), as the system names them in the
// app's environment. For the app's code this file is the only reader of those names: where the system
// puts the folders, or how it says so, changes here, and in crates/core/src/app_data.rs, by which
// the framework finds the same folder for what it keeps of the app itself.
//
// XDG_DATA_HOME and XDG_CACHE_HOME name either the app's own folders or, where the system gives the
// app none, the person's, which every program shares. An app that took the second for the first
// would leave its files among everybody's, where history and backups keep them. So a folder counts
// only if its place says whose it is: `data`, `cache` or `reserved`, in a folder named by the app's id.
//
// The system makes the folders before the app starts, and leaves the cache out when it cannot keep
// it out of history. So nothing is made here, and no other place is tried.

/** The app's own folders, as absolute paths. */
export interface AppFolders {
  /** What the app must not lose: its database. Undefined where the system gives the app none. */
  readonly data: string | undefined;
  /** What the app can make again: in no history and no backup, and empty after a restore. Undefined
   *  where there is none: the app then keeps such things in memory, and writes them nowhere. */
  readonly cache: string | undefined;
  /** For the small database whose room is set aside (`LiveDb.openState`): in no history and no
   *  backup, and not copied on write. Undefined where the system gives the app none. */
  readonly reserved: string | undefined;
  /** For files of the moment: count on none after the app has ended. The system clears the folder
   *  at sign-in. */
  readonly temporary: string;
}

/** The app's own folders, looked at now. A helper the app starts gets the same answer, for it
 *  inherits what this reads. */
export function appFolders(): AppFolders {
  const { tmpdir } = process.getBuiltinModule("node:os");
  return {
    data: ownFolder("data", process.env.XDG_DATA_HOME),
    cache: ownFolder("cache", process.env.XDG_CACHE_HOME),
    reserved: ownFolder("reserved", process.env.ROUGE_RESERVED_DIR),
    temporary: tmpdir(),
  };
}

/** `path`, if it is this app's folder of that name: there, no link, and the person's own. */
function ownFolder(name: "data" | "cache" | "reserved", path: string | undefined): string | undefined {
  const { lstatSync } = process.getBuiltinModule("node:fs");
  const { basename, dirname, resolve } = process.getBuiltinModule("node:path");
  const id = process.env.KIT_APP_ID;
  // In its plain form only: with a slash at its end, a link would be followed.
  if (!id || path === undefined || resolve(path) !== path) return undefined;
  const parent = dirname(path);
  if (basename(path) !== name || basename(parent) !== id) return undefined;
  try {
    const isOwn = [parent, path].every((folder) => {
      const at = lstatSync(folder);
      return at.isDirectory() && at.uid === process.getuid?.();
    });
    return isOwn ? path : undefined;
  } catch {
    return undefined;
  }
}
