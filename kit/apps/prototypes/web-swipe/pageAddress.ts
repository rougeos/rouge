// The addresses of the trial's own pages (pages/), and what the address field shows and takes.

//
// Constants.
//

/** The folder of the pages, as the engine reads them: files, so that nothing needs a network. */
const PAGES = new URL("./pages/", import.meta.url).href;

/** How the field names one of them. */
const SHORT = "notes/";

export const START_PAGE = `${PAGES}start.html`;

//
// Addresses.
//

export function shownAddress(url: string): string {
  return url.startsWith(PAGES) ? SHORT + url.slice(PAGES.length) : url;
}

/** What a typed address means: a page of ours, else a site, with `https://` put before one that
 *  names no scheme. */
export function typedAddress(text: string): string {
  const typed = text.trim();
  if (typed.startsWith(SHORT)) {
    return PAGES + typed.slice(SHORT.length);
  }
  return /^(https?:\/\/|about:|data:)/i.test(typed) ? typed : `https://${typed}`;
}
