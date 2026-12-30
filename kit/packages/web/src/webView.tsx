// WebView: a web page (docs/web-view.md). A web engine draws it in processes of its own, and it is shown
// in a surface, an element of ours like any other: laid out, clipped, faded and animated, with our
// elements above it. Pointer, wheel and keys over it go to the page.
//
// Given a `page`, it shows that page, which lives on without it. Given a `src`, it has a page of its own for
// as long as it is there.
//
// A page that stopped, or whose engine does not answer, keeps its last picture under a notice with the
// way back (webViewNotice.tsx). The keyboard is the app's again meanwhile, so Tab reaches that button.
//
// Needs the native module built with its `web` feature (crates/node-host).
import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState, useSyncExternalStore, type FC, type Ref } from "react";
import { t, type Text } from "@rouge-kit/intl";
import type { CompiledStyle } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { openWebPage, type OwnWebPage, type OwnWebPageOptions, type WebPage } from "./openWebPage.ts";
import { useWebState } from "./useWebState.ts";
import { WebViewNotice } from "./webViewNotice.tsx";

//
// Types.
//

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
// Props.
//

interface BoxProps {
  /** The accessible name. Default "Web page". */
  readonly label?: Text;
  /** By default the view fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
}

interface PageViewProps extends BoxProps {
  /** The page to show. One page is in one view at a time: of two, the newer has it. */
  readonly page: WebPage;
}

interface AddressViewProps extends BoxProps {
  /** The first address, not the present one: never give it what `onStateChange` tells. Changing it navigates. */
  readonly src: string;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
  /** Navigation, history and scripts: `navigate`, `back`, `forward`, `reload`, `stop`, `eval`. */
  readonly ref?: Ref<WebViewHandle>;
  readonly onStateChange?: (state: WebViewState) => void;
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (url: string, message: string) => void;
}

export type WebViewProps =
  | (PageViewProps & { readonly [K in Exclude<keyof AddressViewProps, keyof BoxProps>]?: undefined })
  | (AddressViewProps & { readonly page?: undefined });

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

const PageView: FC<PageViewProps> = props => {
  const { page, label = t`Web page`, className, style, testID } = props;
  const { subscribe, claim, viewer, source } = page as OwnWebPage;
  const [own] = useState(() => ({}));
  const isShowing = useSyncExternalStore(subscribe, () => viewer() === own);
  const { life, isAnswering } = useWebState(page);

  useLayoutEffect(() => claim(own), [claim, own]);

  return (
    <Frame className={className} style={style}>
      {isShowing && source !== undefined && life !== "closed" ? (
        <surface key={source} source={source} focusable aria-label={label} testID={testID} style={{ w: "full", h: "full" }} />
      ) : undefined}
      {isShowing && (life === "crashed" || !isAnswering) ? (
        <WebViewNotice isStopped={life === "crashed"} testID={testID && `${testID}-notice`} onReload={() => page.reload()} />
      ) : undefined}
    </Frame>
  );
};

const AddressView: FC<AddressViewProps> = props => {
  const { src, isTransparent, ref, onStateChange, onFirstFrame, onLoadError, ...box } = props;
  const handlers = useRef({ onStateChange, onFirstFrame, onLoadError });
  handlers.current = { onStateChange, onFirstFrame, onLoadError };
  const [page, setPage] = useState<OwnWebPage | undefined>(undefined);
  const asked = useRef(src);

  useEffect(() => {
    const options: OwnWebPageOptions = {
      address: asked.current,
      // As this form always did: a site that a press opens is the next page of the same view.
      onNewPage: ({ address, isFromPress }) => {
        if (isFromPress && /^https?:/.test(address)) {
          opened.go(address);
        }
      },
      isTransparent,
      onFirstFrame: (ms) => handlers.current.onFirstFrame?.(ms),
      onLoadError: (url, message) => handlers.current.onLoadError?.(url, message),
    };
    const opened = openWebPage(options) as OwnWebPage;
    let told = opened.state;
    opened.subscribe(() => {
      const { address, title, isLoading, canGoBack, canGoForward, life } = opened.state;
      // Also called when another view takes the page.
      if (opened.state !== told && life !== "closed") {
        told = opened.state;
        handlers.current.onStateChange?.({ url: address, title, isLoading, canGoBack, canGoForward });
      }
    });
    setPage(opened);
    return () => opened.close();
    // The page lives as long as the element; `src` changes are navigations (below).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (asked.current !== src) {
      asked.current = src;
      page?.go(src);
    }
  }, [page, src]);

  useImperativeHandle(ref, () => ({
    navigate: (url) => page?.go(url),
    back: () => page?.back(),
    forward: () => page?.forward(),
    reload: () => page?.reload(),
    stop: () => page?.stop(),
    eval: (script) => page?.eval(script),
  }), [page]);

  return page ? <PageView {...box} page={page} /> : <Frame className={box.className} style={box.style} />;
};

export const WebView: FC<WebViewProps> = props =>
  props.page === undefined ? <AddressView {...props} /> : <PageView {...props} />;
