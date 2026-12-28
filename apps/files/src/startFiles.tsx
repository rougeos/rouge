import { randomUUID, type UUID } from "node:crypto";
import { Component, type ReactNode } from "react";
import type { serveFileRequests, serveShowRequests, ShowAnswer } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import type { LiveDb } from "@rouge-kit/live-query";
import {
  isWindowlessStart, log, onClosing, onLaunch, quit, render, setUnfinishedWork, Window,
  type ClosingReason, type Launch, type WindowSize,
} from "@rouge-kit/react";
import { dialogRequest, type CheckChoice, type Dialog } from "./dialogRequest.ts";
import { FileDialogs } from "./fileDialogs.tsx";
import { fileRequestServer } from "./fileRequests.ts";
import { Files } from "./files.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { matchItem, noAnswer } from "./showItem.ts";
import type { VisitHandler } from "./useNavigation.ts";
import type { thumbnailStore } from "./thumbnailStore.ts";
import { TransferRequests } from "./transferRequests.ts";
import { VisibleDetails } from "./visibleDetails.ts";
import { FilesWindows } from "./windowState.ts";

// The cache and database belong to the process. Only an explicit close of a
// browser retires its key. A dialog or transfer never answers for it.
export async function startFiles(
  home: string, db: LiveDb, key?: string,
  identify = process.platform === "linux" ? identifyEntries : undefined,
  serve?: typeof serveShowRequests,
  thumbnails?: ReturnType<typeof thumbnailStore>,
  serveDialogs?: typeof serveFileRequests,
) {
  // Only the session queue owns Kit's work summary. Transfer commands need
  // a presenter for that queue's Quit question even after the last browser closes.
  const cache = new FolderCache(home, undefined, undefined, undefined, { setUnfinishedWork, quit },
    new TransferRequests(db), { isHome: true, store: thumbnails });
  let active: ReturnType<FilesWindows["open"]> | undefined;
  type Answer = (window: string | false) => void;
  // A verified request holds its listing until the screen subscribes.
  let pending: {
    pin: AbortController;
    opening?: VisibleDetails;
    path?: string;
    restoreKey?: string;
    isOpenRequest: boolean;
    answer?: Answer;
  } | undefined;
  let dispose = () => {};
  let stopLaunches = () => {};
  let stopShowing = () => {};
  let stopChoosing = () => {};
  let showing: AbortController | undefined;
  const cancelShow = () => showing?.abort();
  let finished = false;
  const requests: { launch: Launch; answer?: Answer }[] = [];
  // Hold one later offer while trying the requested folders. Only restore if none opened.
  let offered: { key: string; id: string; answer: (window: string | false | undefined) => void } | undefined;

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
    cancelShow();
    offered?.answer(false);
    offered = undefined;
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
    stopShowing();
    stopChoosing();
    dispose();
    for (const end of dialogs) {
      try {
        end();
      } catch {
        log("[Files] A dialog listener failed during shutdown");
      }
    }
    dialogs.clear();
    void thumbnails?.close();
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
    // The production entry point must wait for an access selector. Otherwise
    // Kit grants the caller's requested default without showing the choice.
    const choices = serveDialogs && identify ? fileRequestServer({ cache, requestDialog }) : undefined;
    if (choices && serveDialogs) stopChoosing = serveDialogs(choices.server);
    // Kit remembers the first frame's ID. Reserve it without saving a row
    // or answering an Open until the folder is accepted.
    let first: { readonly id: string; readonly saved?: string; readonly reserved?: UUID } | undefined;
    let lifetime = 0;
    let markClaimed!: () => void;
    const claimed = new Promise<void>(resolve => { markClaimed = resolve; });

    // A visible start must claim Kit's initial window even if the first
    // request is refused before React has committed anything.
    class FilesRoot extends Component<{ readonly children: ReactNode }> {
      componentDidMount() {
        if (this.props.children) markClaimed();
      }

      componentDidUpdate() {
        if (this.props.children) markClaimed();
      }

      componentDidCatch(error: Error) {
        finish("ended");
        throw error;
      }

      render() {
        if (!choices) return this.props.children;
        return (
          <>
            {this.props.children}
            <FileDialogs requests={choices} cache={cache} />
          </>
        );
      }
    }

    // Finish the current visit before checking another one. A refusal cannot
    // supersede an accepted request or swallow a later Activate.
    const advance = () => {
      while (!finished && !pending && requests.length) {
        const { launch, answer } = requests.shift()!;
        const restoreKey = launch.kind === "activate" || launch.kind === "restore" ? key : undefined;
        key = undefined;
        void visit(restoreKey, launch.kind === "open" ? launch.paths : undefined, answer)
          .catch(() => log("[Files] Unable to open a window"));
      }
      if (!finished && !pending && offered) {
        const { key, id, answer } = offered;
        offered = undefined;
        void visit(key, undefined, answer, id).catch(() => log("[Files] Unable to open a window"));
      }
    };
    const release = (answer: string | false = false) => {
      pending?.answer?.(answer);
      pending?.pin.abort();
      pending = undefined;
      if (active && offered) {
        offered.answer(undefined);
        offered = undefined;
      }
      if (requests.length || offered) {
        queueMicrotask(advance);
      }
    };
    const source = {
      get opening() { return pending?.opening; },
      edits: process.platform === "linux" ? {
        prepareCreateFolder: cache.prepareCreateFolder.bind(cache),
        prepareRename: cache.prepareRename.bind(cache),
      } : undefined,
      get: cache.get.bind(cache),
      preload: cache.preload.bind(cache),
      readThumbnail: cache.readThumbnail.bind(cache),
      observeDetails: cache.observeDetails.bind(cache),
      sortReading: cache.sortReading.bind(cache),
      subscribeSort: cache.subscribeSort.bind(cache),
      subscribe(path: string, notify: () => void) {
        // Session end can run between a render and its passive subscription.
        if (finished) {
          return () => {};
        }
        const unsubscribe = cache.subscribe(path, notify);
        if (pending?.path === path) {
          release(active?.id);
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
      render(choices ? <FilesRoot>{null}</FilesRoot> : null);
    };
    // A refused delete leaves the saved row in place. The controller has
    // already stopped, so never let that row keep this window alive.
    const retire = (browser: typeof active | string, reason: "closed" | "failed" = "closed") => {
      try {
        if (typeof browser === "string") windows.retire(browser, reason);
        else browser?.finish("closed");
      } catch {
        log("[Files] Unable to remove the saved window");
      }
    };
    const close = (instance: number) => {
      if (finished || instance !== lifetime) {
        return;
      }
      // A provisional Open frame does not own a later restore, even during its read.
      const restoring = first?.reserved ? undefined : pending?.restoreKey ?? key;
      cancel();
      key = undefined;
      retire(active ?? restoring);
      active = undefined;
      dismiss();
    };
    const openBrowser = (row?: string) => {
      active = windows.open(row, identify
        ? (state, signal) => cache.observeSelection(state, signal, identify)
        : undefined, cache);
      if (first && ((first.saved ?? first.reserved) !== active.key || first.id !== active.id)) {
        // An Open can supersede a restore, or another row can claim the
        // placement while the folder loads. Mount with the accepted ID.
        lifetime++;
      } else if (earlySize) {
        keepSize(earlySize);
      }
      first = undefined;
      earlySize = undefined;
      active.subscribeVisit(() => {
        // A local visit wins over an external read still in progress.
        if (pending && pending.path !== active?.get().path) {
          cancel();
        }
      });
      return active;
    };

    // Register before rendering. A request can also start Files windowless.
    if (serve) stopShowing = serve(async (request, turn) => {
      if (finished || first || pending || requests.length || offered || key || showing || turn.signal.aborted) return noAnswer;
      if (!identify) return { kind: "unconfirmed", reason: "noProof" };
      const pin = new AbortController();
      showing = pin;
      const signal = AbortSignal.any([pin.signal, turn.signal]);
      let resolve!: (answer: ShowAnswer) => void;
      const promise = new Promise<ShowAnswer>(answer => { resolve = answer; });
      signal.addEventListener("abort", () => resolve(noAnswer), { once: true });
      let stop = active?.subscribeVisit(cancelShow);
      try {
        const before = active?.visit;
        const item = await Promise.race([matchItem(cache, request, signal, identify), promise]);
        if ("kind" in item) return item;
        const { path, name, listing, proof } = item;
        const current = () => !signal.aborted && cache.get(path) === listing;
        if (!current() || active?.visit !== before) return noAnswer;

        // With no browser, come forward only after the match, before
        // opening the first window. Otherwise wait for the current visit.
        const isNew = !active;
        let browser = active;
        if (!browser) {
          if (!turn.comeForward()) return noAnswer;
          const created = windows.create(path);
          try {
            browser = openBrowser(created);
            browser.reveal(path, name, proof);
          } catch (error) {
            active?.finish("ended");
            active = undefined;
            retire(created, "failed");
            throw error;
          }
        }
        let expected = browser.visit;
        const valid = () => current() && active?.key === browser.key && browser.visit === expected;
        show(go => go(path, {
          isNew,
          windowId: browser.id,
          signal,
          select() {
            if (!valid() || (!isNew && !turn.comeForward(browser.id))) {
              resolve(noAnswer);
              return false;
            }
            if (!isNew) {
              stop?.();
              try {
                browser.reveal(path, name, proof);
                expected = browser.visit;
              } catch {
                resolve(noAnswer);
                return false;
              }
            }
            stop = browser.subscribeVisit(cancelShow);
            return true;
          },
          async onPresented(state) {
            if (!state || signal.aborted || state !== browser.get() || state.path !== path
              || state.selected.length !== 1 || state.selected[0] !== name) {
              resolve(noAnswer);
              return;
            }
            const reading = cache.pendingMountRead(path, listing, signal);
            const same = !reading || await reading;
            resolve(same && valid() && state === browser.get() ? { kind: "shown" } : noAnswer);
          },
        }));
        return await promise;
      } finally {
        stop?.();
        showing = undefined;
        pin.abort();
      }
    });

    const show = (visit?: VisitHandler) => {
      // React can keep these props for the rest of the window's life.
      // Release the verified listing once navigation takes the visit.
      const deliver: VisitHandler | undefined = visit && (go => {
        const once = visit;
        visit = undefined;
        once?.(go);
      });
      const instance = lifetime;
      const current = active?.key ?? first?.saved;
      const resize = (size: WindowSize) => {
        if (!finished && instance === lifetime) keepSize(size);
      };
      render(
        <FilesRoot>
          <Window
            key={instance}
            id={active?.id ?? first?.id}
            initialSize={current === undefined ? undefined : windows.size(current)}
            onResizeEnd={resize}
            onClose={() => close(instance)}
          >
            {active && (
              <FilesWindowContext.Provider value={active}>
                <FolderCacheContext.Provider value={source}>
                  <Files isAppWindow testID="files" onVisit={deliver} onSearch={cancelShow} />
                </FolderCacheContext.Provider>
              </FilesWindowContext.Provider>
            )}
          </Window>
        </FilesRoot>,
      );
    };

    // The first launch tells us which ID must be on the very first frame.
    let isStarted = windowless;
    const start = (saved = key) => {
      if (isStarted) return;
      isStarted = true;
      const id = saved === undefined ? undefined : windows.placement(saved);
      if (id !== undefined) {
        first = { saved, id };
      } else {
        const reserved = randomUUID();
        first = { reserved, id: saved === undefined ? windows.nextPlacement() ?? reserved : reserved };
      }
      show();
    };

    const visit = async (
      restoreKey?: string, paths?: readonly (string | Buffer)[], answer?: Answer, offeredId?: string,
    ) => {
      if (finished || pending || (!paths && active)) {
        return;
      }
      start(restoreKey);
      const pin = new AbortController();
      cancelShow();
      pending = { pin, restoreKey, isOpenRequest: paths !== undefined, answer };
      const current = active;
      let created: string | undefined;
      let shown = false;
      const hasChangedPlacement = () => offeredId !== undefined && restoreKey !== undefined && windows.placement(restoreKey) !== offeredId;
      try {
        const before = current?.visit;
        let path: string | undefined;
        let direction: "ascending" | "descending" = "ascending";
        if (paths) {
          path = await cache.prepareRequest(paths, pin.signal);
        } else {
          if (hasChangedPlacement()) return;
          const saved = restoreKey === undefined ? undefined : windows.get(restoreKey);
          path = restoreKey === undefined ? "" : saved?.path;
          direction = saved?.direction ?? "ascending";
          if (path === undefined) {
            throw new Error("Unknown Files window");
          }
          pin.signal.addEventListener("abort", cache.subscribe(path, () => {}), { once: true });
          await cache.prepareForOpen(path);
        }
        if (!current && path !== undefined && !pin.signal.aborted) {
          const listing = cache.get(path);
          if (listing?.entries.length) {
            const opening = new VisibleDetails(cache, path, listing);
            pending.opening = opening;
            const size = restoreKey === undefined ? earlySize : windows.size(restoreKey);
            await opening.prepare(direction, pin.signal, size?.height);
          }
        }
        if (pin.signal.aborted || path === undefined || active?.visit !== before || hasChangedPlacement()) {
          return;
        }
        if (current?.get().path === path) {
          release(active?.id);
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
            if (active?.visit !== before) {
              cancel();
              return;
            }
            try {
              go(target);
            } catch (error) {
              // Navigation writes before changing search or history. Only a
              // failed visit still on its original state can be refused here.
              if (pending?.pin !== pin || active?.visit !== before) throw error;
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
          openBrowser(restoreKey ?? created);
          show();
        }
        shown = true;
      } catch (error) {
        if (pending?.pin === pin && !current && active) {
          active.finish("ended");
          active = undefined;
        }
        if (created) retire(created, "failed");
        throw error;
      } finally {
        if (pending?.pin === pin && !shown) {
          if (!active && first && !requests.length) {
            await claimed;
          }
          if (pending?.pin === pin) {
            release();
            if (!active && !windowless && !requests.length && !offered) {
              dismiss();
            }
          }
        }
      }
    };

    render(choices ? <FilesRoot>{null}</FilesRoot> : null);
    stopLaunches = onLaunch(launch => {
      if (finished) return false;
      if (launch.kind === "action") return;
      if (launch.kind === "restore") {
        if (active || offered || (pending && !pending.isOpenRequest)) return;
        // Files has one browser. Keep the other saved rows for later offers.
        const saved = windows.restoreKey(launch.windows);
        if (saved === undefined) {
          if (!isStarted) {
            isStarted = true;
            const hidden = <Window isShown={false} onClose={() => {}} />;
            render(choices ? <FilesRoot>{hidden}</FilesRoot> : hidden);
          }
          return;
        }
        if (pending) {
          const id = windows.placement(saved);
          if (id === undefined || !launch.windows.includes(id)) return;
          return new Promise<string | false | undefined>(answer => { offered = { key: saved, id, answer }; });
        }
        key = saved;
      }
      start();
      if (launch.kind === "open" || launch.kind === "restore") {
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
