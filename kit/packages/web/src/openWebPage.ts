// A web page as an object (docs/web-view.md, "In React"): it lives from `openWebPage` until `close`, keeps
// its history and what was typed in it, and is shown by whichever `<WebView page={page}/>` is there. With none
// it keeps running and draws nothing.
import { link, lstat, mkdtemp, rm } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { loadHost } from "@rouge-kit/react/platform";
import type { WebProfile } from "./profile.ts";

//
// Types.
//

export interface WebError {
  readonly address: string;
  /** The engine's words, for a log: not for a person. */
  readonly reason: string;
}

export interface WebState {
  /** The document on screen, as an address bar shows it; the one asked for until the page shows its first.
   *  Empty when it cannot be known. */
  readonly address: string;
  /** What `go` asked for and is not there yet. */
  readonly pending: { readonly address: string; readonly isFromPerson: boolean } | undefined;
  readonly title: string;
  readonly isLoading: boolean;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  /** The page itself failed to load: what failed, for as long as the engine's page about that is what the
   *  page shows. `address` stays the last document's. Undefined while a `go` is on its way. */
  readonly error: WebError | undefined;
  /** "crashed": its process or the engine is gone, and `reload` brings it back. "closed": for good. */
  readonly life: "live" | "crashed" | "closed";
  /** False while the engine does not answer. `reload` is then the way out. */
  readonly isAnswering: boolean;
}

/** What an app hears of a page. A page that another opened has handlers of its own. */
export interface WebPageHandlers {
  /** The page opened another, by a link or a script. To be answered before this returns: without an answer,
   *  as without this handler, the new page is refused. */
  readonly onNewPage?: (offer: WebOffer) => void;
  /** Call save inside the handler to accept. Without an answer or without this handler, the download is canceled. */
  readonly onDownload?: (download: WebDownload) => void;
  /** The page is gone, by itself or by `close`. Once. */
  readonly onClosed?: () => void;
}

export interface WebDownload {
  /** The page's original profile, even after the page closes. */
  readonly profile: WebProfile;
  readonly address: string;
  /** Suggested by the site, for display only. */
  readonly name: string;
  readonly result: Promise<"saved" | "canceled" | "failed">;
  /** Save to this absolute file name, once, without replacing anything. */
  save(path: string): void;
  /** Decline the download or stop one in progress. */
  cancel(): void;
}

export interface WebOffer {
  /** The opener's profile. */
  readonly profile: WebProfile;
  /** What is opened. */
  readonly address: string;
  /** Whether a person's press asked for it, as the engine says. A browser declines the others: pop-ups. */
  readonly isFromPress: boolean;
  /** The new page. Once, and only inside `onNewPage`. */
  accept(handlers?: WebPageHandlers): WebPage;
  decline(): void;
}

export interface WebPageOptions extends WebPageHandlers {
  /** The first address. */
  readonly address: string;
  /** Where the page keeps cookies and site data: `profile(name)` or `privateProfile()`. Default
   *  `profile("default")`. Fixed for the page's life, and a page that it opens has the same. */
  readonly profile?: WebProfile;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
}

export interface WebPage {
  /** A new object at each change. In a component, read it with `useWebState`. */
  readonly state: WebState;
  go(address: string): void;
  back(): void;
  forward(): void;
  /** Also brings back a page that crashed. */
  reload(): void;
  stop(): void;
  /** For good: nothing that is asked of it afterwards is done. */
  close(): void;
}

/** What the framework's own parts use of a page. No part of the package's interface. */
export interface OwnWebPage extends WebPage {
  /** The name of the surface that it draws on; undefined for a page without an engine. */
  readonly source: string | undefined;
  subscribe(listener: () => void): () => void;
  /** `viewer` wants to show the page. The newest one does; when it lets go, the one before it does again. */
  claim(viewer: object): () => void;
  viewer(): object | undefined;
  /** Whether the sideways strokes that the page has no use for are for what is around its view. */
  setFreeStrokes(isWanted: boolean): void;
  /** Runs a script in the page: the `src` form of `WebView` only. */
  eval(script: string): void;
}

/** What `WebView`'s `src` form hears beside the state. */
export interface OwnWebPageOptions extends WebPageOptions {
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (address: string, reason: string) => void;
}

interface WebHost {
  webOpen(source: string, url: string, isTransparent: boolean, profile: string, onSaid: () => void): number;
  /** What the page said since the last call: `Said[]`. */
  webHear(id: number, takesDownloads: boolean): string;
  webHasClosed?(id: number): boolean;
  webSave(download: number, path: string, finished: (saved: boolean) => void): void;
  webCancel(download: number): void;
  webNavigate(id: number, url: string): void;
  webCommand(id: number, command: "back" | "forward" | "reload" | "stop"): void;
  webShow(id: number, isShown: boolean): void;
  /** As `webOpen`, for a page on offer; 0 when it has closed meanwhile. */
  webTake(offer: number, source: string, onSaid: () => void): number;
  webRefuse(offer: number): void;
  webEval(id: number, script: string): void;
  webFreeStrokes(id: number, isWanted: boolean): void;
  webClose(id: number): void;
}

interface SaidState {
  readonly url: string;
  readonly title: string;
  readonly isLoading: boolean;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly error: WebError | null;
}

type Said =
  | { readonly is: "state"; readonly life: "live" | "silent" | "stopped"; readonly state: SaidState }
  | { readonly is: "state"; readonly life: "closed" }
  | { readonly is: "first-frame"; readonly ms: number }
  | { readonly is: "download"; readonly download: number; readonly url: string; readonly name: string }
  | { readonly is: "offered"; readonly offer: number; readonly url: string; readonly isFromPress: boolean }
  | { readonly is: "error"; readonly url: string; readonly message: string };

//
// Constants.
//

let next = 1;

//
// Function.
//

/** An address as the engine writes it back, to tell two apart. */
const written = (address: string) => (URL.canParse(address) ? new URL(address).href : address);

// Chromium only receives a fresh file in a private folder beside the destination. A hard link publishes
// the complete file without ever replacing an existing name. The engine supplies neither path.
function offerDownload(host: WebHost, profile: WebProfile, said: Extract<Said, { is: "download" }>, handler: WebPageHandlers["onDownload"]) {
  const { download, url, name } = said;
  let isTaken = false;
  let isCanceled = false;
  let isPublishing = false;
  let finish: (status: Awaited<WebDownload["result"]>) => void;
  const result: WebDownload["result"] = new Promise((resolve) => { finish = resolve; });

  const cancel = () => {
    if (isCanceled || isPublishing) {
      return;
    }
    isCanceled = true;
    host.webCancel(download);
    if (!isTaken) {
      finish("canceled");
    }
  };

  const save = async (path: string) => {
    let folder: string | undefined;
    let isSaved = false;
    try {
      if (!isAbsolute(path) || path.includes("\0")) {
        host.webCancel(download);
        return;
      }
      folder = await mkdtemp(join(dirname(path), ".kit-download-"));
      const file = join(folder, "data");
      if (isCanceled || !await new Promise<boolean>((resolve) => host.webSave(download, file, resolve))) {
        return;
      }
      if ((await lstat(file)).isFile() && !isCanceled) {
        isPublishing = true;
        await link(file, path);
        isSaved = true;
      }
    } catch {
      if (!isCanceled) {
        host.webCancel(download);
      }
    } finally {
      if (folder) {
        await rm(folder, { recursive: true, force: true }).catch(() => {});
      }
      isPublishing = true;
      finish(isSaved ? "saved" : isCanceled ? "canceled" : "failed");
    }
  };

  try {
    handler?.({
      profile,
      address: url,
      name,
      result,
      save(path) {
        if (isTaken || isCanceled) {
          throw new Error("a web download is saved once, inside onDownload");
        }
        isTaken = true;
        void save(path);
      },
      cancel,
    });
  } finally {
    if (!isTaken) {
      cancel();
    }
  }
}

export function openWebPage(options: WebPageOptions): WebPage {
  const host = loadHost() as unknown as WebHost;
  return pageOf(host, options, (source, onSaid) => host.webOpen(source, options.address, !!options.isTransparent, options.profile?.id ?? "default", onSaid));
}

/** A page that `open` asks the native module for, or takes from it. */
function pageOf(host: WebHost, options: WebPageOptions, open: (source: string, onSaid: () => void) => number): WebPage {
  const { address, profile = { id: "default" }, onNewPage, onDownload, onClosed, onFirstFrame, onLoadError } = options as OwnWebPageOptions;
  const source = `web-${process.pid}-${next++}`;
  const listeners = new Set<() => void>();
  const viewers: object[] = [];
  let isShown = true;
  let hasToldClose = false;
  let id = 0;
  // What a later `go` took the place of while it was on its way: what is said of those is not of that one.
  const replaced = new Set<string>();
  // What the engine says that the page shows of a failure. The state has it while no `go` is on its way.
  let failed: WebError | undefined;
  let state: WebState = {
    address,
    pending: undefined,
    title: "",
    isLoading: true,
    canGoBack: false,
    canGoForward: false,
    error: undefined,
    life: "live",
    isAnswering: true,
  };

  const tell = () => listeners.forEach((listener) => listener());

  const become = (changes: Partial<WebState>) => {
    state = { ...state, ...changes };
    state = { ...state, error: state.pending || state.life === "closed" ? undefined : failed };
    tell();
  };

  // What one view lets go of another may take in the same breath, so the page is told of the end of it only.
  const settle = () => {
    if (state.life !== "closed" && isShown !== viewers.length > 0) {
      isShown = !isShown;
      host.webShow(id, isShown);
    }
  };

  const end = () => {
    if (!hasToldClose) {
      hasToldClose = true;
      host.webClose(id);
      become({ life: "closed", pending: undefined, isLoading: false, canGoBack: false, canGoForward: false, isAnswering: true });
      onClosed?.();
    }
  };

  // The page on offer is held by the framework until here: it is answered now or not at all.
  const offered = (offer: number, to: string, isFromPress: boolean) => {
    let isAnswered = false;
    const answer = () => {
      if (isAnswered) {
        throw new Error("a new web page is accepted or declined once, inside onNewPage");
      }
      isAnswered = true;
    };
    try {
      onNewPage?.({
        profile,
        address: to,
        isFromPress,
        accept: (handlers = {}) => {
          answer();
          try {
            return pageOf(host, { ...handlers, address: to, profile }, (its, onSaid) => host.webTake(offer, its, onSaid));
          } catch (error) {
            // Nobody has it: it is not left open.
            host.webRefuse(offer);
            throw error;
          }
        },
        decline: () => {
          answer();
          host.webRefuse(offer);
        },
      });
    } finally {
      if (!isAnswered) {
        isAnswered = true;
        host.webRefuse(offer);
      }
    }
  };

  const hear = (said: Said) => {
    // Also of a page that was closed meanwhile: what it opened outlives it, as on the web.
    if (said.is === "download") {
      offerDownload(host, profile, said, onDownload);
      return;
    }
    if (said.is === "offered") {
      offered(said.offer, said.url, said.isFromPress);
      return;
    }
    // One of the calls below may have closed the page.
    if (hasToldClose) {
      return;
    }
    if (said.is === "first-frame") {
      onFirstFrame?.(said.ms);
    } else if (said.is === "error") {
      if (isOfReplaced(said.url)) {
        return;
      }
      become({ pending: undefined });
      onLoadError?.(said.url, said.message);
    } else if (said.life === "closed") {
      end();
    } else {
      const { url, title, isLoading, canGoBack, canGoForward, error } = said.state;
      // The same object while it is the same failure: an app may compare.
      failed = error ? (failed?.address === error.address && failed.reason === error.reason ? failed : error) : undefined;
      // The wait is over when another document is there, or the loading has ended.
      const hasEnded = state.isLoading && !isLoading;
      // A replaced address that arrives is shown, and ends no wait; one that was there and ends its load does.
      const isDone = isOfReplaced(url) ? hasEnded && url === state.address : url !== state.address || hasEnded;
      const isStopped = said.life === "stopped";
      become({
        address: url,
        title,
        isLoading,
        canGoBack,
        canGoForward,
        pending: isDone || isStopped ? undefined : state.pending,
        life: isStopped ? "crashed" : "live",
        isAnswering: said.life !== "silent",
      });
    }
  };

  const isOfReplaced = (at: string) => !!state.pending && replaced.has(written(at)) && written(at) !== written(state.pending.address);

  // Asked for by hand: it takes the place of what was on its way. What failed stays until a document is there.
  const command = (what: "back" | "forward" | "reload" | "stop") => {
    if (state.life !== "closed") {
      replaced.clear();
      become({ pending: undefined });
      host.webCommand(id, what);
    }
  };

  id = open(source, () => {
    // A handler that throws must not strand the remaining offers or the page's last notification.
    const errors: unknown[] = [];
    (JSON.parse(host.webHear(id, !!onDownload)) as Said[]).forEach((event) => {
      try {
        hear(event);
      } catch (error) {
        errors.push(error);
      }
    });
    if (errors.length) {
      throw errors[0];
    }
  });
  if (id === 0) {
    // It closed itself before it was taken. Told after the handler has stored it.
    hasToldClose = true;
    state = { ...state, life: "closed", isLoading: false };
    queueMicrotask(() => onClosed?.());
  } else if (host.webHasClosed?.(id)) {
    // Already closed, with its events still to come. Only the last one releases its native handle.
    state = { ...state, life: "closed", isLoading: false };
  }
  settle();

  const page: OwnWebPage = {
    source,
    get state() {
      return state;
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    claim(viewer) {
      viewers.push(viewer);
      settle();
      tell();
      return () => {
        // Once: with nothing of it there, `splice` would take the newest of the others.
        const at = viewers.lastIndexOf(viewer);
        if (at < 0) {
          return;
        }
        viewers.splice(at, 1);
        tell();
        setTimeout(settle, 0);
      };
    },
    viewer: () => viewers.at(-1),
    setFreeStrokes(isWanted) {
      if (state.life !== "closed") {
        host.webFreeStrokes(id, isWanted);
      }
    },
    go(to) {
      if (state.life !== "closed") {
        if (state.pending) {
          replaced.add(written(state.pending.address));
        } else {
          replaced.clear();
        }
        replaced.delete(written(to));
        become({ pending: { address: to, isFromPerson: true } });
        host.webNavigate(id, to);
      }
    },
    back: () => command("back"),
    forward: () => command("forward"),
    reload: () => command("reload"),
    stop: () => command("stop"),
    eval(script) {
      if (state.life !== "closed") {
        host.webEval(id, script);
      }
    },
    close() {
      if (state.life !== "closed") {
        end();
      }
    },
  };
  return page;
}
