// A web page as an object (docs/web-view.md, "In React"): it lives from `openWebPage` until `close`, keeps
// its history and what was typed in it, and is shown by whichever `<WebView page={page}/>` is there. With none
// it keeps running and draws nothing.
import { loadHost } from "@rouge-kit/react/platform";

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
  /** The page itself failed to load. */
  readonly error: WebError | undefined;
  /** "crashed": its process or the engine is gone, and `reload` brings it back. "closed": for good. */
  readonly life: "live" | "crashed" | "closed";
  /** False while the engine does not answer. `reload` is then the way out. */
  readonly isAnswering: boolean;
}

export interface WebPageOptions {
  /** The first address. */
  readonly address: string;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
  /** The page is gone, by itself or by `close`. Once. */
  readonly onClosed?: () => void;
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
  /** Runs a script in the page: the `src` form of `WebView` only. */
  eval(script: string): void;
}

/** What `WebView`'s `src` form hears beside the state. */
export interface OwnWebPageOptions extends WebPageOptions {
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (address: string, reason: string) => void;
}

interface WebHost {
  webOpen(source: string, url: string, isTransparent: boolean, onSaid: () => void): number;
  /** What the page said since the last call: `Said[]`. */
  webHear(id: number): string;
  webNavigate(id: number, url: string): void;
  webCommand(id: number, command: "back" | "forward" | "reload" | "stop"): void;
  webShow(id: number, isShown: boolean): void;
  webEval(id: number, script: string): void;
  webClose(id: number): void;
}

interface SaidState {
  readonly url: string;
  readonly title: string;
  readonly isLoading: boolean;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
}

type Said =
  | { readonly is: "state"; readonly life: "live" | "silent" | "stopped" | "closed"; readonly state: SaidState }
  | { readonly is: "first-frame"; readonly ms: number }
  | { readonly is: "error"; readonly url: string; readonly message: string };

//
// Constants.
//

let next = 1;

//
// Function.
//

export function openWebPage(options: WebPageOptions): WebPage {
  const { address, isTransparent, onClosed, onFirstFrame, onLoadError } = options as OwnWebPageOptions;
  const host = loadHost() as unknown as WebHost;
  const source = `web-${process.pid}-${next++}`;
  const listeners = new Set<() => void>();
  const viewers: object[] = [];
  let isShown = true;
  let isClosed = false;
  let id = 0;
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
    tell();
  };

  // What one view lets go of another may take in the same breath, so the page is told of the end of it only.
  const settle = () => {
    if (!isClosed && isShown !== viewers.length > 0) {
      isShown = !isShown;
      host.webShow(id, isShown);
    }
  };

  const end = () => {
    if (!isClosed) {
      isClosed = true;
      host.webClose(id);
      become({ life: "closed", pending: undefined, isLoading: false, canGoBack: false, canGoForward: false, isAnswering: true });
      onClosed?.();
    }
  };

  const hear = (said: Said) => {
    // One of the calls below may have closed the page.
    if (isClosed) {
      return;
    }
    if (said.is === "first-frame") {
      onFirstFrame?.(said.ms);
    } else if (said.is === "error") {
      become({ error: { address: said.url, reason: said.message }, pending: undefined });
      onLoadError?.(said.url, said.message);
    } else if (said.life === "closed") {
      end();
    } else {
      const { url, title, isLoading, canGoBack, canGoForward } = said.state;
      // The wait is over when another document is there, or the loading has ended.
      const isDone = url !== state.address || (state.isLoading && !isLoading);
      const isStopped = said.life === "stopped";
      become({
        address: url,
        title,
        isLoading,
        canGoBack,
        canGoForward,
        pending: isDone || isStopped ? undefined : state.pending,
        error: isLoading && !state.isLoading ? undefined : state.error,
        life: isStopped ? "crashed" : "live",
        isAnswering: said.life !== "silent",
      });
    }
  };

  // Asked for by hand: it takes the place of what was on its way, and of what failed.
  const command = (what: "back" | "forward" | "reload" | "stop") => {
    if (!isClosed) {
      become({ pending: undefined, error: undefined });
      host.webCommand(id, what);
    }
  };

  id = host.webOpen(source, address, !!isTransparent, () => {
    (JSON.parse(host.webHear(id)) as Said[]).forEach(hear);
  });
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
        viewers.splice(viewers.lastIndexOf(viewer), 1);
        tell();
        queueMicrotask(settle);
      };
    },
    viewer: () => viewers.at(-1),
    go(to) {
      if (!isClosed) {
        become({ pending: { address: to, isFromPerson: true }, error: undefined });
        host.webNavigate(id, to);
      }
    },
    back: () => command("back"),
    forward: () => command("forward"),
    reload: () => command("reload"),
    stop: () => command("stop"),
    eval(script) {
      if (!isClosed) {
        host.webEval(id, script);
      }
    },
    close: end,
  };
  return page;
}
