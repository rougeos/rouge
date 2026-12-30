// One live page per named profile, independent of the view showing it (T503, T2685, T2686).
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { profile, useWebPage, useWebState, type WebPage, type WebState } from "@rouge-kit/web";

export type Profile = "personal" | "studio";

export interface BrowserController {
  readonly page: WebPage;
  readonly state: WebState;
  readonly idleAddress: string;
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

export const useBrowser = controller(function useBrowser(defaultAddress: string | undefined, selected: Profile): BrowserController {
  // A changed address asks for another visit. Keep the first one through links and redirects.
  const [initialAddress] = useState(() => webAddress(defaultAddress ?? "") ?? "about:blank");
  const personal = useWebPage({ address: initialAddress, profile: profile("personal") });
  const studio = useWebPage({ address: "about:blank", profile: profile("studio") });
  const page = selected === "personal" ? personal : studio;
  const state = useWebState(page);
  const { address, pending, error } = state;
  const current = address === "about:blank" ? "" : address;
  // The engine keeps the last document's address while showing its error page.
  const idleAddress = pending && (pending.isFromPerson || current === "")
    ? pending.address
    : (error && webAddress(error.address)) ?? current;

  return {
    page,
    state,
    idleAddress,
    isInitiallyBlank: selected === "studio" || initialAddress === "about:blank",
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
