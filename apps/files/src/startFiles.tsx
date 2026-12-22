import { Component } from "react";
import type { LiveDb } from "@rouge-kit/live-query";
import { onClosing, render, type ClosingReason } from "@rouge-kit/react";
import { Files } from "./files.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { FilesWindows } from "./windowState.ts";

// Owns the supplied connection for this single-window process. The launcher
// supplies a key only when restoring a particular window.
export async function startFiles(home: string, db: LiveDb, key?: string) {
  const cache = new FolderCache(home);
  let release: (() => void) | undefined;
  let initialPath: string;
  let dispose = () => {};
  let finished = false;
  let window: ReturnType<FilesWindows["open"]> | undefined;
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    dispose();
    release = undefined;
    cache.close();
    try {
      window?.finish(reason);
    } finally {
      db.raw.close();
    }
  };
  const source = {
    get: cache.get.bind(cache),
    preload: cache.preload.bind(cache),
    subscribe(path: string, notify: () => void) {
      const unsubscribe = cache.subscribe(path, notify);
      if (path === initialPath) {
        release?.();
        release = undefined;
      }
      return unsubscribe;
    },
  };

  try {
    window = new FilesWindows(db).open(key);
    dispose = onClosing(finish);

    // Kit schedules the first render, so mount errors arrive after render returns.
    class FilesRoot extends Component {
      componentDidCatch(error: Error) {
        finish("ended");
        throw error;
      }

      render() {
        return (
          <FilesWindowContext.Provider value={window}>
            <FolderCacheContext.Provider value={source}>
              <Files isAppWindow testID="files" />
            </FolderCacheContext.Provider>
          </FilesWindowContext.Provider>
        );
      }
    }

    // Pin only the initial listing through the first real subscription.
    // On restore Home can populate the sidebar independently of that listing.
    initialPath = window.get().path;
    release = cache.subscribe(initialPath, () => {});
    if (initialPath !== "") {
      void cache.preload("");
    }
    await cache.preload(initialPath);
    if (!finished) {
      render(<FilesRoot />);
    }
  } catch (error) {
    finish("ended");
    throw error;
  }
}
