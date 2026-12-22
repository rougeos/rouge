import { Component, type ReactNode } from "react";
import type { LiveDb } from "@rouge-kit/live-query";
import { isWindowlessStart, log, onClosing, onLaunch, render, Window, type ClosingReason } from "@rouge-kit/react";
import { Files } from "./files.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { FilesWindows } from "./windowState.ts";

// The cache and database belong to the process. Only an explicit close of a
// window retires its key. Kit currently presents one window at a time.
export async function startFiles(home: string, db: LiveDb, key?: string) {
  const cache = new FolderCache(home);
  let active: ReturnType<FilesWindows["open"]> | undefined;
  let dispose = () => {};
  let stopLaunches = () => {};
  let finished = false;
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    stopLaunches();
    dispose();
    cache.close();
    try {
      active?.finish(reason);
    } finally {
      db.raw.close();
    }
  };

  try {
    const windows = new FilesWindows(db);
    dispose = onClosing(finish);

    // Kit schedules each render. A mount error arrives after render returns.
    class FilesRoot extends Component<{ readonly children: ReactNode }> {
      componentDidCatch(error: Error) {
        finish("ended");
        throw error;
      }

      render() {
        return this.props.children;
      }
    }

    const open = async (restoreKey?: string) => {
      if (finished || active) {
        return;
      }
      const current = windows.open(restoreKey);
      active = current;
      const initialPath = current.get().path;
      // Pin a large listing until this particular window subscribes to it.
      let release: (() => void) | undefined;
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
      const close = () => {
        if (finished || active !== current) {
          return;
        }
        release?.();
        current.finish("closed");
        active = undefined;
        render(null);
      };

      try {
        release = cache.subscribe(initialPath, () => {});
        if (initialPath !== "") {
          void cache.preload("");
        }
        await cache.prepareForOpen(initialPath);
        if (finished) {
          return;
        }
        render(
          <FilesRoot>
            <Window key={current.key} onClose={close}>
              <FilesWindowContext.Provider value={current}>
                <FolderCacheContext.Provider value={source}>
                  <Files isAppWindow testID="files" />
                </FolderCacheContext.Provider>
              </FilesWindowContext.Provider>
            </Window>
          </FilesRoot>,
        );
      } catch (error) {
        release?.();
        if (!finished) {
          current.finish(restoreKey === undefined ? "closed" : "ended");
          active = undefined;
        }
        throw error;
      }
    };

    if (isWindowlessStart()) {
      render(null);
      await cache.preload("");
    } else {
      await open(key);
    }
    if (!finished) {
      // Kit delivers the initial launch too. Repeated activation while the
      // window is open brings it forward without changing its saved view.
      stopLaunches = onLaunch(launch => {
        if (launch.kind === "action") {
          return;
        }
        if (launch.kind === "open") {
          // Until Files handles external folders, activate without touching
          // the supplied paths or printing them in a diagnostic.
          log(`[Files] Open unsupported, path count ${launch.paths.length}`);
        }
        void open().catch(() => log("[Files] Unable to open a window"));
      });
    }
    return { cache, open };
  } catch (error) {
    finish("ended");
    throw error;
  }
}
