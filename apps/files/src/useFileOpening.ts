import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { appsForFile, openFile, openFileWith, saveDefaultApp, type OpenResult } from "@rouge-kit/apps";
import type { OpenWithOutcome } from "@rouge-kit/open-with";
import { controller } from "@rouge-kit/react";
import { byteLabel } from "./byteNames.ts";
import { isLookOnly } from "./accountPlaces.ts";
import { filePath } from "./filePath.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { useOpenRow, type OpenFolder } from "./useOpenRow.ts";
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
  | { readonly kind: "files"; readonly total: number; readonly failures: readonly OpenFailure[] }
  /** Open With: what was to be kept as the default was not, or not as far as Files can tell. */
  | { readonly kind: "notKept" }
  /** Open With asks about files of one kind only. `isAsked`: the person chose Open With… itself. */
  | { readonly kind: "severalKinds"; readonly isAsked?: boolean };

/** What the desktop's Open With is to ask about. */
export interface OpenQuestion {
  /** Another for each question: the dialog asks about the paths it came with. */
  readonly id: number;
  readonly paths: readonly Buffer[];
  /** The person asked, and no Open is waiting for the answer. */
  readonly isAsked?: boolean;
}

export interface FileOpeningController {
  /** Files on this disk can be opened. Folders do not depend on it. */
  readonly hasFileOpening: boolean;
  /** The selected files, more than one, can be opened together. */
  readonly canOpenSelection: boolean;
  /** What to tell the person about the last Open. */
  readonly problem: OpenProblem | undefined;
  /** Set while no app is used without asking: draw Open With for these. */
  readonly question: OpenQuestion | undefined;
  /** The person chose an app there and the files are on their way. */
  readonly isOpening: boolean;
  readonly chosen: () => void;
  readonly done: (outcome: OpenWithOutcome) => void;
  /** One file: `keys` is its row, which is selected. */
  readonly open: (keys: readonly string[], folder?: OpenFolder) => void;
  readonly openSelection: () => void;
  /** The person asks which app is to open these files of the folder shown. */
  readonly openWith: (items: readonly FolderEntry[]) => void;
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

// What an Open With came to. Opening and keeping the choice are told apart: a file that opened is
// not told as failed, and a file that did not is told for that first.
function outcomeProblem({ paths, isAsked }: OpenQuestion, outcome: OpenWithOutcome): OpenProblem | undefined {
  const name = shownName(paths[0]);
  switch (outcome.kind) {
    case "canceled": return;
    case "severalKinds": return { kind: "severalKinds", isAsked };
    case "noApp": return { kind: "file", name, failure: { kind: "noApp", fileKind: outcome.fileKind, reason: "noDefault" } };
    case "unopenable": return { kind: "file", name, failure: outcome.result };
    case "answered": {
      const failed = outcome.opened.flatMap((result, i) => (
        result.kind === "delivered" || result.kind === "canceled" ? [] : [{ path: paths[i], failure: result }]
      ));
      if (failed.length === 1) { return { kind: "file", name: shownName(failed[0].path), failure: failed[0].failure }; }
      if (failed.length) { return { kind: "files", total: paths.length, failures: failed.map(({ failure }) => failure) }; }
      const { kept } = outcome;
      // Saved is saved: that other defaults changed with it is nothing the person can act on.
      return kept && kept.kind !== "saved" ? { kind: "notKept" } : undefined;
    }
  }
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
  const [question, setQuestion] = useState<OpenQuestion>();
  const [openingID, setOpeningID] = useState<number>();
  const asked = useRef(0);
  const ask = (paths: readonly Buffer[], isAsked?: boolean) => setQuestion({ id: ++asked.current, paths, isAsked });

  // The answer is taken as it comes from Kit. A new listing or another selection
  // retires the row's own state, and the message must outlast both.
  const apps = useMemo((): Apps => ({
    appsForFile, openFileWith, saveDefaultApp,
    openFile: async (path, options) => {
      const tell = (failure: OpenFailure) => {
        if (closed?.aborted) { return; }
        // No app is used without asking: the desktop's Open With asks, in this window.
        if (failure.kind === "needsChoice") { ask([Buffer.from(path)]); }
        else { setProblem({ kind: "file", name: shownName(Buffer.from(path)), failure }); }
      };
      try {
        const result = await openFile(path, options);
        if (result.kind !== "delivered" && result.kind !== "canceled") { tell(result); }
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

  // One answer is told once, whatever the selection does after it.
  const told = useRef<typeof group.state>(undefined);
  useLayoutEffect(() => {
    const state = group.state;
    if (told.current === state) {
      return;
    }
    told.current = state;
    if (state?.kind === "unavailable") {
      setProblem({ kind: "files", total: items.length, failures: items.map(() => ({ kind: "unavailable" })) });
    } else if (state?.kind === "answers") {
      const failures = state.answers.flatMap(({ result }) => (
        result.kind === "delivered" || result.kind === "canceled" ? [] : [result]
      ));
      const [first] = state.answers;
      if (failures.length && failures.every(failure => failure.kind === "needsChoice")) {
        // The others went. Ask once about those left, by the paths they were sent as.
        ask(state.answers.flatMap(({ item, result }) => (
          result.kind === "needsChoice" ? [filePath(home!, view.state.path, item.name)] : []
        )));
      } else if (failures.length === 1) {
        const failed = state.answers.find(answer => answer.result === failures[0]) ?? first;
        setProblem({ kind: "file", name: failed.item.label ?? failed.item.name, failure: failures[0] });
      } else if (failures.length) {
        setProblem({ kind: "files", total: state.answers.length, failures });
      }
    }
  }, [group.state, items, view.state.path, home]);

  // The row holds an unanswered or unchosen Open. The person may ask again.
  const release = () => {
    const held = row.opening.state?.kind;
    if (held !== undefined && held !== "opening" && held !== "listing") { row.opening.cancel(); }
  };

  return {
    question,
    isOpening: openingID !== undefined,
    chosen: () => setOpeningID(question?.id),
    // The dialog of an earlier question may still end after a newer one is up.
    done: outcome => {
      if (closed?.aborted || !question) { return; }
      setQuestion(current => current?.id === question.id ? undefined : current);
      setOpeningID(current => current === question.id ? undefined : current);
      const next = outcomeProblem(question, outcome);
      if (next) { setProblem(next); }
      release();
    },
    hasFileOpening: home !== undefined && !isLookOnly(view.state.path),
    canOpenSelection: group.canOpen,
    problem,
    open: row.invoke,
    openSelection: () => { void group.open(); },
    openWith: items => {
      if (closed?.aborted || home === undefined || isLookOnly(view.state.path)) { return; }
      setProblem(undefined);
      ask(items.map(item => filePath(home, view.state.path, item.name)), true);
    },
    dismiss: () => {
      setProblem(undefined);
      release();
    },
  };
});
