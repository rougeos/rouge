import { homedir } from "node:os";
import { join } from "node:path";
import { openFilesDb } from "./openFilesDb.ts";
import { startFiles } from "./startFiles.tsx";

// The focused canvas never loads this entry point. A development launch on a Mac
// must not default to browsing the signed-in person's files.
if (process.platform !== "linux") {
  throw new Error("Use the Files canvas entry on this platform.");
}

// A normal launch opens a fresh window. A future session restore supplies
// its exact key to startFiles.
const home = homedir();
await startFiles(join(home, "user"), await openFilesDb(home));
