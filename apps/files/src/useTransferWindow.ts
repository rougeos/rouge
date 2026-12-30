import { useCallback, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { nameBytes, nameKey } from "./byteNames.ts";
import type { QueuedTransfer, QueueSnapshot, TransferQueue, TransferWindowReason } from "./transferQueue.ts";

const NONE = new Set<string>();

export type TransferAction = "stop" | "suggest" | "keepBoth" | "skip" | "retry" | "dismiss";
export type QuitChoice = "cancel" | "stop" | "finish";

export interface TransferWindowController {
  readonly reason: TransferWindowReason;
  readonly act: (transfer: QueuedTransfer, action: TransferAction) => void;
  readonly clearFinished: (rows: readonly QueuedTransfer[]) => void;
  readonly answerQuit: (shown: NonNullable<QueueSnapshot["quit"]>, choice: QuitChoice) => void;
}

// Keep every byte of the original name. If another file already has this
// suggestion, the no-replacement producer reports a fresh conflict.
function suggestion({ name, attempt }: QueuedTransfer) {
  const bytes = name.startsWith("\0") ? nameBytes(name) : Buffer.from(name);
  const dot = bytes.lastIndexOf(46);
  const end = dot > 0 && dot < bytes.length - 1 ? dot : bytes.length;
  return nameKey(Buffer.concat([bytes.subarray(0, end), Buffer.from(` ${attempt + 1}`), bytes.subarray(end)]));
}

// Keep this reader at session scope, even with no windows and an empty
// queue. The last browser can close while a selection is still being checked.
export const useTransferWindow = controller(function useTransferWindow(
  queue: TransferQueue, hasBrowser: boolean, visibleSeparately: ReadonlySet<string> = NONE,
): TransferWindowController {
  const subscribe = useCallback((notify: () => void) => queue.subscribe(notify), [queue]);
  const reason = useSyncExternalStore(subscribe, () =>
    hasBrowser ? undefined : queue.windowReason(visibleSeparately));
  const act = useCallback((transfer: QueuedTransfer, action: TransferAction) => {
    const { conflict } = transfer;
    switch (action) {
      case "stop": queue.cancel(transfer); break;
      case "retry": queue.retry(transfer); break;
      case "dismiss": queue.dismiss(transfer); break;
      case "skip": if (conflict) queue.skip(conflict); break;
      case "keepBoth": if (conflict) queue.keepBoth(conflict); break;
      case "suggest": if (conflict && !conflict.proposal) queue.propose(conflict, suggestion(transfer)); break;
    }
  }, [queue]);
  const clearFinished = useCallback((rows: readonly QueuedTransfer[]) => queue.clearFinished(rows), [queue]);
  return { reason, act, clearFinished, answerQuit: (shown, choice) => queue.answerQuit(shown, choice) };
});
