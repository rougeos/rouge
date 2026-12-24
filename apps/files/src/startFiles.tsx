import { randomUUID } from "node:crypto";
import { Component, type ReactNode } from "react";
import { identifyEntries } from "@rouge-kit/fs";
import type { LiveDb } from "@rouge-kit/live-query";
import {
  isWindowlessStart, log, onClosing, onLaunch, quit, render, setUnfinishedWork, Window,
  type ClosingReason, type Launch, type WindowSize,
} from "@rouge-kit/react";
import { dialogRequest, type CheckChoice, type Dialog } from "./dialogRequest.ts";
import { Files } from "./files.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { FilesWindows } from "./windowState.ts";

// The cache and database belong to the process. Only an explicit close of a
// browser retires its key. A dialog or transfer never answers for it.
export async function startFiles(
  home: string, db: LiveDb, key?: string,
  identify = process.platform === "linux" ? identifyEntries : undefined,
) {
  // Only the session queue owns Kit's work summary. Transfer commands need
  // a presenter for that queue's Quit question even after the last browser closes.
  const cache = new FolderCache(home, undefined, undefined, undefined, { setUnfinishedWork, quit });
  let active: ReturnType<FilesWindows["open"]> | undefined;
  type Answer = (window: string | false) => void;
  // A verified request holds its listing until the screen subscribes.
  let pending: { pin: AbortController; path?: string; restoreKey?: string; answer?: Answer } | undefined;
  let dispose = () => {};
  let stopLaunches = () => {};
  let finished = false;
  const requests: { launch: Launch; answer?: Answer }[] = [];

  // Dialogs share the session's cache, never the browser's lifetime or queue.
  const dialogs = new Set<() => void>();
  const requestDialog = (dialog: Dialog, caller: AbortSignal, check?: CheckChoice) => {
    if (finished) {
      throw new Error("Files session ended");
    }
    if (check && !identify) throw new Error("File identities unavailable");
    const request = dialogRequest(cache, dialog, caller, undefined, check && identify ? { identify, check } : undefined);
    dialogs.add(request.dispose);
    void request.result.then(() => dialogs.delete(request.dispose));
    return request;
  };

  const cancel = () => {
    pending?.answer?.(false);
    for (const request of requests.splice(0)) request.answer?.(false);
    pending?.pin.abort();
    pending = undefined;
  };
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    // Stop admission before canceling visits or disposing dialogs can call back.
    cache.transfers.end();
    cancel();
    stopLaunches();
    dispose();
    for (const end of dialogs) {
      try {
        end();
      } catch {
        log("[Files] A dialog listener failed during shutdown");
      }
    }
    dialogs.clear();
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
    const windowless = isWindowlessStart();
    // Kit remembers the first frame's ID. Reserve it without saving a row
    // or answering an Open until the folder is accepted.
    let first: { saved?: string; reserved?: ReturnType<typeof randomUUID> } | undefined;
    const claim = (saved = key) => {
      first = windowless ? undefined : saved !== undefined && windows.get(saved)
        ? { saved }
        : { reserved: randomUUID() };
    };
    let lifetime = 0;
    let markClaimed!: () => void;
    const claimed = new Promise<void>(resolve => { markClaimed = resolve; });

    // A visible start must claim Kit's initial window even if the first
    // request is refused before React has committed anything.
    class FilesRoot extends Component<{ readonly children: ReactNode }> {
      componentDidMount() {
        markClaimed();
      }

      componentDidCatch(error: Error) {
        finish("ended");
        throw error;
      }

      render() {
        return this.props.children;
      }
    }

    // Finish the current visit before checking another one. A refusal cannot
    // supersede an accepted request or swallow a later Activate.
    const advance = () => {
      while (!finished && !pending && requests.length) {
        const { launch, answer } = requests.shift()!;
        const restoreKey = launch.kind === "activate" ? key : undefined;
        key = undefined;
        void visit(restoreKey, launch.kind === "open" ? launch.paths : undefined, answer)
          .catch(() => log("[Files] Unable to open a window"));
      }
    };
    const release = (answer: string | false = false) => {
      pending?.answer?.(answer);
      pending?.pin.abort();
      pending = undefined;
      if (requests.length) {
        queueMicrotask(advance);
      }
    };
    const source = {
      get: cache.get.bind(cache),
      preload: cache.preload.bind(cache),
      subscribe(path: string, notify: () => void) {
        // Session end can run between a render and its passive subscription.
        if (finished) {
          return () => {};
        }
        const unsubscribe = cache.subscribe(path, notify);
        if (pending?.path === path) {
          release(active?.key);
        }
        return unsubscribe;
      },
    };
    // The first visible window may be resized before a fresh launch has a row.
    let earlySize: WindowSize | undefined;
    const keepSize = (size: WindowSize) => {
      const current = active?.key ?? first?.saved;
      if (current === undefined) {
        earlySize = size;
        return;
      }
      try {
        windows.resize(current, size);
      } catch {
        log("[Files] Unable to keep the window size");
      }
    };
    const dismiss = () => {
      first = undefined;
      earlySize = undefined;
      lifetime++;
      render(null);
    };
    // A refused delete leaves the saved row in place. The controller has
    // already stopped, so never let that row keep this window alive.
    const retire = (browser: typeof active | string) => {
      try {
        if (typeof browser === "string") windows.retire(browser);
        else browser?.finish("closed");
      } catch {
        log("[Files] Unable to remove the saved window");
      }
    };
    const close = (instance: number) => {
      if (finished || instance !== lifetime) {
        return;
      }
      const restoring = pending?.restoreKey ?? key;
      cancel();
      key = undefined;
      retire(active ?? restoring);
      active = undefined;
      dismiss();
    };
    const show = (visit?: (go: (path: string) => void) => void) => {
      const instance = lifetime;
      const current = active?.key ?? first?.saved;
      const resize = (size: WindowSize) => {
        if (!finished && instance === lifetime) keepSize(size);
      };
      render(
        <FilesRoot>
          <Window
            key={instance}
            id={current ?? first?.reserved}
            initialSize={current === undefined ? undefined : windows.size(current)}
            onResizeEnd={resize}
            onClose={() => close(instance)}
          >
            {active && (
              <FilesWindowContext.Provider value={active}>
                <FolderCacheContext.Provider value={source}>
                  <Files isAppWindow testID="files" onVisit={visit} />
                </FolderCacheContext.Provider>
              </FilesWindowContext.Provider>
            )}
          </Window>
        </FilesRoot>,
      );
    };

    // The window waits for the first launch: after a restart that says which window it is, and an
    // `id` holds from a window's first render. A windowless start has none to show.
    let isStarted = windowless;
    const start = (saved?: string) => {
      if (!isStarted) {
        isStarted = true;
        claim(saved);
        show();
      }
    };

    const visit = async (restoreKey?: string, paths?: readonly (string | Buffer)[], answer?: Answer) => {
      if (finished || pending || (!paths && active)) {
        return;
      }
      start(restoreKey);
      const pin = new AbortController();
      pending = { pin, restoreKey, answer };
      const current = active;
      let created: string | undefined;
      let shown = false;
      try {
        const before = current?.get();
        let path: string | undefined;
        if (paths) {
          path = await cache.prepareRequest(paths, pin.signal);
        } else {
          path = restoreKey === undefined ? "" : windows.get(restoreKey)?.path;
          if (path === undefined) {
            throw new Error("Unknown Files window");
          }
          pin.signal.addEventListener("abort", cache.subscribe(path, () => {}), { once: true });
          await cache.prepareForOpen(path);
        }
        if (pin.signal.aborted || path === undefined || active?.get() !== before) {
          return;
        }
        if (before?.path === path) {
          release(active?.key);
          return;
        }
        // A synchronous render can commit the visit and release this pin.
        pending.path = path;
        if (active) {
          // The screen owns its history and search. Check again at commit
          // in case a newer request or local navigation won the race.
          const target = path;
          show(go => {
            if (pending?.pin !== pin || pin.signal.aborted) return;
            if (active?.get() !== before) {
              cancel();
              return;
            }
            try {
              go(target);
            } catch (error) {
              // Navigation writes before changing search or history. Only a
              // failed visit still on its original state can be refused here.
              if (pending?.pin !== pin || active?.get() !== before) throw error;
              release();
              log("[Files] Unable to save a folder visit");
            }
          });
        } else {
          if (path !== "") {
            void cache.preload("");
          }
          if (restoreKey === undefined) {
            created = windows.create(path, first?.reserved);
          }
          active = windows.open(restoreKey ?? created, identify
            ? (state, signal) => cache.observeSelection(state, signal, identify)
            : undefined);
          if (first && (first.saved ?? first.reserved) !== active.key) {
            // An initial Open can supersede a restore. Give it its own window.
            lifetime++;
          } else if (earlySize) {
            keepSize(earlySize);
          }
          first = undefined;
          earlySize = undefined;
          active.subscribe(() => {
            // A local visit wins over an external read still in progress.
            if (pending && pending.path !== active?.get().path) {
              cancel();
            }
          });
          show();
        }
        shown = true;
      } catch (error) {
        if (pending?.pin === pin && !current && active) {
          if (created) retire(active);
          else active.finish("ended");
          active = undefined;
        } else if (created) {
          retire(created);
        }
        throw error;
      } finally {
        if (pending?.pin === pin && !shown) {
          if (!active && !windowless && !requests.length) {
            await claimed;
          }
          if (pending?.pin === pin) {
            release();
            if (!active && !windowless && !requests.length) {
              dismiss();
            }
          }
        }
      }
    };

    render(null);
    stopLaunches = onLaunch(launch => {
      if (finished) return false;
      if (launch.kind === "action") return;
      if (launch.kind === "restore") {
        // Files shows one window: the one in front of those it still has.
        const saved = launch.windows.find(id => windows.get(id));
        if (saved === undefined) {
          // Nothing to bring back: the window the process started with is not wanted.
          if (!isStarted) {
            isStarted = true;
            render(<Window isShown={false} onClose={() => {}} />);
          }
          return;
        }
        if (active || pending) return;
        key = saved;
        if (!isStarted) {
          isStarted = true;
          claim();
          // A windowless start has no window yet: the visit renders it.
          if (!windowless) show();
        }
        return new Promise<string | false>(answer => {
          requests.push({ launch: { kind: "activate" }, answer });
          advance();
        });
      }
      start();
      if (launch.kind === "open") {
        return new Promise<string | false>(answer => {
          requests.push({ launch, answer });
          advance();
        });
      }
      requests.push({ launch });
      advance();
    });
    if (windowless && !finished) {
      await cache.preload("");
    }
    const open = (restoreKey?: string, paths?: readonly (string | Buffer)[]) => visit(restoreKey, paths);
    return { cache, open, requestDialog };
  } catch (error) {
    finish("ended");
    throw error;
  }
}
