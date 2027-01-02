import { useState } from "react";
import { controller } from "@rouge-kit/react";
import type { QueuedTransfer } from "./transferQueue.ts";
import type { TransferEvidence } from "./useTransfers.ts";

/** Show in Files: the item of this name in this folder, if it is still the one with this identity.
 *  Answers false where that one could not be located. */
export type ShowCopied = (destination: string, name: string, item: string | undefined) => Promise<boolean>;

export interface ShowCopiedController {
  /** The transfers whose folder the last press did not find. */
  readonly lost: ReadonlySet<string>;
  readonly showCopied: (transfer: QueuedTransfer | TransferEvidence) => Promise<void>;
}

export const useShowCopied = controller(function useShowCopied(show: ShowCopied): ShowCopiedController {
  const [lost, setLost] = useState<ReadonlySet<string>>(new Set());
  const showCopied = async (transfer: QueuedTransfer | TransferEvidence) => {
    const { id, destination, targetName } = "request" in transfer ? transfer.request : transfer;
    const isFound = await show(destination, targetName, transfer.result?.folder?.item);
    setLost(current => {
      const next = new Set(current);
      if (isFound) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };
  return { lost, showCopied };
});
