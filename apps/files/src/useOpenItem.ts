import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { AppsResult, OpenResult, Press, SaveResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { isLookOnly } from "./accountPlaces.ts";
import { filePath } from "./filePath.ts";
import type { FolderEntry } from "./folderCache.ts";
import { FilesWindowContext } from "./useWindowState.ts";

//
// Types.
//

export type Apps = Pick<typeof import("@rouge-kit/apps"), "appsForFile" | "openFile" | "openFileWith" | "saveDefaultApp">;
type OpenState = AppsResult | OpenResult | { readonly kind: "unavailable" } | { readonly kind: "opening" } | { readonly kind: "listing" };

interface Save {
  readonly fileKind: string;
  readonly appId: string;
  readonly result: SaveResult | { readonly kind: "saving" } | { readonly kind: "unknown" };
}

interface Display {
  readonly target: Buffer;
  readonly state: OpenState;
  readonly choiceVisit?: () => boolean;
  readonly saveState?: Save;
  readonly pending?: { readonly controller: AbortController; readonly from: Display | undefined };
}

export interface OpenItemController {
  readonly canOpen: boolean;
  readonly state: OpenState | undefined;
  readonly saveState: Save | undefined;
  readonly open: (press?: Press) => Promise<void>;
  readonly listApps: () => Promise<void>;
  readonly openWith: (appId: string) => Promise<void>;
  readonly setDefaultAndOpen: (appId: string) => Promise<void>;
  readonly cancel: () => void;
}

//
// Controller.
//

// Closing retires the browser's actions and replies. Only an explicit
// Cancel from a live browser can interrupt an Open already given to Kit.
export const useOpenItem = controller(function useOpenItem(
  home: string | undefined, folder: string, item: FolderEntry | undefined, apps: Apps, isCurrent?: () => boolean,
): OpenItemController {
  // The same path can name a replacement. A fresh row starts a fresh
  // request, while sorting or redrawing with the same row changes nothing.
  const closed = useContext(FilesWindowContext)?.closed;
  const target = useMemo(() => !closed?.aborted && home !== undefined && !isLookOnly(folder) && item?.kind === "file"
    ? filePath(home, folder, item.name) : undefined, [closed, home, folder, item]);
  const [last, setDisplay] = useState<Display>();
  // A row invoked during selection may open in the first layout with its
  // new target. Neither its state nor its request guard uses the old reply.
  const display = last?.target === target ? last : undefined;
  const state = display?.state;
  const current = useRef<Buffer | undefined>(undefined);
  const latest = useRef<Display | undefined>(undefined);

  const show = (next: Display | undefined) => {
    latest.current = next;
    setDisplay(next);
  };

  useLayoutEffect(() => {
    current.current = target;
    show(undefined);
    return () => {
      current.current = undefined;
      latest.current = undefined;
    };
  }, [target]);

  // A new listing may reuse a row. Retire the old choice without interrupting an Open already sent.
  useLayoutEffect(() => {
    if (display?.choiceVisit && display.choiceVisit !== isCurrent && latest.current === display) show(undefined);
  }, [display, isCurrent]);

  const request = async (
    action: "open" | "list" | { readonly appId: string; readonly isDefaultChange: boolean }, press?: Press,
  ) => {
    // Guard in the same event turn, before the disabled control renders.
    if (!target || current.current !== target || latest.current !== display || display?.pending || state?.kind === "noAnswer") {
      return;
    }
    if (closed?.aborted || (isCurrent && !isCurrent()) || (display?.choiceVisit && display.choiceVisit !== isCurrent)) return;
    const hasChoice = state?.kind === "apps" || state?.kind === "needsChoice";
    let saveState: Save | undefined;
    if (typeof action === "object") {
      if (!hasChoice || !state.apps.some(app => app.id === action.appId)) return;
      if (action.isDefaultChange) {
        if (state.reason === "choicesUnreadable") return;
        saveState = { fileKind: state.fileKind, appId: action.appId, result: { kind: "saving" } };
      }
    } else if (hasChoice) {
      return;
    }
    const pending = { controller: new AbortController(), from: display };
    let next: OpenState = { kind: action === "list" ? "listing" : "opening" };
    show({ target, state: next, saveState, pending });

    // Keep both answers on this request, in either order. A newer row
    // retires them together, even if it has the same name.
    const publish = () => {
      if (closed?.aborted || latest.current?.pending !== pending) return;
      const busy = next.kind === "listing" || next.kind === "opening" || saveState?.result.kind === "saving";
      const choiceVisit = next.kind === "apps" || next.kind === "needsChoice" ? isCurrent : undefined;
      show({ target, state: next, saveState, choiceVisit, pending: busy ? pending : undefined });
    };
    const send = async () => {
      try {
        const options = { signal: pending.controller.signal, press };
        const answer = action === "list" ? await apps.appsForFile(target)
          : action === "open" ? await apps.openFile(target, options)
          : await apps.openFileWith(target, action.appId, options);
        next = answer ?? { kind: "unavailable" };
      } catch {
        next = { kind: "unavailable" };
      }
      publish();
    };

    // Give Kit the press for Open first. Saving the explicit choice is
    // independent of whether the viewer answers or takes the file.
    const sent = send();
    if (saveState && !closed?.aborted) {
      let result: Save["result"];
      try {
        result = await apps.saveDefaultApp(saveState.fileKind, saveState.appId);
      } catch {
        result = { kind: "unknown" };
      }
      saveState = { ...saveState, result };
      publish();
    }
    await sent;
  };

  const cancel = () => {
    const job = latest.current;
    // Cancel from the same press is valid before the opening state renders.
    // A callback from an older chooser cannot dismiss a later answer.
    if (closed?.aborted || !job || current.current !== target) return;
    if (job !== display && !(job.pending && (job.pending.from === display || job.pending === display?.pending))) {
      return;
    }
    // Only Kit knows whether a delivery has already happened. Keep its
    // answer even on abort. A lookup alone cannot have launched an app.
    if (job.state.kind === "opening") {
      job.pending?.controller.abort();
      return;
    }
    // A submitted preference write has no cancellation operation.
    if (job.saveState?.result.kind !== "saving") show(undefined);
  };

  return {
    canOpen: !!target && !display?.pending
      && state?.kind !== "noAnswer" && state?.kind !== "apps" && state?.kind !== "needsChoice",
    state,
    saveState: display?.saveState,
    open: press => request("open", press),
    listApps: () => request("list"),
    openWith: appId => request({ appId, isDefaultChange: false }),
    setDefaultAndOpen: appId => request({ appId, isDefaultChange: true }),
    cancel,
  };
});
