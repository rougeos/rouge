import { join } from "node:path";
import { LiveDb } from "@rouge-kit/live-query";
import { appFolders } from "@rouge-kit/system";

export async function openFilesDb(): Promise<LiveDb> {
  const { data } = appFolders();
  if (!data) throw new Error("Files requires its own data folder.");
  return LiveDb.open(join(data, "windows.sqlite"));
}
