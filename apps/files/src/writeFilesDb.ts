import type { LiveDb } from "@rouge-kit/live-query";

// Check under the write lock. Another process may have upgraded the
// database since this connection opened it.
export function writeFilesDb<T>(db: LiveDb, change: () => T): T {
  return db.transaction(() => {
    if (db.get<{ user_version: number }>("PRAGMA user_version")?.user_version !== 7) {
      throw new Error("Unsupported Files database version");
    }
    return change();
  });
}
