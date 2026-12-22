import { homedir } from "node:os";
import { join } from "node:path";
import { Component } from "react";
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
let releaseHome: (() => void) | undefined;

const source = {
  get: cache.get.bind(cache),
  preload: cache.preload.bind(cache),
  subscribe(path: string, notify: () => void) {
    const unsubscribe = cache.subscribe(path, notify);
    if (path === "" && releaseHome) {
      releaseHome();
      releaseHome = undefined;
    }
    return unsubscribe;
  },
};

function closeCache() {
  releaseHome = undefined;
  cache.close();
}

// Kit schedules the first render. A mount failure happens after render() returns,
// so the root error boundary must also close the cache.
class FilesRoot extends Component {
  componentDidCatch(error: Error) {
    closeCache();
    throw error;
  }

  render() {
    return (
      <FolderCacheContext.Provider value={source}>
        <Files isAppWindow testID="files" />
      </FolderCacheContext.Provider>
    );
  }
}

try {
  // A large Home can exceed the idle budget. Retain the snapshot until React
  // has actually installed a Home reader.
  releaseHome = cache.subscribe("", () => {});
  await cache.preload("");
  render(<FilesRoot />);
} catch (error) {
  closeCache();
  throw error;
}
