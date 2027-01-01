// Test entry only. An account's Trash is mounted at a fixed place under /home, which a
// check cannot write to, so Files is pointed at a generated volume instead.
import { join } from "node:path";
import { FolderCache } from "../src/folderCache.ts";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const volume = process.env.FILES_TRIAL;
if (!volume || volume !== join(process.env.HOME ?? "", "volume") || process.platform !== "linux") {
  throw new Error("Missing generated test volume");
}
const open = FolderCache.prototype.openHomeTrash;
FolderCache.prototype.openHomeTrash = function (this: FolderCache, _volume, fs) {
  return open.call(this, volume, fs);
};

await startFiles(join(volume, "files"), await openFilesDb());
