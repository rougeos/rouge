import { join } from "node:path";
import { LiveDb } from "@rouge-kit/live-query";
import { appFolders } from "@rouge-kit/system";
import { FILES_DB_VERSION, NewerFilesDatabase } from "./writeFilesDb.ts";

export class NoRoomForFilesBackup extends Error {}

export async function openFilesDb(): Promise<LiveDb> {
  const { data } = appFolders();
  if (!data) throw new Error("Files requires its own data folder.");
  const db = await LiveDb.open(join(data, "windows.sqlite"), { newestVersion: FILES_DB_VERSION });
  if ("reason" in db) {
    if (db.reason === "noRoom") {
      throw new NoRoomForFilesBackup("Not enough space to back up the Files database");
    }
    throw new NewerFilesDatabase(db.found);
  }
  return db;
}
