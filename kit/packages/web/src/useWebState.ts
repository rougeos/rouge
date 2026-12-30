import { useSyncExternalStore } from "react";
import type { OwnWebPage, WebPage, WebState } from "./openWebPage.ts";

//
// Hook.
//

/** The page's state, redrawn on each change. */
export function useWebState(page: WebPage): WebState {
  const { subscribe } = page as OwnWebPage;
  return useSyncExternalStore(subscribe, () => page.state);
}
