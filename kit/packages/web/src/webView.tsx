// WebView: a web page (docs/web-view.md). A web engine draws it in processes of its own, and it is shown
// in a surface, an element of ours like any other: laid out, clipped, faded and animated, with our
// elements above it. Pointer, wheel and keys over it go to the page.
//
// A page that stopped, or whose engine does not answer, keeps its last picture under a notice with the
// way back (webViewNotice.tsx). The keyboard is the app's again meanwhile, so Tab reaches that button.
//
// Needs the native module built with its `web` feature (crates/node-host).
import { useEffect, useImperativeHandle, useRef, useState, type FC, type Ref } from "react";
import { t, type Text } from "@rouge-kit/intl";
import type { CompiledStyle } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import type { WebProfile } from "./profile.ts";
import { WebViewNotice } from "./webViewNotice.tsx";

//
// Types.
//

interface WebHost {
  webOpen(source: string, url: string, isTransparent: boolean, profile: string, onSaid: () => void): number;
  /** What the view said since the last call: `Said[]`. */
  webHear(id: number): string;
  webNavigate(id: number, url: string): void;
  webCommand(id: number, command: "back" | "forward" | "reload" | "stop"): void;
  webEval(id: number, script: string): void;
  webClose(id: number): void;
}

/** "closed": the page closed itself. The app is not told of it, and the view keeps the last picture. Nobody
 *  meets that yet: only a page that another opened may close itself, and an app cannot take one so far. */
type Life = "live" | "silent" | "stopped" | "closed";

type Said =
  | { readonly is: "state"; readonly life?: Life; readonly state: Partial<WebViewState> }
  | { readonly is: "first-frame"; readonly ms: number }
  | { readonly is: "error"; readonly url: string; readonly message: string };

export interface WebViewState {
  /** `src` until the page shows its first document. Empty when its address cannot be known. */
  readonly url: string;
  readonly title: string;
  readonly isLoading: boolean;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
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
  /** The first address, not the present one: never give it what `onStateChange` tells. Changing it navigates. */
  readonly src: string;
  /** Where the page keeps cookies and site data: `profile(name)` or `privateProfile()`. Default
   *  `profile("default")`. A page's is fixed: a view cannot be given another, so give the element another `key`. */
  readonly profile?: WebProfile;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
  /** The accessible name. Default "Web page". */
  readonly label?: Text;
  /** By default the view fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
  /** Navigation, history and scripts: `navigate`, `back`, `forward`, `reload`, `stop`, `eval`. */
  readonly ref?: Ref<WebViewHandle>;
  readonly onStateChange?: (state: WebViewState) => void;
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (url: string, message: string) => void;
}

//
// Style.
//

const Frame = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
`;

//
// Component.
//

export const WebView: FC<WebViewProps> = props => {
  const { src, profile, isTransparent, label = t`Web page`, className, style, testID, ref, onStateChange, onFirstFrame, onLoadError } = props;
  const [source] = useState(() => `web-${process.pid}-${next++}`);
  const [life, setLife] = useState<Life>("live");
  const id = useRef(0);
  const profileId = profile?.id ?? "default";
  const [openedIn] = useState(profileId);
  // Loudly: a page that went on in the old one would keep on the disk what the app now wants kept nowhere.
  if (profileId !== openedIn) {
    throw new Error("a web view's profile cannot be changed: give the element another key");
  }
  const state = useRef<WebViewState>({ url: src, title: "", isLoading: true, canGoBack: false, canGoForward: false });
  const handlers = useRef({ onStateChange, onFirstFrame, onLoadError });
  handlers.current = { onStateChange, onFirstFrame, onLoadError };
  const host = loadHost() as unknown as WebHost;

  const hear = (said: Said) => {
    if (said.is === "first-frame") {
      handlers.current.onFirstFrame?.(said.ms);
    } else if (said.is === "error") {
      handlers.current.onLoadError?.(said.url, said.message);
    } else {
      if (said.life) {
        setLife(said.life);
      }
      state.current = { ...state.current, ...said.state };
      handlers.current.onStateChange?.(state.current);
    }
  };

  useEffect(() => {
    id.current = host.webOpen(source, src, !!isTransparent, openedIn, () => {
      (JSON.parse(host.webHear(id.current)) as Said[]).forEach(hear);
    });
    return () => host.webClose(id.current);
    // The view lives as long as the element; `src` changes are navigations (below).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const isFirst = useRef(true);
  useEffect(() => {
    if (isFirst.current) {
      isFirst.current = false;
    } else {
      host.webNavigate(id.current, src);
    }
  }, [src]);

  const reload = () => host.webCommand(id.current, "reload");

  useImperativeHandle(ref, () => ({
    navigate: (url) => host.webNavigate(id.current, url),
    back: () => host.webCommand(id.current, "back"),
    forward: () => host.webCommand(id.current, "forward"),
    reload,
    stop: () => host.webCommand(id.current, "stop"),
    eval: (script) => host.webEval(id.current, script),
  }));

  return (
    <Frame className={className} style={style}>
      <surface source={source} focusable aria-label={label} testID={testID} style={{ w: "full", h: "full" }} />
      {life === "silent" || life === "stopped" ? <WebViewNotice isStopped={life === "stopped"} testID={testID && `${testID}-notice`} onReload={reload} /> : undefined}
    </Frame>
  );
};
