import { useCallback, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import type { TransferQueue, TransferWindowReason } from "./transferQueue.ts";

export interface TransferWindowController {
  readonly reason: TransferWindowReason;
}

// Keep this reader at session scope, even with no windows and an empty
// queue. The last browser can close while a selection is still being checked.
export const useTransferWindow = controller(function useTransferWindow(
  queue: TransferQueue, hasBrowser: boolean, visibleSeparately: ReadonlySet<string>,
): TransferWindowController {
  const subscribe = useCallback((notify: () => void) => queue.subscribe(notify), [queue]);
  const reason = useSyncExternalStore(subscribe, () =>
    hasBrowser ? undefined : queue.windowReason(visibleSeparately));
  return { reason };
});
