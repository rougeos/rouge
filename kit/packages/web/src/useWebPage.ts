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
    openWebPage({ ...options, onClosed: () => latest.current.onClosed?.(), onNewPage: (offer) => latest.current.onNewPage?.(offer) }),
  );
  const asked = useRef(options.address);

  useEffect(() => () => page.close(), [page]);

  useEffect(() => {
    if (asked.current !== options.address) {
      asked.current = options.address;
      page.go(options.address);
    }
  }, [page, options.address]);

  return page;
}
