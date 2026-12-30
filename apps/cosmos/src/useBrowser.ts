// One page for the lifetime of the view (T503). History and loading belong to the engine.
import { useRef, useState, type Ref } from "react";
import { controller } from "@rouge-kit/react";
import type { WebViewHandle, WebViewState } from "@rouge-kit/web";

export interface BrowserController {
  readonly src: string;
  readonly view: Ref<WebViewHandle>;
  readonly state: WebViewState;
  readonly onStateChange: (state: WebViewState) => void;
  readonly visit: (address: string) => boolean;
  readonly back: () => void;
  readonly forward: () => void;
  readonly reload: () => void;
  readonly stop: () => void;
}

function webAddress(input: string): string | undefined {
  const address = input.trim();
  if (!/^https?:\/\//i.test(address)) {
    return undefined;
  }
  const url = URL.parse(address);
  return url && !url.username && !url.password ? url.href : undefined;
}

export const useBrowser = controller(function useBrowser(defaultAddress: string | undefined): BrowserController {
  // Giving a reported address back to src would issue a second visit for every link or redirect.
  const [src] = useState(() => webAddress(defaultAddress ?? "") ?? "about:blank");
  const view = useRef<WebViewHandle>(null);
  const [state, setState] = useState<WebViewState>({
    url: src, title: "", isLoading: true, canGoBack: false, canGoForward: false,
  });

  return {
    src,
    view,
    state,
    onStateChange: setState,
    visit: address => {
      const url = webAddress(address);
      if (!url || !view.current) {
        return false;
      }
      view.current.navigate(url);
      return true;
    },
    back: () => view.current?.back(),
    forward: () => view.current?.forward(),
    reload: () => view.current?.reload(),
    stop: () => view.current?.stop(),
  };
});
