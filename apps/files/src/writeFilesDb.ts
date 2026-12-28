import type { LiveDb } from "@rouge-kit/live-query";

export const FILES_DB_VERSION = 7;

export class NewerFilesDatabase extends Error {
  readonly found: number;

  constructor(found: number) {
    super("Unsupported Files database version");
    this.found = found;
  }
}

export function requireFilesVersion(version: number | undefined) {
  if (version !== undefined && version > FILES_DB_VERSION) {
    throw new NewerFilesDatabase(version);
  }
  if (version !== FILES_DB_VERSION) {
    throw new Error("Unsupported Files database version");
  }
}

// Check under the write lock. Another process may have upgraded the
// database since this connection opened it.
export function writeFilesDb<T>(db: LiveDb, change: () => T): T {
  return db.transaction(() => {
    requireFilesVersion(db.get<{ user_version: number }>("PRAGMA user_version")?.user_version);
    return change();
  });
}
