// A web view (prototype; docs/web-view.md). The page is drawn by a web engine in its own
// processes and shown in a <surface>, an ordinary element of ours: it is laid out, clipped,
// rounded, faded and animated like any other, and our elements can be drawn above it. Pointer,
// wheel and keys over it go to the page (our scrolling physics are not applied); Tab moves focus
// into and out of it in our order.
//
// Needs the native module built with its `web` feature (crates/node-host).
import { useEffect, useImperativeHandle, useRef, useState, type FC, type Ref } from "react";
import { loadHost } from "./platform.ts";
import type { CompiledStyle } from "./elements.ts";

//
// Types.
//

interface WebHost {
  webOpen(source: string, url: string, isTransparent: boolean, onEvent: (json: string) => void): number;
  webNavigate(id: number, url: string): void;
  webCommand(id: number, command: "back" | "forward" | "reload" | "stop"): void;
  webEval(id: number, script: string): void;
  webClose(id: number): void;
}

export interface WebViewState {
  url: string;
  title: string;
  isLoading: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
}

export interface WebViewHandle {
  navigate(url: string): void;
  back(): void;
  forward(): void;
  reload(): void;
  stop(): void;
  eval(script: string): void;
}

//
// Constants.
//

let next = 1;

//
// Props.
//

export interface WebViewProps {
  /** The first address. Changing it navigates. */
  readonly src: string;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
  /** The accessible name. Default "Web page". */
  readonly label?: string;
  /** By default the view fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
  /** Navigation, history and scripts: `navigate`, `back`, `forward`, `reload`, `stop`, `eval`. */
  readonly ref?: Ref<WebViewHandle>;
  readonly onStateChange?: (s: WebViewState) => void;
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (url: string, message: string) => void;
}

//
// Component.
//

export const WebView: FC<WebViewProps> = props => {
  const { src, isTransparent, label = "Web page", className, style, testID, ref, onStateChange, onFirstFrame, onLoadError } = props;
  const [source] = useState(() => `web-${process.pid}-${next++}`);
  const id = useRef(0);
  const state = useRef<WebViewState>({ url: src, title: "", isLoading: true, canGoBack: false, canGoForward: false });
  const handlers = useRef({ onStateChange, onFirstFrame, onLoadError });
  handlers.current = { onStateChange, onFirstFrame, onLoadError };
  const host = loadHost() as unknown as WebHost;

  useEffect(() => {
    id.current = host.webOpen(source, src, !!isTransparent, (json) => {
      const m = JSON.parse(json);
      const s = state.current;
      if (m.t === "url") s.url = m.url;
      else if (m.t === "title") s.title = m.title;
      else if (m.t === "loading") Object.assign(s, { isLoading: m.loading, canGoBack: m.back, canGoForward: m.forward });
      else if (m.t === "first-frame") return handlers.current.onFirstFrame?.(m.ms);
      else if (m.t === "error") return handlers.current.onLoadError?.(m.url, m.message);
      handlers.current.onStateChange?.({ ...s });
    });
    return () => host.webClose(id.current);
    // The view lives as long as the element; `src` changes are navigations (below).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) return void (first.current = false);
    if (id.current) host.webNavigate(id.current, src);
  }, [src]);

  useImperativeHandle(ref, () => ({
    navigate: (url) => host.webNavigate(id.current, url),
    back: () => host.webCommand(id.current, "back"),
    forward: () => host.webCommand(id.current, "forward"),
    reload: () => host.webCommand(id.current, "reload"),
    stop: () => host.webCommand(id.current, "stop"),
    eval: (script) => host.webEval(id.current, script),
  }));

  // A web view fills its parent unless styled otherwise: put it in a box of the size wanted.
  return <surface source={source} focusable aria-label={label} testID={testID} className={className} style={{ w: "full", h: "full", ...style }} />;
};
