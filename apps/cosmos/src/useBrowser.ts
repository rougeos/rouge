// One page for the lifetime of the browser window, independent of its view (T503, T2685).
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { useWebPage, useWebState, type WebPage, type WebState } from "@rouge-kit/web";

export interface BrowserController {
  readonly page: WebPage;
  readonly state: WebState;
  readonly isInitiallyBlank: boolean;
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
  // A changed address asks for another visit. Keep the first one through links and redirects.
  const [initialAddress] = useState(() => webAddress(defaultAddress ?? "") ?? "about:blank");
  const page = useWebPage({ address: initialAddress });
  const state = useWebState(page);

  return {
    page,
    state,
    isInitiallyBlank: initialAddress === "about:blank",
    visit: address => {
      const url = webAddress(address);
      if (!url) {
        return false;
      }
      page.go(url);
      return true;
    },
    back: () => page.back(),
    forward: () => page.forward(),
    reload: () => page.reload(),
    stop: () => page.stop(),
  };
});
