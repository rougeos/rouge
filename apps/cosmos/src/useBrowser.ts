// One live page per named profile, independent of the view showing it (T503, T2685, T2686).
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { profile, useWebPage, useWebState, type WebPage, type WebState } from "@rouge-kit/web";

export type Profile = "personal" | "studio";

/** What a typed text asks for: a page to load, by its address or by a search, or nothing at all. */
export type Typed =
  | { readonly kind: "address"; readonly address: string }
  | { readonly kind: "search"; readonly address: string }
  | { readonly kind: "refusal" };

// The one place the search engine is named (T3234).
const SEARCH = "https://www.google.com/search";

// A longer text is a pasted document, which is not sent to anybody.
const LONGEST_SEARCH = 2048;

// Schemes that are taken for one without "//" after them. Any word with "//" after its colon is one.
const SCHEMES = /^(about|blob|chrome|chrome-extension|data|devtools|file|filesystem|ftp|ftps|git|http|https|intent|irc|javascript|ldap|magnet|mailto|nfs|rdp|sftp|sip|smb|sms|ssh|tel|vbscript|view-source|vnc|webcal|ws|wss|xmpp):\S/i;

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

function isPort(digits: string): boolean {
  return /^\d+$/.test(digits) && Number(digits) >= 1 && Number(digits) <= 65535;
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
  const [, host, port] = /^(\[[^\]]*\]|[^:@\\%[\]]+)(?::(\d+))?$/.exec(authority) ?? [];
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
  // A computer on the person's own network: one name with a letter, then a port or a slash. An "@"
  // after a port may end a password that has a slash in it.
  const isNetworkName = /^[\w-]+$/.test(name) && /\p{L}/u.test(host) && !SCHEMES.test(address)
    && (port ? isPort(port) && !address.includes("@") : address[authority.length] === "/");
  if (!isLocal && !isNetworkName && !name.startsWith("[") && !/^[\w-]+(\.[\w-]+)+$/.test(name)) {
    return undefined;
  }
  // No public certificate exists for a name on the person's own network.
  return isLocal || isNetworkName ? new URL(`http://${address}`).href : url.href;
}

// What must not leave the computer: a name or a password, a file's path, a link of another kind.
// "?" forces a search for a web address too, and for nothing else of these.
function isPrivate(text: string, isForced: boolean): boolean {
  // A path, also one pasted in quotes: from the root or the home folder, or as Windows writes it.
  if (/^["']*([/~]|\\\\|[a-z]:\\)/i.test(text)) {
    return true;
  }
  // "define: cat" and "C++: templates" have no scheme: nothing follows a scheme's colon but its rest.
  const isLink = /^[a-z][a-z\d+.-]*:\/\//i.test(text) || SCHEMES.test(text);
  if (isLink && !(isForced && /^https?:\/\//i.test(text))) {
    return true;
  }
  // One word with "@" before any path is a name at a host, unless it is a handle, as "@name".
  if (!/\s/.test(text) && /^[^/?#]*@/.test(text) && !/^@[^.@/?#]*$/.test(text)) {
    return true;
  }
  // Among other words: an address with a name in it, or name:password@host.
  return text.split(/\s+/).some(word => /:\/\/[^/?#]*@/.test(word) || /^[^/?#:@]+:(?!\/\/)[^@]*@/.test(word));
}

// One word that is meant as an address, but for its port. It may name a computer on the person's own
// network, so it is not searched for. "define:cat" and "std::vector" are not meant as one.
function hasWrongPort(text: string): boolean {
  const [, host = "", port = ""] = /^(\[[^\]]*\]|[^\s/?#:@[\]]+):([^/?#]*)(?=$|[/?#])/.exec(text) ?? [];
  if (!host || /\s/.test(text) || port.startsWith(":") || isPort(port)) {
    return false;
  }
  // A host that can be nothing else takes any such port. One name takes only one written as a number.
  const isHost = /^(localhost|\[.*\]|\d+(\.\d+){3}|[\w-]+(\.[\w-]+)*\.[a-z][\w-]*)$/i.test(host);
  return isHost || (/\p{L}/u.test(host) && /^\d/.test(port));
}

export function resolveTyped(input: string): Typed {
  const typed = input.trim();
  const isForced = typed.startsWith("?");
  const text = isForced ? typed.slice(1).trim() : typed;
  const address = isForced ? undefined : typedAddress(text);
  if (address) {
    return { kind: "address", address };
  }
  if (!text || text.length > LONGEST_SEARCH || isPrivate(text, isForced) || (!isForced && hasWrongPort(text))) {
    return { kind: "refusal" };
  }
  const url = new URL(SEARCH);
  // Line breaks from a paste are spaces.
  url.searchParams.set("q", text.replace(/\s+/g, " "));
  return { kind: "search", address: url.href };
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
      const typed = resolveTyped(address);
      if (typed.kind === "refusal") {
        return false;
      }
      page.go(typed.address);
      return true;
    },
    back: () => page.back(),
    forward: () => page.forward(),
    reload: () => page.reload(),
    stop: () => page.stop(),
  };
});
