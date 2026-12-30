// What `WebView` shows for an address (webView.tsx): a page of its own, for as long as it is there.
import { useEffect, useImperativeHandle, useRef, useState, type FC, type Ref } from "react";
import type { Text } from "@rouge-kit/intl";
import type { CompiledStyle } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { openWebPage, type OwnWebPage, type OwnWebPageOptions } from "./openWebPage.ts";
import { PageView } from "./pageView.tsx";
import type { WebProfile } from "./profile.ts";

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

export interface AddressViewProps {
  /** The first address, not the present one: never give it what `onStateChange` tells. Changing it navigates. */
  readonly src: string;
  /** Where the page keeps cookies and site data: `profile(name)` or `privateProfile()`. Default
   *  `profile("default")`. A page's is fixed: a view cannot be given another, so give the element another `key`. */
  readonly profile?: WebProfile;
  /** The page's own background shows through where it is transparent. */
  readonly isTransparent?: boolean;
  /** Whether a sideways stroke of two fingers that nothing in the page can use goes on to what is around the
   *  view, as a stroke beside the page does: for a swipe back and forward (docs/web-view.md). */
  readonly hasFreeStrokes?: boolean;
  /** Navigation, history and scripts: `navigate`, `back`, `forward`, `reload`, `stop`, `eval`. */
  readonly ref?: Ref<WebViewHandle>;
  readonly onStateChange?: (state: WebViewState) => void;
  readonly onFirstFrame?: (ms: number) => void;
  readonly onLoadError?: (url: string, message: string) => void;
  /** The accessible name. Default "Web page". */
  readonly label?: Text;
  readonly className?: string;
  readonly style?: CompiledStyle;
  readonly testID?: string;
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

export const AddressView: FC<AddressViewProps> = props => {
  const { src, profile, isTransparent, hasFreeStrokes, ref, onStateChange, onFirstFrame, onLoadError, label, className, style, testID } = props;
  const handlers = useRef({ onStateChange, onFirstFrame, onLoadError });
  handlers.current = { onStateChange, onFirstFrame, onLoadError };
  const [page, setPage] = useState<OwnWebPage | undefined>(undefined);
  const asked = useRef(src);
  const [openedIn] = useState(profile);
  // Loudly: a page that went on in the old one would keep on the disk what the app now wants kept nowhere.
  if ((profile?.id ?? "default") !== (openedIn?.id ?? "default")) {
    throw new Error("a web view's profile cannot be changed: give the element another key");
  }

  useEffect(() => {
    const options: OwnWebPageOptions = {
      address: asked.current,
      profile: openedIn,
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
    // Not before there is a page: a change meanwhile is then still to be made when it is there.
    if (page && asked.current !== src) {
      asked.current = src;
      page.go(src);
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

  return page ? (
    <PageView page={page} hasFreeStrokes={hasFreeStrokes} label={label} className={className} style={style} testID={testID} />
  ) : (
    <Frame className={className} style={style} />
  );
};
