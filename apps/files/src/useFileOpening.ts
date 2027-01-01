import { useContext, useLayoutEffect, useMemo, useState } from "react";
import { appsForFile, openFile, openFileWith, saveDefaultApp, type OpenResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { byteLabel } from "./byteNames.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { useOpenRow } from "./useOpenRow.ts";
import { useOpenSelection } from "./useOpenSelection.ts";
import type { Apps } from "./useOpenItem.ts";
import { FilesWindowContext, type WindowStateController } from "./useWindowState.ts";

//
// Types.
//

/** What an app can be told of one file that it was not handed. */
export type OpenFailure = Exclude<OpenResult, { readonly kind: "delivered" | "canceled" }> | { readonly kind: "unavailable" };

export type OpenProblem =
  | { readonly kind: "file"; readonly name: string; readonly failure: OpenFailure }
  | { readonly kind: "files"; readonly total: number; readonly failures: readonly OpenFailure[] };

export interface FileOpeningController {
  /** Files on this disk can be opened. Folders do not depend on it. */
  readonly hasFileOpening: boolean;
  /** The selected files, more than one, can be opened together. */
  readonly canOpenSelection: boolean;
  /** What to tell the person about the last Open. */
  readonly problem: OpenProblem | undefined;
  /** One file: `keys` is its row, which is selected. */
  readonly open: (keys: readonly string[]) => void;
  readonly openSelection: () => void;
  readonly dismiss: () => void;
}

//
// Controller.
//

// A name that is not text is shown with its bytes escaped, as in the listing.
function shownName(path: Buffer) {
  const bytes = path.subarray(path.lastIndexOf(47) + 1);
  const text = bytes.toString();
  return Buffer.from(text).equals(bytes) ? text : byteLabel(bytes);
}

// Opening a document from the browser: one file by useOpenRow, several by useOpenSelection.
export const useFileOpening = controller(function useFileOpening(
  view: WindowStateController, snapshot: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
  selected: readonly string[], go: NavigationController["go"],
): FileOpeningController {
  // A disk that was put in has no path another app could be given: no home, and nothing is offered.
  const source = useContext(FolderCacheContext);
  const home = source && "home" in source ? source.home : undefined;
  const closed = useContext(FilesWindowContext)?.closed;
  const [problem, setProblem] = useState<OpenProblem>();

  // The answer is taken as it comes from Kit. A new listing or another selection
  // retires the row's own state, and the message must outlast both.
  const apps = useMemo((): Apps => ({
    appsForFile, openFileWith, saveDefaultApp,
    openFile: async (path, options) => {
      const tell = (failure: OpenFailure) => {
        // Kit's Open With dialog goes here, for `needsChoice` (T2994). Until then it is told.
        if (!closed?.aborted) setProblem({ kind: "file", name: shownName(Buffer.from(path)), failure });
      };
      try {
        const result = await openFile(path, options);
        if (result.kind !== "delivered" && result.kind !== "canceled") tell(result);
        return result;
      } catch (error) {
        tell({ kind: "unavailable" });
        throw error;
      }
    },
  }), [closed]);

  const row = useOpenRow(home, view, snapshot, byName, go, apps);
  const items = selected.map(key => byName.get(key)).filter(item => item !== undefined);
  const group = useOpenSelection(home, view.state, snapshot, items);

  useLayoutEffect(() => {
    const state = group.state;
    if (state?.kind === "unavailable") {
      setProblem({ kind: "files", total: items.length, failures: items.map(() => ({ kind: "unavailable" })) });
    } else if (state?.kind === "answers") {
      const failures = state.answers.flatMap(({ result }) => (
        result.kind === "delivered" || result.kind === "canceled" ? [] : [result]
      ));
      const [first] = state.answers;
      if (failures.length === 1) {
        const failed = state.answers.find(answer => answer.result === failures[0]) ?? first;
        setProblem({ kind: "file", name: failed.item.label ?? failed.item.name, failure: failures[0] });
      } else if (failures.length) {
        setProblem({ kind: "files", total: state.answers.length, failures });
      }
    }
  }, [group.state]);

  return {
    hasFileOpening: home !== undefined,
    canOpenSelection: group.canOpen,
    problem,
    open: row.invoke,
    openSelection: () => { void group.open(); },
    dismiss: () => {
      setProblem(undefined);
      // The row holds an unanswered or unchosen Open. The person may ask again.
      const held = row.opening.state?.kind;
      if (held !== undefined && held !== "opening" && held !== "listing") row.opening.cancel();
    },
  };
});
