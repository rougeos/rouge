import { randomUUID, type UUID } from "node:crypto";
import { cloneElement, Component, type ComponentProps, type ContextType, type ReactElement, type ReactNode } from "react";
import type { serveFileRequests, serveShowRequests, ShowAnswer, ShownItem, ShowTurn } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import { t } from "@rouge-kit/intl";
import { isDiskFull, LiveDb } from "@rouge-kit/live-query";
import type { keepInDock } from "@rouge-kit/system/dock-folders";
import type { Disks } from "@rouge-kit/system/disks";
import {
  bringForward, crashedRun, currentRun, forgetCrashedWindow, isWindowlessStart, log, onClosing, onLaunch, quit,
  render, setUnfinishedWork, Window,
  type ClosingReason, type CloseReason, type LaunchAnswer, type WindowSize,
} from "@rouge-kit/react";
import { destinationName } from "./byteNames.ts";
import { dialogRequest, type CheckChoice, type Dialog } from "./dialogRequest.ts";
import { FileDialogs } from "./fileDialogs.tsx";
import { fileRequestServer } from "./fileRequests.ts";
import { Files, type VolumeRequest } from "./files.tsx";
import { FilesWindow } from "./filesWindow.tsx";
import { FolderCache } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { matchItem, noAnswer } from "./showItem.ts";
import type { VisitHandler } from "./useNavigation.ts";
import type { VolumeLocation } from "./useExternalDisks.ts";
import { accountFolder } from "../../accountFolders.ts";
import type { thumbnailStore } from "./thumbnailStore.ts";
import type { reportTrash } from "./trashReport.ts";
import { TransferRequests } from "./transferRequests.ts";
import { TrashRequest, TrashRequestContext } from "./trashRequest.ts";
import { TrashStatus } from "./trashStatus.ts";
import { PASTE_WINDOW_DELAY } from "./pasteDelay.ts";
import { Transfers } from "./transfers.tsx";
import type { ShowCopied } from "./useShowCopied.ts";
import { VisibleDetails } from "./visibleDetails.ts";
import { folderPath, TRASH_PATH, FilesWindows, type SavedWindow } from "./windowState.ts";
import { WindowStorageDialog } from "./windowStorageDialog.tsx";
import { isBusy, requireFilesVersion } from "./writeFilesDb.ts";

// The cache and database belong to the process. Only an explicit close of a
// browser retires its key. A Quit keeps it, and the next opening brings it
// back. A dialog or transfer never answers for it.
export async function startFiles(
  home: string, db: LiveDb, key?: string,
  identify = process.platform === "linux" ? identifyEntries : undefined,
  serve?: typeof serveShowRequests,
  thumbnails?: ReturnType<typeof thumbnailStore>,
  serveDialogs?: typeof serveFileRequests,
  disks?: Disks,
  keepFolder?: typeof keepInDock,
  report?: (trash: TrashStatus) => ReturnType<typeof reportTrash>,
) {
  // Only the session queue owns Kit's work summary. Transfer commands need
  // a presenter for that queue's Quit question even after the last browser closes.
  const cache = new FolderCache(home, undefined, undefined, undefined, { setUnfinishedWork, quit },
    new TransferRequests(db), { isHome: true, store: thumbnails });
  // Read only while someone follows it.
  const trashState = new TrashStatus(process.platform === "linux" ? accountFolder() : undefined, cache);
  let stopReporting = () => {};
  type Controller = ReturnType<FilesWindows["open"]>;
  type Answer = (window: string | false) => void;
  type Request = {
    readonly paths?: readonly (string | Buffer)[];
    readonly answer?: Answer;
    readonly origin?: Browser;
    readonly location?: VolumeRequest;
    /** Where a new window opens, where it is not the top of Files. */
    readonly path?: string;
  };
  interface Browser {
    // A placement may be reused. The record, React key and queue belong to this lifetime only.
    instance: number;
    id: string;
    saved?: string;
    restored?: SavedWindow;
    reserved?: UUID;
    earlySize?: WindowSize;
    shownSize: { current: WindowSize | undefined };
    store: FilesWindows;
    memory?: LiveDb;
    active?: Controller;
    source?: ContextType<typeof FolderCacheContext>;
    focused: number;
    isOnScreen?: boolean;
    trash: TrashRequest;
    /** Opened to show Trash, which it may not have read yet. */
    isForTrash?: boolean;
    frame?: ReactElement<ComponentProps<typeof FilesWindow>>;
    question?: ReactElement;
    requests: Request[];
    // A cold Open gets its own placement. Later offers wait for its result.
    // Kept windows go behind the window whose request they wait for.
    offers: { rows: SavedWindow[]; answer: Answer; above?: readonly Browser[] }[];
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
  // Front to back as it was when a Quit began. Closing one window can
  // focus the next, which must not change the order being kept.
  let quitOrder: readonly Browser[] | undefined;
  // Front to back, while the windows of a reopening appear.
  let stack: readonly Browser[] = [];
  // Each folder loads on its own, so raise them again as each window shows.
  const raise = (shown: Browser) => {
    shown.isOnScreen = true;
    if (!stack.includes(shown)) return;
    for (const browser of stack.toReversed()) {
      if (browser.isOnScreen && browsers.has(browser)) { bringForward(browser.id); }
    }
  };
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
  const orderAtQuit = () => {
    quitOrder ??= Array.from(browsers).sort((a, b) => b.focused - a.focused);
    return quitOrder;
  };
  // A window still loading has its row. One offered to a busy window has too.
  const keep = (browser: Browser) => {
    const position = orderAtQuit().indexOf(browser);
    const own = browser.memory ? undefined : browser.active?.key ?? browser.saved;
    const offered = browser.offers.flatMap(offer => offer.rows.map(row => row.key));
    for (const key of own === undefined ? offered : [own, ...offered]) {
      try {
        browser.store.keepForQuit(key, position);
      } catch {
        log("[Files] Unable to keep a window for the next opening");
      }
    }
  };
  let stopTransfers = () => {};
  const finish = (reason: ClosingReason) => {
    if (finished) {
      return;
    }
    finished = true;
    if (reason === "quit") { browsers.forEach(keep); }
    // Stop admission before canceling visits or disposing dialogs can call back.
    stopTransfers();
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
    // Before the cache, whose end would be told as a Trash that can't be had.
    stopReporting();
    trashState.close();
    cache.close();
    try {
      browsers.forEach(browser => {
        try {
          browser.active?.finish(reason);
        } finally {
          browser.memory?.raw.close();
        }
      });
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
    // Show in Files from a transfer's row: set once items can be shown.
    let showCopied: ShowCopied = async () => false;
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
        const open = Array.from(browsers).flatMap(browser => browser.frame && browser.active ? [browser.active] : []);
        return (
          <Transfers queue={cache.transfers} browsers={open} onShow={(destination, name, item) => showCopied(destination, name, item)}>
            {this.props.children}
            {choices && <FileDialogs requests={choices} cache={cache} />}
          </Transfers>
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
        store: windows,
        id: saved === undefined && !browsers.size ? windows.nextPlacement() ?? id : id,
        saved,
        reserved,
        shownSize: { current: undefined },
        requests: [],
        offers: [],
        focused: 0,
        trash: new TrashRequest(),
      };
      browsers.add(browser);
      quitOrder = undefined;
      return browser;
    };
    const draw = () => {
      const frames = Array.from(browsers, ({ frame, question, active }) => {
        if (!question) { return frame; }
        return active && frame ? cloneElement(frame, { dialog: question }) : question;
      }).filter(Boolean);
      // A transfer can be admitted after the last browser has closed, and has its window then.
      const isShown = choices || frames.length || cache.transfers.hasRows;
      render(isShown ? <FilesRoot>{frames.length ? frames : null}</FilesRoot> : null);
    };
    let hasTransfers = false;
    stopTransfers = cache.transfers.subscribe(() => {
      const next = cache.transfers.hasRows;
      if (next === hasTransfers) { return; }
      hasTransfers = next;
      draw();
    });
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
    const close = (browser: Browser, instance: number, reason: CloseReason) => {
      if (finished || browser.instance !== instance) {
        return;
      }
      const isQuit = reason === "quit";
      // Before the window leaves the list that gives its place in the order.
      if (isQuit && browsers.has(browser)) { keep(browser); }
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
        if (browser.memory) {
          browser.active?.finish("ended");
          browser.memory.raw.close();
        } else if (isQuit) {
          browser.active?.finish("ended");
        } else {
          const key = browser.active?.key ?? browser.saved;
          const saved = key === undefined ? undefined : browser.restored ?? { key, id: browser.id, run: run ?? null };
          retire(browser.active ?? browser.saved, "closed", saved);
        }
      }
      draw();
    };
    const currentSize = (browser: Browser) => {
      const row = browser.active?.key ?? browser.saved;
      return browser.shownSize.current ?? (row === undefined ? browser.earlySize : browser.store.size(row));
    };
    const keepSize = (browser: Browser, size: WindowSize) => {
      const row = browser.active?.key ?? browser.saved;
      if (row === undefined) {
        browser.earlySize = size;
        return;
      }
      try {
        browser.store.resize(row, size);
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
        browser.offers.splice(0).forEach(({ rows, answer, above }) => restore(rows, answer, above));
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
      home,
      get opening() { return browser.pending?.opening; },
      edits: process.platform === "linux" ? {
        prepareCreateFolder: cache.prepareCreateFolder.bind(cache),
        prepareRename: cache.prepareRename.bind(cache),
      } : undefined,
      trash: process.platform === "linux" ? {
        get: cache.get.bind(cache),
        openHomeTrash: cache.openHomeTrash.bind(cache),
        identifyForTrash: cache.identifyForTrash.bind(cache),
        moveToTrash: cache.moveToTrash.bind(cache),
        prepareForOpen: cache.prepareForOpen.bind(cache),
        putBack: cache.putBack.bind(cache),
      } : undefined,
      clipboard: process.platform === "linux" ? {
        home,
        paste: cache.paste.bind(cache),
        takesFiles: cache.takesFiles.bind(cache),
        ...(PASTE_WINDOW_DELAY > 0 && { whenCopied: (ids: readonly string[]) => cache.transfers.whenCopied(ids) }),
      } : undefined,
      trashReader: process.platform === "linux" ? {
        get: cache.get.bind(cache),
        preload: cache.preload.bind(cache),
        openHomeTrash: cache.openHomeTrash.bind(cache),
        listTrash: cache.listTrash.bind(cache),
        putBack: cache.putBack.bind(cache),
        confirmTrash: cache.confirmTrash.bind(cache),
        removeTrashed: cache.removeTrashed.bind(cache),
        isRemovingFromTrash: cache.isRemovingFromTrash,
        subscribeRemoval: cache.subscribeRemoval,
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
        // A window on Trash holds the top of Files while it opens.
        if (browser.pending?.path !== undefined && folderPath(browser.pending.path) === path) {
          release(browser, browser.id);
        }
        return unsubscribe;
      },
    });
    const openBrowser = (browser: Browser, row: string) => {
      const active = browser.store.open(row, identify
        ? (state, signal) => cache.observeSelection(state, signal, identify)
        : undefined, cache, () => { browser.focused = ++focus; });
      browser.active = active;
      browser.source = source(browser);
      const hasSamePlace = (browser.saved ?? browser.reserved) === row && browser.id === active.id;
      if (!hasSamePlace) {
        // A requested folder may supersede a saved row, or another row
        // may have taken the reserved placement during the read.
        browser.restored = undefined;
        browser.instance = ++instance;
        browser.id = active.id;
      }
      if (browser.earlySize && (browser.memory || hasSamePlace)) {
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
          isRestorable={!browser.memory}
          initialSize={row === undefined ? undefined : browser.store.size(row)}
          shownSize={browser.shownSize}
          onResizeEnd={size => {
            if (current()) {
              browser.shownSize.current = size;
              keepSize(browser, size);
            }
          }}
          onShown={() => { if (current()) { raise(browser); } }}
          onClose={reason => close(browser, instance, reason)}
        >
          {active && (
            <FilesWindowContext.Provider value={active}>
              <FolderCacheContext.Provider value={browser.source}>
                <TrashRequestContext.Provider value={browser.trash}>
                  <Files
                    isAppWindow
                    disks={disks}
                    initialVolume={initialVolume}
                    testID="files"
                    onNewWindow={location => newWindow(browser, location)}
                    onVisit={deliver}
                    onSearch={() => cancelShow(browser)}
                  />
                </TrashRequestContext.Provider>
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
    const newWindow = (origin: Browser, location?: Request["location"]) => {
      if (finished || !origin.active?.isOpen || origin.question) {
        return;
      }
      // The invoking window already holds the listing. A successful
      // request still gets its own row before the caller can close.
      try {
        const size = currentSize(origin);
        const browser = reserve();
        browser.earlySize = size;
        void visit(browser, { origin, location }).catch(() => log("[Files] Unable to open a window"));
      } catch {
        log("[Files] Unable to open a window");
      }
    };

    // Only a refused new row on a readable folder reaches the choice. Hold
    // the original request, its listing and its desktop answer throughout.
    const recover = async (
      browser: Browser, { origin, location }: Request, path: string, pin: AbortController, error: unknown,
    ) => {
      const folders = location?.folders ?? cache;
      const requested = location?.location.path ?? folderPath(path);
      const owner = origin ?? browser;
      const caller = origin?.active;
      const stop = new AbortController();
      const signal = AbortSignal.any(caller ? [pin.signal, stop.signal, caller.closed] : [pin.signal, stop.signal]);
      const readable = () => {
        const listing = folders.get(requested);
        return !signal.aborted && listing && !listing.error;
      };
      if (!readable()) { throw error; }
      if (origin) {
        pin.signal.addEventListener("abort", folders.subscribe(requested, () => {}), { once: true });
      }
      const folder = requested ? destinationName(requested.split("/").at(-1)!) : location?.name ?? t`Files`;
      const id = randomUUID();
      const cancelled = new Promise<void>(resolve => signal.addEventListener("abort", () => resolve(), { once: true }));
      let retry: "ready" | "failed" = "ready";
      try {
        while (true) {
          const reason = isDiskFull(error) ? "noRoom" : isBusy(error) ? "inUse" : undefined;
          if (!reason) { throw error; }
          requireFilesVersion(db.get<{ user_version: number }>("PRAGMA user_version")?.user_version);
          let isTemporary = false;
          const choice = new Promise<void>(resolve => {
            const ask = (step: "ready" | "failed" | "trying") => {
              const current = () => !signal.aborted && owner.question === question;
              const cancel = () => { if (current()) { stop.abort(); } };
              const dialog = (
                <WindowStorageDialog
                  folder={folder}
                  reason={reason}
                  retry={step}
                  testID="files-window-storage"
                  onOpenTemporary={() => {
                    if (!current()) { return; }
                    isTemporary = true;
                    resolve();
                  }}
                  onRetry={() => {
                    if (!current() || step === "trying" || isTemporary) { return; }
                    ask("trying");
                    resolve();
                  }}
                  onCancel={cancel}
                />
              );
              // With no invoking window the question needs its own place.
              // Never show it under a saved or last-closed placement.
              const question = origin ? dialog : (
                <Window key={id} id={id} isRestorable={false} onClose={cancel}>{dialog}</Window>
              );
              owner.question = question;
              draw();
            };
            ask(retry);
          });
          await Promise.race([choice, cancelled]);
          if (signal.aborted) { return; }
          await Promise.race([folders.prepareForOpen(requested), cancelled]);
          if (!readable()) { return; }
          if (isTemporary) {
            const memory = await LiveDb.open(":memory:");
            if (!readable()) {
              memory.raw.close();
              return;
            }
            browser.memory = memory;
            // The writer may have finished an upgrade while the private
            // database was opening. Refuse it before showing a browser.
            requireFilesVersion(db.get<{ user_version: number }>("PRAGMA user_version")?.user_version);
            browser.store = new FilesWindows(memory);
            return browser.store.create(path);
          }
          try {
            return windows.create(path, browser.reserved, browser.id);
          } catch (failure) {
            error = failure;
            retry = "failed";
          }
        }
      } finally {
        owner.question = undefined;
        if (!finished && browsers.has(owner) && (origin || !browser.frame)) { draw(); }
      }
    };

    // Keep the chosen browser even if the person focuses a sibling during
    // the identity check. A placement alone can name a replacement by then.
    const showItem = async (request: ShownItem, turn: ShowTurn): Promise<ShowAnswer> => {
      let owner = target();
      if (finished || key || showing || turn.signal.aborted
        || (owner && (!owner.active || owner.question || owner.pending || owner.requests.length || owner.offers.length))) {
        return noAnswer;
      }
      if (!identify) { return { kind: "unconfirmed", reason: "noProof" }; }
      const pin = new AbortController();
      showing = { pin, owner };
      let isNew = false;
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

        isNew = !owner;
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
        // After a Quit the kept windows come back beside the one asked for.
        if (isNew && owner && browsers.has(owner)) { restoreKept(owner); }
      }
    };
    if (serve) { stopShowing = serve(showItem); }
    showCopied = async (destination, name, identity) => {
      const turn: ShowTurn = {
        signal: new AbortController().signal,
        comeForward: window => {
          if (window !== undefined) { bringForward(window); }
          return true;
        },
      };
      try {
        const item = await cache.shownItem(destination, name, identity);
        // It can still be replaced between this look and the one that shows it.
        return !!item && (await showItem(item, turn)).kind !== "changed";
      } catch {
        log("[Files] Unable to show a copied folder");
        return false;
      }
    };

    const visit = async (browser: Browser, request: Request, saved = request.paths ? undefined : browser.saved) => {
      const { paths, answer, origin, location } = request;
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
        if (origin) {
          path = location ? "" : origin.active?.get().path;
        } else if (paths) {
          path = await cache.prepareRequest(paths, pin.signal);
        } else {
          const state = saved === undefined ? undefined : windows.get(saved);
          path = saved === undefined ? request.path ?? "" : state?.path;
          direction = state?.direction ?? "ascending";
          if (path === undefined) { throw new Error("Unknown Files window"); }
          const folder = folderPath(path);
          pin.signal.addEventListener("abort", cache.subscribe(folder, () => {}), { once: true });
          await cache.prepareForOpen(folder);
        }
        if (!current && !origin && path !== undefined && !pin.signal.aborted) {
          const listing = cache.get(folderPath(path));
          if (listing?.entries.length && path !== TRASH_PATH) {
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
          if (!origin && folderPath(path) !== "") { void cache.preload(""); }
          if (saved === undefined) {
            try {
              created = windows.create(path, browser.reserved, browser.id);
            } catch (error) {
              created = await recover(browser, request, path, pin, error);
              if (!created || pin.signal.aborted) { return; }
            }
          }
          openBrowser(browser, saved ?? created!);
          show(browser, undefined, location?.location);
        }
        shown = true;
      } catch (error) {
        if (browser.pending?.pin === pin && !current && browser.active) {
          browser.active.finish("ended");
          browser.active = undefined;
        }
        if (!current && browser.memory) {
          browser.memory.raw.close();
          browser.memory = undefined;
          browser.store = windows;
        } else if (created) {
          retire(created, "failed");
        }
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
    // `above` is given for windows kept by a Quit: the desktop has no record
    // of their order, so Files raises them, these ones in front.
    const restore = (rows: SavedWindow[], answer: Answer, above?: readonly Browser[]) => {
      const added = rows.map(reserveSaved).filter(browser => browser !== undefined);
      if (above) { stack = [...above, ...added]; }
      if (!added.length) {
        hideInitial();
        if (provisional && !browsers.size) {
          provisional = undefined;
          draw();
        }
        answer(false);
        return added;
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
      return added;
    };
    const takeKept = () => {
      try {
        return windows.takeKept();
      } catch {
        log("[Files] Unable to read the saved windows");
        return [];
      }
    };
    const restoreKept = (asked: Browser) => {
      const rows = takeKept();
      if (rows.length) { restore(rows, () => {}, [asked]); }
    };
    const start = (saved?: string) => {
      let browser = target();
      // A choice applies only to its request. A new launch gets another
      // chance to save, even while the question or its temporary window is up.
      if (browser?.memory || (browser?.question && !browser.active)) { browser = undefined; }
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
    // The two launch actions. Any program of the person may send them, so they
    // show a window and at most ask: nothing is removed without the question.
    const isOnTrash = (browser: Browser) => {
      if (browser.trash.isShown !== undefined) { return browser.trash.isShown; }
      if (browser.active) { return browser.active.get().path === TRASH_PATH; }
      return !!browser.isForTrash || browser.saved !== undefined && savedPath(browser.store, browser.saved) === TRASH_PATH;
    };
    const savedPath = (store: FilesWindows, row: string) => {
      try {
        return store.get(row)?.path;
      } catch {
        log("[Files] Unable to read a saved window");
        return;
      }
    };
    const showTrash = (isEmptying: boolean): LaunchAnswer | Promise<LaunchAnswer> => {
      const inFront = Array.from(browsers).sort((a, b) => b.focused - a.focused || b.instance - a.instance);
      // A window that asks or empties is the only one a further request brings forward.
      const asking = inFront.find(browser => browser.trash.isBusy);
      const there = asking ?? inFront.find(isOnTrash);
      const ask = (browser: Browser) => {
        if (isEmptying && !browser.trash.isBusy) { browser.trash.askToEmpty(); }
      };
      key = undefined;
      if (there) {
        ask(there);
        return there.id;
      }
      // With no window after a Quit, this opening brings the kept ones back. One
      // of them on Trash is the window asked for, and comes in front.
      const rows = browsers.size ? [] : takeKept();
      const kept = rows.find(row => savedPath(windows, row.key) === TRASH_PATH);
      if (kept) {
        let added: readonly Browser[] = [];
        const answer = new Promise<string | false>(resolve => {
          added = restore([kept, ...rows.filter(row => row !== kept)], resolve, []);
        });
        const browser = added.find(browser => browser.saved === kept.key);
        if (browser) {
          ask(browser);
          return answer;
        }
      }
      const front = target();
      const size = front && currentSize(front);
      // A window of its own, so that no other changes its place.
      const browser = browsers.size ? reserve() : start();
      if (!browser) { return false; }
      browser.isForTrash = true;
      if (size) { browser.earlySize = size; }
      if (rows.length && !kept) { browser.offers.push({ rows, answer: () => {}, above: [browser] }); }
      ask(browser);
      return new Promise<string | false>(answer => {
        browser.requests.push({ path: TRASH_PATH, answer });
        advance(browser);
      }).then(id => browser.active?.isOpen ? id : false);
    };

    draw();
    stopLaunches = onLaunch(launch => {
      if (finished) { return false; }
      if (launch.kind === "action") {
        // The framework refuses every action that package.json does not name.
        if (launch.name === "open-trash" || launch.name === "empty-trash") { return showTrash(launch.name === "empty-trash"); }
        return;
      }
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
      // With no window after a Quit, this opening brings the kept ones back.
      const isAlone = !browsers.size;
      if (isAlone && launch.kind === "activate") {
        const rows = takeKept();
        if (rows.length) {
          key = undefined;
          return new Promise<string | false>(answer => restore(rows, answer, []));
        }
      }
      const browser = front ? reserve() : start(key);
      key = undefined;
      if (finished || !browser || !browsers.has(browser)) {
        return false;
      }
      if (front) { browser.earlySize = size; }
      if (launch.kind === "open") {
        // What was asked for comes first, in its own window. The kept ones
        // wait for it, as a desktop offer does.
        const rows = isAlone ? takeKept() : [];
        if (rows.length) { browser.offers.push({ rows, answer: () => {}, above: [browser] }); }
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
    stopReporting = report?.(trashState) ?? stopReporting;
    return { cache, open, requestDialog, trashState };
  } catch (error) {
    finish("ended");
    throw error;
  }
}
