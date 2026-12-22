import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { LiveDb } from "@rouge-kit/live-query";

export async function openFilesDb(home: string): Promise<LiveDb> {
  const data = join(home, "apps", "com.rougeos.Files", "data");
  await mkdir(data, { recursive: true, mode: 0o700 });
  return LiveDb.open(join(data, "windows.sqlite"));
}
