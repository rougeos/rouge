// The two addresses of the sign-in window (T2161): what it opens, and what it shows of where its page is.

/** An address that is nobody's: only a network with a sign-in page answers for it. */
const NOBODYS = "http://192.0.2.1/";

/** `http://` and an address in numbers: no name, user, port, path or anything after it. */
const NUMBERED = /^http:\/\/(?:([0-9.]+)|\[([0-9A-Fa-f:.]+)\])\/?$/;

const MAX_HOST = 64;

/** What the window opens: the network service's `sign_in_open` where it is what the service says it
 *  writes, else the fixed address. */
export function signInAddress(open: string | undefined): string {
  const { isIPv4, isIPv6 } = process.getBuiltinModule("node:net");
  const found = open === undefined || open.length > MAX_HOST ? null : NUMBERED.exec(open);
  const isNumbered = found !== null && (found[1] !== undefined ? isIPv4(found[1]) : isIPv6(found[2]!));
  return isNumbered ? open! : NOBODYS;
}

/** Where a page is, as a person can judge it: the scheme and the host, a host in other letters in its
 *  `xn--` form. A long host loses its start, as its end says whose it is. Undefined: no web page's
 *  address. */
export function shownAddress(page: string): string | undefined {
  const url = URL.parse(page);
  if (url === null || (url.protocol !== "http:" && url.protocol !== "https:") || url.host === "") return undefined;
  const host = url.host.length > MAX_HOST ? `…${url.host.slice(1 - MAX_HOST)}` : url.host;
  return `${url.protocol}//${host}`;
}
