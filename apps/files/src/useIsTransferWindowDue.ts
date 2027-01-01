import { useEffect, useState } from "react";
import { isConfirmed, type QueuedTransfer } from "./transferQueue.ts";

// A question, a failure and what is not whole are said however quickly they came.
function isToBeSaid({ phase, result }: QueuedTransfer) {
  return phase === "failed" || phase === "conflict" || !!result && result.kind !== "canceled" && !isConfirmed(result);
}

/** Whether the rows are to be shown: at once when `delay` is 0 or something must be said, otherwise
 *  once work has lasted that long. Once shown it stays while there are rows. */
export function useIsTransferWindowDue(
  transfers: readonly QueuedTransfer[], isAsking: boolean, delay: number,
): boolean {
  const hasRows = transfers.length > 0;
  const isWorking = transfers.some(row => !row.result);
  const isNow = !delay || isAsking || transfers.some(isToBeSaid);
  const [isDue, setDue] = useState(false);
  useEffect(() => {
    if (!hasRows) {
      setDue(false);
    } else if (isNow) {
      setDue(true);
    }
  }, [hasRows, isNow]);
  useEffect(() => {
    if (!isWorking || !delay) {
      return;
    }
    const timer = setTimeout(() => setDue(true), delay);
    return () => clearTimeout(timer);
  }, [isWorking, delay]);
  return isNow || isDue && hasRows;
}
