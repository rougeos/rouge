import { useLayoutEffect, useMemo, useRef, useState } from "react";
import type { linkedFolders } from "@rouge-kit/fs";
import { useLocale } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import { hasNavigationSelection, isFolderChoice, type dialogRequest, type DialogState } from "./dialogRequest.ts";
import type { FolderCache } from "./folderCache.ts";
import { folderRows } from "./folderRows.ts";
import type { NavigationController } from "./useNavigation.ts";

type Request = Pick<ReturnType<typeof dialogRequest>,
  "allowsSeveral" | "openChoice" | "reviewFor" | "get" | "subscribe" | "update" | "confirm">;

export interface DialogLinksController {
  readonly listing: ReturnType<typeof folderRows>;
  // Eligibility lets Open start its checks. Navigation and Save are independent.
  readonly openChoice: ReturnType<Request["openChoice"]>;
  readonly isDisabled: (key: string) => boolean;
  readonly isOpenable: (key: string) => boolean;
  readonly show: (keys: readonly string[]) => void;
  readonly select: (keys: readonly string[]) => void;
  readonly selectAll: () => void;
  readonly focusName: () => void;
  readonly reviewDestination: (() => Promise<void>) | undefined;
  // The presenter checks the original gesture against this window's
  // presentation and focus times before open or confirm (including Replace).
  // A held key cannot become eligible while selection commits.
  readonly open: (keys: readonly string[]) => void;
  readonly confirm: (action?: "replace" | "read") => Promise<"askReplace" | undefined>;
}

// Link targets are hints for navigation only. They never replace names
// in the shared listing, in selection evidence or in an answer.
export const useDialogLinks = controller(function useDialogLinks(
  request: Request, shown: DialogState, navigation: NavigationController, cache: FolderCache, lookup: typeof linkedFolders,
): DialogLinksController {
  const { path, snapshot, visible, selected } = shown;
  const { search, go } = navigation;
  // The names are in the order of the app's language, which can change.
  const { language } = useLocale();
  const rows = useMemo(() => folderRows(visible, shown.direction, search), [visible, shown.direction, search, language]);
  const openChoice = useMemo(() => {
    if (search && selected.some(key => !rows.byName.has(key))) return;
    return request.openChoice(shown);
  }, [request, shown, rows, search]);
  // Table reports in child layout, before our layout effects. The same
  // keys can stay in view across visits. Only the lookup is visit-specific.
  const [keys, show] = useState<readonly string[]>([]);
  const [known, setKnown] = useState<{ snapshot: typeof snapshot; folders: Map<string, string> }>();
  const folders = known?.snapshot === snapshot ? known?.folders : undefined;
  const [opening, setOpening] = useState<{ state: DialogState; target: string }>();
  const current = useRef<typeof open | undefined>(undefined);
  useLayoutEffect(() => {
    current.current = open;
    return () => { current.current = undefined; };
  });
  let justSelected: DialogState | undefined;

  const isDisabled = (key: string) => !rows.byName.has(key)
    || (!!shown.picksFolders && rows.byName.get(key)?.kind === "file")
    || (rows.byName.get(key)?.kind === "symlink" && !folders?.has(key));

  function isOpenable(key: string) {
    const kind = rows.byName.get(key)?.kind;
    return kind === "directory" || (kind === "symlink" && !!folders?.has(key));
  }
  function destination(key: string) {
    if (!isOpenable(key)) return;
    return folders?.get(key) ?? (path ? `${path}/${key}` : key);
  }

  // Retire work on the source notification, even if the same listing
  // comes back before the next render.
  useLayoutEffect(() => {
    if (!snapshot || !visible || request.get() !== shown) return;
    const controller = new AbortController();
    const { signal } = controller;
    const stop = request.subscribe(() => {
      if (request.get()?.snapshot !== snapshot) {
        controller.abort();
        setKnown(undefined);
      }
    });
    const links = keys.filter(key => rows.byName.get(key)?.kind === "symlink");
    async function read() {
      for (let i = 0; i < links.length; i += 256) {
        const batch = links.slice(i, i + 256);
        const answers = await cache.linkedFolders(path, snapshot!, batch, signal, lookup).catch(() => undefined);
        if (signal.aborted) return;
        const state = request.get();
        if (!state || state.snapshot !== snapshot) return;
        setKnown(previous => {
          const next = new Map(previous?.snapshot === snapshot ? previous?.folders : undefined);
          batch.forEach((key, index) => {
            const target = answers?.[index];
            if (target === undefined) next.delete(key);
            else next.set(key, target);
          });
          return { snapshot, folders: next };
        });
        if (batch.some((key, index) => state.selected.includes(key)
          && (answers?.[index] === undefined || (folders?.has(key) && folders.get(key) !== answers[index])))) {
          request.update(state, { selected: [] });
        }
      }
    }
    void read();
    return () => { stop(); controller.abort(); };
  }, [request, path, snapshot, rows, keys, cache, lookup]);

  // Table selects and calls Open in one turn. Run after that selection
  // commits, with its own navigation callback and exact request state.
  useLayoutEffect(() => {
    if (!opening) return;
    if (opening.state !== shown || !snapshot || request.get() !== shown) {
      setOpening(undefined);
      return;
    }
    const key = selected[0];
    const target = destination(key);
    const isLink = rows.byName.get(key)?.kind === "symlink";
    if (target !== opening.target || (!isLink && cache.get(path) !== snapshot)) {
      setOpening(undefined);
      return;
    }
    const controller = new AbortController();
    const { signal } = controller;
    const stop = request.subscribe(() => controller.abort());
    async function navigate(target: string) {
      if (isLink) {
        const answer = await cache.linkedFolders(path, snapshot!, [key], signal, lookup).catch(() => undefined);
        if (signal.aborted || request.get() !== shown) return;
        if (answer?.[0] !== target) {
          setKnown(previous => {
            const next = new Map(previous?.folders);
            next.delete(key);
            return { snapshot, folders: next };
          });
          request.update(shown, { selected: [] });
          return;
        }
      }
      try {
        await cache.prepareForOpen(target);
      } catch {
        return;
      }
      const listing = cache.get(target);
      if (!signal.aborted && request.get() === shown && cache.get(path) === snapshot && listing && !listing.error) go(target);
    }
    void navigate(target).finally(() => {
      if (!signal.aborted) setOpening(undefined);
    });
    return () => { stop(); controller.abort(); };
  }, [opening, shown]);

  function select(keys: readonly string[]) {
    if (current.current !== open || request.get() !== shown || keys.some(isDisabled)) return;
    justSelected = request.update(shown, { selected: keys });
  }
  function active() {
    const state = request.get();
    if (current.current === open && (state === shown || state === justSelected)) return state;
  }
  function focusName() {
    const state = active();
    // Clear a folder selection. Republishing an unchanged file selection
    // would dismiss a disk refusal just because the field gained focus.
    if (state?.name !== undefined && hasNavigationSelection(state)) {
      request.update(state, { name: state.name });
    }
  }
  const review = request.reviewFor(shown);
  const reviewDestination = review && (async () => {
    if (current.current === open) await review();
  });
  function open(keys: readonly string[]) {
    const state = active();
    if (!state || keys.length !== 1 || state.selected.length !== 1 || keys[0] !== state.selected[0]) return;
    const target = destination(keys[0]);
    if (target !== undefined) setOpening({ state, target });
  }
  async function confirm(action?: "replace" | "read") {
    const state = active();
    if (!state || state.selected.some(isDisabled)) return;
    if (state.selected.some(isOpenable) && !isFolderChoice(state)) {
      if (!action) open(state.selected);
      return;
    }
    // Only navigation can wait for the selection to commit.
    if (state === shown) return request.confirm(shown, action);
  }
  // Select All takes only rows the caller can receive, never navigation links.
  const selectAll = () => select(rows.rows
    .filter(row => request.allowsSeveral ? row.kind === (shown.picksFolders ? "directory" : "file") : !isDisabled(row.name))
    .map(row => row.name));
  return {
    listing: rows, openChoice, isDisabled, isOpenable, show, select, selectAll, focusName, reviewDestination, open, confirm,
  };
});
