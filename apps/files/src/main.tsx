import { serveShowRequests } from "@rouge-kit/apps";
import { disks } from "@rouge-kit/system/disks";
import { homedir } from "node:os";
import { join } from "node:path";
import { openFilesDb } from "./openFilesDb.ts";
import { thumbnailStore } from "./thumbnailStore.ts";
import { startFiles } from "./startFiles.tsx";

// The focused canvas never loads this entry point. A development launch on a Mac
// must not default to browsing the signed-in person's files.
if (process.platform !== "linux") {
  throw new Error("Use the Files canvas entry on this platform.");
}

// The launcher can also start Files without a window to warm Home.
const home = homedir();
await startFiles(join(home, "user"), await openFilesDb(), undefined, undefined, serveShowRequests, thumbnailStore(), undefined, disks);
