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

// What a person types may leave out the scheme, when it can only be a host. The other addresses keep
// to `webAddress`.
export function typedAddress(input: string): string | undefined {
  const address = input.trim();
  if (/^https?:\/\//i.test(address)) {
    return webAddress(address);
  }
  // A host, in brackets if it is IPv6, then a port in digits: no other scheme and no name or password.
  const authority = address.split(/[/?#]/, 1)[0] ?? "";
  const host = /^(\[[^\]]*\]|[^:@\\%[\]]+)(:\d+)?$/.exec(authority)?.[1];
  const url = host && !/\s/.test(address) ? URL.parse(`https://${address}`) : null;
  if (!host || !url) {
    return undefined;
  }
  const name = url.hostname.replace(/\.$/, "");
  const isAddress = /^\d+\.\d+\.\d+\.\d+$/.test(name);
  // A parser also reads 3.14 or 127.1 as an address. Only one written in full is taken for one.
  if (isAddress && name !== host.replace(/\.$/, "")) {
    return undefined;
  }
  const isLocal = name === "localhost" || name.endsWith(".localhost") || name === "[::1]" || (isAddress && name.startsWith("127."));
  if (!isLocal && !name.startsWith("[") && !/^[\w-]+(\.[\w-]+)+$/.test(name)) {
    return undefined;
  }
  return isLocal ? new URL(`http://${address}`).href : url.href;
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
      const url = typedAddress(address);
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
