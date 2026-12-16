// A web view (prototype; docs/web-view.md). The page is drawn by a web engine in its own
// processes and shown in a <surface>, an ordinary element of ours: it is laid out, clipped,
// rounded, faded and animated like any other, and our elements can be drawn above it. Pointer,
// wheel and keys over it go to the page (our scrolling physics are not applied); Tab moves focus
// into and out of it in our order.
//
// Needs the native module built with its `web` feature (crates/node-host).
import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from "react";
import { loadHost } from "./platform.ts";
import type { BaseProps } from "./elements.ts";

interface WebHost {
  webOpen(source: string, url: string, transparent: boolean, onEvent: (json: string) => void): number;
  webNavigate(id: number, url: string): void;
  webCommand(id: number, command: "back" | "forward" | "reload" | "stop"): void;
  webEval(id: number, script: string): void;
  webClose(id: number): void;
}

export interface WebViewState {
  url: string;
  title: string;
  loading: boolean;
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

export interface WebViewProps extends Omit<BaseProps, "children" | "ref"> {
  /** The first address. Changing it navigates. */
  src: string;
  /** The page's own background shows through where it is transparent. */
  transparent?: boolean;
  onStateChange?: (s: WebViewState) => void;
  onFirstFrame?: (ms: number) => void;
  onLoadError?: (url: string, message: string) => void;
}

let next = 1;

export const WebView = forwardRef<WebViewHandle, WebViewProps>(function WebView({ src, transparent, onStateChange, onFirstFrame, onLoadError, ...rest }, ref) {
  const [source] = useState(() => `web-${process.pid}-${next++}`);
  const id = useRef(0);
  const state = useRef<WebViewState>({ url: src, title: "", loading: true, canGoBack: false, canGoForward: false });
  const handlers = useRef({ onStateChange, onFirstFrame, onLoadError });
  handlers.current = { onStateChange, onFirstFrame, onLoadError };
  const host = loadHost() as unknown as WebHost;

  useEffect(() => {
    id.current = host.webOpen(source, src, !!transparent, (json) => {
      const m = JSON.parse(json);
      const s = state.current;
      if (m.t === "url") s.url = m.url;
      else if (m.t === "title") s.title = m.title;
      else if (m.t === "loading") Object.assign(s, { loading: m.loading, canGoBack: m.back, canGoForward: m.forward });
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
  return <surface source={source} focusable aria-label={rest["aria-label"] ?? "Web page"} {...rest} style={{ w: "full", h: "full", ...rest.style }} />;
});
