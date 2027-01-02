// A launch that asked to empty Trash (empty-trash), in the window that answers it: the question of
// Empty Trash and nothing else, once Trash is read (kit/docs/app-structure.md).
import { useContext, useEffect, useLayoutEffect, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { TrashRequestContext } from "./trashRequest.ts";
import type { DiscardedItem, TrashController } from "./useTrash.ts";
import type { TrashRemovalController } from "./useTrashRemoval.ts";

const never = () => () => {};
const no = () => false;

export const useTrashRequest = controller(function useTrashRequest(
  isInTrash: boolean, status: TrashController["status"], items: readonly DiscardedItem[],
  removal: TrashRemovalController, isBlocked: boolean,
): void {
  const request = useContext(TrashRequestContext);
  const isWanted = useSyncExternalStore(request?.subscribe ?? never, request?.isEmptyWanted ?? no);

  useLayoutEffect(() => {
    if (!request) return;
    request.isShown = isInTrash;
    request.isBusy = removal.isPending || !!removal.question || !!removal.problem;
  });
  useLayoutEffect(() => () => {
    if (!request) return;
    request.isShown = undefined;
    request.isBusy = false;
  }, [request]);

  useEffect(() => {
    if (!request || !isWanted || isInTrash && status === "loading") return;
    // Answered now or never: no question waits for later.
    request.forget();
    if (isInTrash && status === "ready" && items.length && !isBlocked) removal.askToEmpty(items, true);
  });
});
