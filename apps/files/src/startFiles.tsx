import { randomUUID, type UUID } from "node:crypto";
import { Component, type ContextType, type ReactNode } from "react";
import type { serveFileRequests, serveShowRequests, ShowAnswer, ShownItem, ShowTurn } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import type { LiveDb } from "@rouge-kit/live-query";
import type { keepInDock } from "@rouge-kit/system/dock-folders";
import type { Disks } from "@rouge-kit/system/disks";
import {
  crashedRun, currentRun, forgetCrashedWindow, isWindowlessStart, log, onClosing, onLaunch, quit,
  render, setUnfinishedWork, Window,
  type ClosingReason, type WindowSize,
} from "@rouge-kit/react";
import { dialogRequest, type CheckChoice, type Dialog } from "./dialogRequest.ts";
import { FileDialogs } from "./fileDialogs.tsx";
import { fileRequestServer } from "./fileRequests.ts";
import { Files } from "./files.tsx";
import { FilesWindow } from "./filesWindow.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { matchItem, noAnswer } from "./showItem.ts";
import type { VisitHandler } from "./useNavigation.ts";
import type { VolumeLocation } from "./useExternalDisks.ts";
import type { thumbnailStore } from "./thumbnailStore.ts";
import { TransferRequests } from "./transferRequests.ts";
import { VisibleDetails } from "./visibleDetails.ts";
import { FilesWindows, type SavedWindow } from "./windowState.ts";

// The cache and database belong to the process. Only an explicit close of a
// browser retires its key. A dialog or transfer never answers for it.
export async function startFiles(
  home: string, db: LiveDb, key?: string,
  identify = process.platform === "linux" ? identifyEntries : undefined,
  serve?: typeof serveShowRequests,
  thumbnails?: ReturnType<typeof thumbnailStore>,
  serveDialogs?: typeof serveFileRequests,
  disks?: Disks,
  keepFolder?: typeof keepInDock,
) {
  // Only the session queue owns Kit's work summary. Transfer commands need
  // a presenter for that queue's Quit question even after the last browser closes.
  const cache = new FolderCache(home, undefined, undefined, undefined, { setUnfinishedWork, quit },
    new TransferRequests(db), { isHome: true, store: thumbnails });
  type Controller = ReturnType<FilesWindows["open"]>;
  type Answer = (window: string | false) => void;
  type Request = { readonly paths?: readonly (string | Buffer)[]; readonly answer?: Answer };
  interface Browser {
    // A placement may be reused. The record, React key and queue belong to this lifetime only.
    instance: number;
    id: string;
    saved?: string;
    restored?: SavedWindow;
    reserved?: UUID;
    earlySize?: WindowSize;
    shownSize: { current: WindowSize | undefined };
    active?: Controller;
    source?: ContextType<typeof FolderCacheContext>;
    focused: number;
    frame?: ReactNode;
    requests: Request[];
    // A cold Open gets its own placement. Later offers wait for its result.
    offers: { rows: SavedWindow[]; answer: Answer }[];
    pending?: {
      pin: AbortController;
      opening?: VisibleDetails;
      path?: string;
      answer?: Answer;
    };
  }
  const browsers = new Set<Browser>();
  let instance = 0;
  let focus = 0;
  const target = () => {
    let last: Browser | undefined;
    for (const browser of browsers) {
      if (!last || browser.focused > last.focused) {
        last = browser;
      }
    }
    return last;
  };
  let provisional: Browser | undefined;
  let dispose = () => {};
  let stopLaunches = () => {};
  let stopShowing = () => {};
  let stopChoosing = () => {};
  let showing: { pin: AbortController; owner?: Browser } | undefined;
  let finished = false;

  // Dialogs share the session's cache, never the browser's lifetime or queue.
  const dialogs = new Set<() => void>();
  const requestDialog = (dialog: Dialog, caller: AbortSignal, check?: CheckChoice) => {
    if (finished) {
      throw new Error("Files session ended");
    }
    if (check && !identify) { throw new Error("File identities unavailable"); }
    const request = dialogRequest(cache, dialog, caller, undefined, check && identify ? { identify, check } : undefined);
    dialogs.add(request.dispose);
    void request.result.then(() => dialogs.delete(request.dispose));
    return request;
  };

  const cancelShow = (browser: Browser) => {
    if (showing?.owner === browser) {
      showing.pin.abort();
    }
  };
  const cancel = (browser: Browser) => {
    cancelShow(browser);
    browser.offers.splice(0).forEach(offer => offer.answer(false));
    browser.pending?.answer?.(false);
    browser.requests.splice(0).forEach(request => request.answer?.(false));
    browser.pending?.pin.abort();
    browser.pending = undefined;
  };
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    // Stop admission before canceling visits or disposing dialogs can call back.
    cache.transfers.end();
    showing?.pin.abort();
    browsers.forEach(cancel);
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
      browsers.forEach(browser => browser.active?.finish(reason));
    } finally {
      db.raw.close();
    }
  };

  try {
    const run = currentRun();
    const windows = new FilesWindows(db, run);
    dispose = onClosing(finish);
    const windowless = isWindowlessStart();
    // The production entry point must wait for an access selector. Otherwise
    // Kit grants the caller's requested default without showing the choice.
    const choices = serveDialogs && identify ? fileRequestServer({ cache, requestDialog }) : undefined;
    if (choices && serveDialogs) { stopChoosing = serveDialogs(choices.server); }
    let markClaimed!: () => void;
    const claimed = new Promise<void>(resolve => { markClaimed = resolve; });

    // A visible start must claim Kit's initial window even if the first
    // request is refused before React has committed anything.
    class FilesRoot extends Component<{ readonly children: ReactNode }> {
      componentDidMount() {
        if (this.props.children) { markClaimed(); }
      }

      componentDidUpdate() {
        if (this.props.children) { markClaimed(); }
      }

      componentDidCatch(error: Error) {
        finish("ended");
        throw error;
      }

      render() {
        if (!choices) { return this.props.children; }
        return (
          <>
            {this.props.children}
            <FileDialogs requests={choices} cache={cache} />
          </>
        );
      }
    }

    let isStarted = windowless;
    const reserve = (saved?: string, id = saved === undefined ? undefined : windows.placement(saved)) => {
      let reserved: UUID | undefined;
      if (id === undefined) {
        reserved = randomUUID();
        id = reserved;
      }
      const browser: Browser = {
        instance: ++instance,
        id: saved === undefined && !browsers.size ? windows.nextPlacement() ?? id : id,
        saved,
        reserved,
        shownSize: { current: undefined },
        requests: [],
        offers: [],
        focused: 0,
      };
      browsers.add(browser);
      return browser;
    };
    const draw = () => {
      const frames = Array.from(browsers, browser => browser.frame).filter(Boolean);
      render(choices || frames.length ? <FilesRoot>{frames.length ? frames : null}</FilesRoot> : null);
    };
    // A failed database write must not keep a closed browser alive.
    const retire = (row: string | Controller | undefined, reason: "closed" | "failed", saved?: SavedWindow) => {
      try {
        if (typeof row === "string") {
          windows.retire(row, reason, saved);
        } else {
          row?.finish("closed");
        }
      } catch {
        if (saved) {
          try {
            windows.rememberClose(saved);
          } catch {
            // The in-memory exclusion lasts through this run.
          }
        }
        log("[Files] Unable to remove the saved window");
      }
    };
    const close = (browser: Browser, instance: number) => {
      if (finished || browser.instance !== instance) {
        return;
      }
      // A refused Open's temporary window is still visible until the saved
      // offer is ready. Closing it cancels the reads without retiring any row.
      if (browser === provisional) {
        provisional = undefined;
        browsers.forEach(cancel);
        browsers.clear();
      } else {
        if (!browsers.delete(browser)) {
          return;
        }
        cancel(browser);
        const key = browser.active?.key ?? browser.saved;
        const saved = key === undefined ? undefined : browser.restored ?? { key, id: browser.id, run: run ?? null };
        retire(browser.active ?? browser.saved, "closed", saved);
      }
      draw();
    };
    const currentSize = (browser: Browser) => {
      const row = browser.active?.key ?? browser.saved;
      return browser.shownSize.current ?? (row === undefined ? browser.earlySize : windows.size(row));
    };
    const keepSize = (browser: Browser, size: WindowSize) => {
      const row = browser.active?.key ?? browser.saved;
      if (row === undefined) {
        browser.earlySize = size;
        return;
      }
      try {
        windows.resize(row, size);
      } catch {
        log("[Files] Unable to keep the window size");
      }
    };

    // Serialize requests only within their original browser. A slow read in
    // one must not keep another from answering or from closing.
    const advance = (browser: Browser) => {
      while (!finished && !browser.pending && browser.requests.length) {
        const request = browser.requests.shift()!;
        if (!request.paths && browser.active) {
          continue;
        }
        void visit(browser, request).catch(() => log("[Files] Unable to open a window"));
      }
      if (!finished && !browser.pending && browser.offers.length) {
        if (!browser.active) {
          browsers.delete(browser);
          if (browser.frame) {
            provisional = browser;
          }
        }
        browser.offers.splice(0).forEach(({ rows, answer }) => restore(rows, answer));
      }
    };
    const release = (browser: Browser, answer: string | false = false) => {
      browser.pending?.answer?.(answer);
      browser.pending?.pin.abort();
      browser.pending = undefined;
      if (browser.requests.length || browser.offers.length) {
        queueMicrotask(() => advance(browser));
      }
    };
    // A verified request holds its listing until this browser subscribes,
    // even when another browser is looking at the same folder.
    const source = (browser: Browser) => ({
      keepInDock: keepFolder,
      get opening() { return browser.pending?.opening; },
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
        if (finished || !browsers.has(browser)) {
          return () => {};
        }
        const unsubscribe = cache.subscribe(path, notify);
        if (browser.pending?.path === path) {
          release(browser, browser.id);
        }
        return unsubscribe;
      },
    });
    const openBrowser = (browser: Browser, row: string) => {
      const active = windows.open(row, identify
        ? (state, signal) => cache.observeSelection(state, signal, identify)
        : undefined, cache, () => { browser.focused = ++focus; });
      browser.active = active;
      browser.source = source(browser);
      if ((browser.saved ?? browser.reserved) !== row || browser.id !== active.id) {
        // A requested folder may supersede a saved row, or another row
        // may have taken the reserved placement during the read.
        browser.restored = undefined;
        browser.instance = ++instance;
        browser.id = active.id;
      } else if (browser.earlySize) {
        keepSize(browser, browser.earlySize);
      }
      active.subscribeVisit(() => {
        if (browser.pending && browser.pending.path !== active.get().path) {
          cancel(browser);
        }
      });
      return active;
    };
    // Render only the changed window. A sibling keeps its navigation, cache
    // subscription and any delivery still waiting for React to commit.
    const frame = (browser: Browser, visit?: VisitHandler, initialVolume?: VolumeLocation) => {
      const { instance, active, id } = browser;
      const current = () => !finished && browser.instance === instance && browsers.has(browser);
      const row = active?.key ?? browser.saved;
      const deliver: VisitHandler | undefined = visit && (go => {
        const once = visit;
        visit = undefined;
        if (current()) {
          once?.(go);
        }
      });
      browser.frame = (
        <FilesWindow
          key={instance}
          id={id}
          initialSize={row === undefined ? undefined : windows.size(row)}
          shownSize={browser.shownSize}
          onResizeEnd={size => {
            if (current()) {
              browser.shownSize.current = size;
              keepSize(browser, size);
            }
          }}
          onClose={() => close(browser, instance)}
        >
          {active && (
            <FilesWindowContext.Provider value={active}>
              <FolderCacheContext.Provider value={browser.source}>
                <Files
                  isAppWindow
                  disks={disks}
                  initialVolume={initialVolume}
                  testID="files"
                  onNewWindow={location => newWindow(browser, location)}
                  onVisit={deliver}
                  onSearch={() => cancelShow(browser)}
                />
              </FolderCacheContext.Provider>
            </FilesWindowContext.Provider>
          )}
        </FilesWindow>
      );
    };
    const show = (browser: Browser, visit?: VisitHandler, initialVolume?: VolumeLocation) => {
      frame(browser, visit, initialVolume);
      provisional = undefined;
      draw();
    };
    const newWindow = (origin: Browser, location?: VolumeLocation) => {
      if (finished || !origin.active?.isOpen) {
        return;
      }
      // The invoking window already holds this listing. Give its neighbor
      // a new row immediately, before the originating window can close.
      let browser: Browser | undefined;
      let row: string | undefined;
      try {
        const size = currentSize(origin);
        row = windows.create(location ? "" : origin.active.get().path);
        browser = reserve(row);
        browser.earlySize = size;
        openBrowser(browser, row);
        show(browser, undefined, location);
      } catch {
        if (browser) {
          browsers.delete(browser);
          browser.active?.finish("ended");
        }
        if (row) {
          retire(row, "failed");
        }
        log("[Files] Unable to open a window");
      }
    };

    // Keep the chosen browser even if the person focuses a sibling during
    // the identity check. A placement alone can name a replacement by then.
    const showItem = async (request: ShownItem, turn: ShowTurn): Promise<ShowAnswer> => {
      let owner = target();
      if (finished || key || showing || turn.signal.aborted
        || (owner && (!owner.active || owner.pending || owner.requests.length || owner.offers.length))) {
        return noAnswer;
      }
      if (!identify) { return { kind: "unconfirmed", reason: "noProof" }; }
      const pin = new AbortController();
      showing = { pin, owner };
      const signal = AbortSignal.any([pin.signal, turn.signal]);
      let resolve!: (answer: ShowAnswer) => void;
      const promise = new Promise<ShowAnswer>(answer => { resolve = answer; });
      signal.addEventListener("abort", () => resolve(noAnswer), { once: true });
      const abort = () => pin.abort();
      let stop = owner?.active?.subscribeVisit(abort);
      try {
        const before = owner?.active?.visit;
        const item = await Promise.race([matchItem(cache, request, signal, identify), promise]);
        if ("kind" in item) { return item; }
        const { path, name, listing, proof } = item;
        const current = () => !signal.aborted && cache.get(path) === listing;
        if (!current() || owner?.active?.visit !== before) { return noAnswer; }

        const isNew = !owner;
        if (!owner) {
          if (!turn.comeForward()) { return noAnswer; }
          const created = windows.create(path);
          owner = showing.owner = reserve(created);
          try {
            openBrowser(owner, created).reveal(path, name, proof);
          } catch (error) {
            browsers.delete(owner);
            owner.active?.finish("ended");
            retire(created, "failed");
            throw error;
          }
        }
        const browser = owner.active!;
        let expected = browser.visit;
        const valid = () => current() && browser.isOpen && browser.visit === expected;
        show(owner, go => go(path, {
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
            stop = browser.subscribeVisit(abort);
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
        const answer = await promise;
        return browser.isOpen && !signal.aborted ? answer : noAnswer;
      } finally {
        stop?.();
        showing = undefined;
        pin.abort();
      }
    };
    if (serve) { stopShowing = serve(showItem); }

    const visit = async (browser: Browser, { paths, answer }: Request, saved = paths ? undefined : browser.saved) => {
      if (finished || !browsers.has(browser)) {
        answer?.(false);
        return;
      }
      const pin = new AbortController();
      if (showing && (!showing.owner || showing.owner === browser)) {
        showing.pin.abort();
      }
      browser.pending = { pin, answer };
      const current = browser.active;
      const wasVisible = !!browser.frame && !provisional;
      let created: string | undefined;
      let shown = false;
      try {
        const before = current?.visit;
        let path: string | undefined;
        let direction: "ascending" | "descending" = "ascending";
        if (paths) {
          path = await cache.prepareRequest(paths, pin.signal);
        } else {
          const state = saved === undefined ? undefined : windows.get(saved);
          path = saved === undefined ? "" : state?.path;
          direction = state?.direction ?? "ascending";
          if (path === undefined) { throw new Error("Unknown Files window"); }
          pin.signal.addEventListener("abort", cache.subscribe(path, () => {}), { once: true });
          await cache.prepareForOpen(path);
        }
        if (!current && path !== undefined && !pin.signal.aborted) {
          const listing = cache.get(path);
          if (listing?.entries.length) {
            const opening = new VisibleDetails(cache, path, listing);
            browser.pending.opening = opening;
            const size = saved === undefined ? browser.earlySize : windows.size(saved);
            await opening.prepare(direction, pin.signal, size?.height);
          }
        }
        if (pin.signal.aborted || path === undefined || current?.visit !== before
          || (saved !== undefined && windows.placement(saved) !== browser.id)
          || (browser.restored && !windows.matches(browser.restored))) {
          return;
        }
        if (current?.get().path === path) {
          release(browser, current.id);
          return;
        }
        // A synchronous render can commit the visit and release this pin.
        browser.pending.path = path;
        if (current) {
          // The screen owns its history and search. Check again at commit
          // in case a newer request or local navigation won the race.
          const destination = path;
          show(browser, go => {
            if (pin.signal.aborted) { return; }
            if (current.visit !== before) {
              cancel(browser);
              return;
            }
            try {
              go(destination);
            } catch (error) {
              if (pin.signal.aborted || current.visit !== before) { throw error; }
              release(browser);
              log("[Files] Unable to save a folder visit");
            }
          });
        } else {
          if (path !== "") { void cache.preload(""); }
          if (saved === undefined) { created = windows.create(path, browser.reserved, browser.id); }
          openBrowser(browser, saved ?? created!);
          show(browser);
        }
        shown = true;
      } catch (error) {
        if (browser.pending?.pin === pin && !current && browser.active) {
          browser.active.finish("ended");
          browser.active = undefined;
        }
        if (created) { retire(created, "failed"); }
        throw error;
      } finally {
        if (browser.pending?.pin === pin && !shown) {
          if (!current && wasVisible && !browser.requests.length) {
            await claimed;
          }
          if (browser.pending?.pin === pin) {
            release(browser);
            if (!current && !browser.requests.length && !browser.offers.length) {
              browsers.delete(browser);
              if (browser.frame || (provisional && !browsers.size)) {
                provisional = undefined;
                draw();
              }
            }
          }
        }
      }
    };

    // The desktop can bring back just one window of a crashed run. If
    // SQLite refuses the new owner, Kit must exclude exactly that window
    // before even its loading frame can be closed.
    const claim = (row: SavedWindow) => {
      const crash = crashedRun();
      if (crash && crash.run === row.run && !crash.windows.includes(row.id)) { return; }
      try {
        return windows.claim(row);
      } catch {
        if (!crash || crash.run !== row.run || !windows.matches(row)
          || !forgetCrashedWindow(crash.run, row.id)) {
          return;
        }
        return row;
      }
    };
    const hideInitial = () => {
      if (!isStarted) {
        isStarted = true;
        const hidden = <Window isShown={false} onClose={() => {}} />;
        render(choices ? <FilesRoot>{hidden}</FilesRoot> : hidden);
      }
    };
    const reserveSaved = (row: SavedWindow) => {
      try {
        const restored = claim(row);
        if (!restored || !windows.matches(restored)) { return; }
        const browser = reserve(row.key, row.id);
        browser.restored = restored;
        return browser;
      } catch {
        log("[Files] Unable to verify the saved window");
        return;
      }
    };
    // Reserve the whole desktop offer in stacking order. The first commit
    // names every placement, then each folder can finish independently.
    const restore = (rows: SavedWindow[], answer: Answer) => {
      const added = rows.map(reserveSaved).filter(browser => browser !== undefined);
      if (!added.length) {
        hideInitial();
        if (provisional && !browsers.size) {
          provisional = undefined;
          draw();
        }
        answer(false);
        return;
      }
      if (!isStarted || added.length > 1) {
        isStarted = true;
        added.forEach(browser => frame(browser));
        if (!provisional) { draw(); }
      }
      const results = added.map(browser => new Promise<string | false>(accept => {
        void visit(browser, { answer: accept }).catch(() => log("[Files] Unable to open a window"));
      }));
      void Promise.all(results).then(ids => {
        answer(ids.find((id, i) => id && added[i].active?.isOpen) || false);
      });
    };
    const start = (saved?: string) => {
      let browser = target();
      if (!browser && saved !== undefined) {
        const id = windows.placement(saved);
        if (id !== undefined) {
          const [row] = windows.restoreKeys([id]);
          if (row?.key === saved) { browser = reserveSaved(row); }
          if (!browser) {
            hideInitial();
            return;
          }
        }
      }
      browser ??= reserve(saved);
      if (!isStarted) {
        isStarted = true;
        show(browser);
      }
      return browser;
    };
    draw();
    stopLaunches = onLaunch(launch => {
      if (finished) { return false; }
      if (launch.kind === "action") { return; }
      if (launch.kind === "restore") {
        const owner = target();
        const known = new Set(Array.from(browsers, browser => browser.id));
        owner?.offers.forEach(offer => offer.rows.forEach(row => known.add(row.id)));
        let rows: SavedWindow[];
        try {
          rows = windows.restoreKeys(launch.windows.filter(id => !known.has(id)));
        } catch {
          hideInitial();
          log("[Files] Unable to read the saved windows");
          return false;
        }
        if (!rows.length) {
          hideInitial();
          return;
        }
        key = undefined;
        return new Promise<string | false>(answer => {
          if (owner?.reserved && !owner.active) {
            owner.offers.push({ rows, answer });
          } else {
            restore(rows, answer);
          }
        });
      }
      // The dock's Open Folder gets its own request queue, even while a
      // previous window is still opening. The first launch claims Kit's window.
      const isInNewWindow = launch.kind === "open" && launch.isInNewWindow === true;
      const front = isInNewWindow && target();
      const size = front ? currentSize(front) : undefined;
      const browser = front ? reserve() : start(key);
      key = undefined;
      if (finished || !browser || !browsers.has(browser)) {
        return false;
      }
      if (front) { browser.earlySize = size; }
      if (launch.kind === "open") {
        return new Promise<string | false>(answer => {
          browser.requests.push({ paths: launch.paths, answer });
          advance(browser);
        }).then(id => browser.active?.isOpen ? id : false);
      }
      if (!browser.active) {
        browser.requests.push({});
        advance(browser);
      }
    });
    if (windowless && !finished) {
      await cache.preload("");
    }
    const open = async (restoreKey?: string, paths?: readonly (string | Buffer)[]) => {
      if (finished) { return; }
      const browser = start(restoreKey);
      key = undefined;
      if (browser && !browser.pending && (paths || !browser.active)) {
        await visit(browser, { paths }, restoreKey);
      }
    };
    return { cache, open, requestDialog };
  } catch (error) {
    finish("ended");
    throw error;
  }
}
