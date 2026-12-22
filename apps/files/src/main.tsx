import { homedir } from "node:os";
import { join } from "node:path";
import { render } from "@rouge-kit/react";
import { Files } from "./files.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";

// The focused canvas never loads this entry point. A development launch on a Mac
// must not default to browsing the signed-in person's files.
if (process.platform !== "linux") {
  throw new Error("Use the Files canvas entry on this platform.");
}

const cache = new FolderCache(join(homedir(), "user"));
await cache.preload("");
render(
  <FolderCacheContext.Provider value={cache}>
    <Files isAppWindow testID="files" />
  </FolderCacheContext.Provider>,
);
