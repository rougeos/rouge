import { useEffect, useRef, useState } from "react";
import { openWebPage, type WebPage, type WebPageOptions } from "./openWebPage.ts";

//
// Hook.
//

/** One page of a screen: closed when the component goes away. A changed `address` navigates there. */
export function useWebPage(options: WebPageOptions): WebPage {
  const latest = useRef(options);
  latest.current = options;
  const [page] = useState(() =>
    openWebPage({
      ...options,
      onClosed: () => latest.current.onClosed?.(),
      onNewPage: (offer) => latest.current.onNewPage?.(offer),
      onDownload: (download) => latest.current.onDownload?.(download),
    }),
  );
  const asked = useRef(options.address);
  const [openedIn] = useState(() => options.profile?.id ?? "default");
  // As a view with a `src`: a page does not go on in the old one without a word.
  if ((options.profile?.id ?? "default") !== openedIn) {
    throw new Error("a web page's profile cannot be changed: give the component another key");
  }

  useEffect(() => () => page.close(), [page]);

  useEffect(() => {
    if (asked.current !== options.address) {
      asked.current = options.address;
      page.go(options.address);
    }
  }, [page, options.address]);

  return page;
}
