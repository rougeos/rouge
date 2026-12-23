import { isAbsolute } from "node:path";
import { useLayoutEffect, useMemo, useRef, useState } from "react";
import * as kitApps from "@rouge-kit/apps";
import type { AppsResult, OpenResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { nameBytes } from "./byteNames.ts";
import type { FolderEntry } from "./folderCache.ts";

//
// Types.
//

export type Apps = Pick<typeof kitApps, "appsForFile" | "openFile" | "openFileWith">;
type Result = AppsResult | OpenResult | { readonly kind: "unavailable" };
type OpenState = Result | { readonly kind: "opening" } | { readonly kind: "listing" };

interface Display {
  readonly target: Buffer;
  readonly state: OpenState;
  readonly pending?: { readonly controller: AbortController; readonly from: Display | undefined };
}

export interface OpenItemController {
  readonly canOpen: boolean;
  readonly state: OpenState | undefined;
  readonly open: () => Promise<void>;
  readonly listApps: () => Promise<void>;
  readonly openWith: (appId: string) => Promise<void>;
  readonly cancel: () => void;
}

//
// Controller.
//

// Only the selected file's key is a name. Its label can also be another
// file's literal name. Every component of its parent may itself be bytes.
function filePath(home: string, folder: string, key: string): Buffer {
  if (!isAbsolute(home) || home.includes("\0") || /[\ud800-\udfff]/u.test(home)) {
    throw new TypeError("Invalid Files home");
  }
  const bytes: Buffer[] = [Buffer.from(home.replace(/\/+$/, ""))];
  for (const part of [...(folder ? folder.split("/") : []), key]) {
    if (!part || part === "." || part === ".." || part.includes("/") || /[\ud800-\udfff]/u.test(part)) {
      throw new TypeError("Invalid Files entry");
    }
    if (part.includes("\0")) {
      bytes.push(Buffer.from("/"), nameBytes(part));
    } else {
      bytes.push(Buffer.from("/" + part));
    }
  }
  return Buffer.concat(bytes);
}

// No access to window state. Navigation, history and the current selection
// stay with the browser, even on cancellation or a missing default.
export const useOpenItem = controller(function useOpenItem(
  home: string | undefined, folder: string, item: FolderEntry | undefined, apps: Apps = kitApps,
): OpenItemController {
  // The same path can name a replacement. A fresh row starts a fresh
  // request, while sorting or redrawing with the same row changes nothing.
  const target = useMemo(() => home !== undefined && item?.kind === "file"
    ? filePath(home, folder, item.name) : undefined, [home, folder, item]);
  const [display, setDisplay] = useState<Display>();
  const state = display?.target === target ? display?.state : undefined;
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
      latest.current?.pending?.controller.abort();
      latest.current = undefined;
    };
  }, [target]);

  const request = async (action: "open" | "list" | { readonly appId: string }) => {
    // Guard in the same event turn, before the disabled control renders.
    if (!target || current.current !== target || latest.current !== display || display?.pending || state?.kind === "noAnswer") {
      return;
    }
    const hasChoice = state?.kind === "apps" || state?.kind === "needsChoice";
    if (typeof action === "object" ? !hasChoice || !state.apps.some(app => app.id === action.appId) : hasChoice) {
      return;
    }
    const controller = new AbortController();
    const job: Display = {
      target, state: { kind: action === "list" ? "listing" : "opening" },
      pending: { controller, from: display },
    };
    show(job);
    let next: Result;
    try {
      const options = { signal: controller.signal };
      next = action === "list" ? await apps.appsForFile(target)
        : action === "open" ? await apps.openFile(target, options)
        : await apps.openFileWith(target, action.appId, options);
    } catch {
      next = { kind: "unavailable" };
    }
    if (latest.current === job) {
      show({ target, state: next });
    }
  };

  const cancel = () => {
    const job = latest.current;
    // Cancel from the same press is valid before the opening state renders.
    // A callback from an older chooser cannot dismiss a later answer.
    if (!job || current.current !== target || (job !== display && !(job.pending && job.pending.from === display))) {
      return;
    }
    // Only Kit knows whether a delivery has already happened. Keep its
    // answer even on abort. A lookup alone cannot have launched an app.
    if (job.state.kind === "opening") {
      job.pending?.controller.abort();
      return;
    }
    show(undefined);
  };

  return {
    canOpen: !!target && state?.kind !== "opening" && state?.kind !== "listing"
      && state?.kind !== "noAnswer" && state?.kind !== "apps" && state?.kind !== "needsChoice",
    state,
    open: () => request("open"),
    listApps: () => request("list"),
    openWith: appId => request({ appId }),
    cancel,
  };
});
