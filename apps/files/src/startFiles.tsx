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
  const pins = new Map<string, () => void>();
  let dispose = () => {};
  let finished = false;
  let window: ReturnType<FilesWindows["open"]> | undefined;
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    dispose();
    pins.clear();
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
      pins.get(path)?.();
      pins.delete(path);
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

    // Keep oversized listings alive until the real reader subscribes.
    const paths = new Set(["", window.get().path]);
    await Promise.all(Array.from(paths, path => {
      pins.set(path, cache.subscribe(path, () => {}));
      return cache.preload(path);
    }));
    if (!finished) {
      render(<FilesRoot />);
    }
  } catch (error) {
    finish("ended");
    throw error;
  }
}
