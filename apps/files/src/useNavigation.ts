import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller, log, presentedIn } from "@rouge-kit/react";
import { childPath, parentPlace } from "./accountPlaces.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderIndex, searchMatch } from "./folderRows.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { WindowStateController } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

interface Visit {
  readonly path: string;
  readonly selected: readonly string[];
  readonly search: string;
  readonly kinds?: readonly (FolderEntry["kind"] | undefined)[];
}

// History holds just the choices, never all the rows of a visited folder.
function remember(keys: readonly string[], listing: FolderSnapshot | undefined) {
  if (!keys.length || !listing || listing.error) {
    return;
  }
  const rows = folderIndex(listing);
  return keys.map(key => rows.get(key)?.kind);
}

function matching(visit: Visit, listing: FolderSnapshot) {
  const { kinds } = visit;
  if (!kinds || listing.error) {
    return [];
  }
  const rows = folderIndex(listing);
  return visit.selected.filter((name, i) => {
    const kind = kinds[i];
    return kind && kind !== "other" && kind === rows.get(name)?.kind;
  });
}

interface Reveal {
  readonly isNew: boolean;
  readonly windowId: string;
  readonly signal: AbortSignal;
  readonly select: () => boolean;
  readonly onPresented: (state?: WindowState) => void;
}

export type VisitHandler = (go: (path: string, reveal?: Reveal) => void) => void;

export interface NavigationController {
  readonly contentKey?: string;
  readonly search: string;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly hasParent: boolean;
  readonly go: (path: string, selected?: readonly string[]) => void;
  readonly select: (keys: readonly string[]) => void;
  readonly openFolder: (key: string, shown: FolderSnapshot | undefined) => void;
  readonly step: (by: -1 | 1) => void;
  readonly parent: () => void;
  readonly recordEdit: (old: FolderEntry | undefined, next: string) => void;
  readonly setSearch: (value: string) => void;
}

// Only the current path and selection go to the window or dialog. A
// mounted view owns its history and search. Neither includes a Save name.
export const useNavigation = controller(function useNavigation(
  view: WindowStateController, onVisit?: VisitHandler, onSearch?: () => void,
  /** The account's own window, which has Home above Files. */
  hasHome = false,
): NavigationController {
  const { state, update } = view;
  const { path, selected } = state;
  const cache = useContext(FolderCacheContext);
  const [search, setSearch] = useState("");
  const [revision, setRevision] = useState(0);
  const [back, setBack] = useState<Visit[]>([]);
  const [forward, setForward] = useState<Visit[]>([]);
  const visit = useMemo(() => ({ path: state.path, selected: state.selected, search }), [state, search]);
  // A callback may outlive the selection or dialog draft it was given.
  const visible = useRef<Visit | undefined>(undefined);
  useLayoutEffect(() => {
    visible.current = visit;
    return () => { visible.current = undefined; };
  }, [visit]);

  // The source can change before React commits its next render. Check
  // the same snapshot the dialog accepts before touching local history.
  const isCurrent = () => visible.current === visit && view.get() === state;

  // Dialogs reconcile their own requests. In a browser, compare only
  // completed listings from the existing folder subscription.
  const browser = view.retainSelection && cache;
  const listing = browser?.get(path);
  const displayed = listing ?? browser?.get(path, true);
  const choice = useRef<Visit | undefined>(undefined);
  const waiting = useRef<Visit | undefined>(undefined);
  useLayoutEffect(() => {
    if (!listing || !isCurrent()) {
      return;
    }
    const target = waiting.current;
    waiting.current = undefined;
    if (target && target.path === path && !selected.length) {
      const keys = matching(target, listing);
      if (keys.length) {
        // The path is already saved. Failure to add a highlight must not
        // tear down that visit or replay the choice on a later refresh.
        try {
          update({ selected: keys });
        } catch {
          log("[Files] Unable to save a returning selection");
          return;
        }
        choice.current = { ...target, selected: keys, kinds: remember(keys, listing) };
      }
      return;
    }

    const previous = choice.current;
    if (previous && previous.path === path && previous.selected.length === selected.length
      && selected.every((key, i) => key === previous.selected[i])) {
      const kept = matching(previous, listing);
      if (kept.length !== selected.length) {
        view.retainSelection?.(state, new Set(kept));
      }
    } else {
      choice.current = { ...visit, kinds: remember(selected, listing) };
    }
  }, [visit, listing, revision]);

  const leaving = (): Visit => waiting.current ?? { ...visit, kinds: choice.current?.kinds };
  const rememberVisit = (from: Visit) => {
    waiting.current = undefined;
    choice.current = undefined;
    setSearch("");
    setBack([...back, from]);
    setForward([]);
  };
  const enter = (target: string, selection: readonly string[], from = leaving()) => {
    update({ path: target, selected: selection });
    rememberVisit(from);
  };
  const go = (target: string, selection: readonly string[] = []) => {
    if (isCurrent() && target !== path) enter(target, selection);
  };

  // Table's Open can select a row and open it before React renders again.
  // Only this render's row handlers share the exact state that selection wrote.
  let justSelected: WindowState | undefined;
  const select = (keys: readonly string[]) => {
    if (!isCurrent()) return;
    update({ selected: keys });
    waiting.current = undefined;
    if (browser) {
      choice.current = { ...visit, selected: keys, kinds: remember(keys, displayed) };
    }
    justSelected = keys.length === 1 ? view.get() : undefined;
  };
  const openFolder = (key: string, shown: FolderSnapshot | undefined) => {
    // The table can keep its last rows while the parent is being replaced.
    if (visible.current !== visit || !shown || shown.error || (cache && cache.get(path) !== shown)) return;
    const current = view.get();
    const target = childPath(path, key);
    if (current === state) {
      enter(target, []);
    } else if (current && current === justSelected && current.path === path
      && current.selected.length === 1 && current.selected[0] === key) {
      enter(target, [], { ...visit, selected: current.selected, kinds: choice.current?.kinds });
    }
  };

  // A new content key asks Table to reveal even an already selected
  // row that has since scrolled offscreen. Its layout runs before ours.
  const layout = useRef<Reveal | undefined>(undefined);
  useLayoutEffect(() => {
    const request = layout.current;
    layout.current = undefined;
    if (!request) return;
    if (!isCurrent() || search || !listing || selected.length !== 1 || !folderIndex(listing).has(selected[0])) {
      request.onPresented();
      return;
    }
    // Only this browser's frame can confirm the reveal. A covered window
    // may never draw before the request ends or the person navigates away.
    void presentedIn(request.windowId, { signal: request.signal }).then(({ isShown }) => {
      request.onPresented(isShown ? state : undefined);
    });
  }, [revision]);

  // A desktop request applies once to the committed visit. A later
  // selection, search or visit invalidates a callback held by the caller.
  const delivered = useRef<typeof onVisit>(undefined);
  useLayoutEffect(() => {
    if (!onVisit || delivered.current === onVisit) {
      return;
    }
    delivered.current = onVisit;
    let active = true;
    onVisit((target, reveal) => {
      if (!active) return;
      active = false;
      if (!reveal) return go(target);
      if (!isCurrent()) return reveal.onPresented();
      const from = leaving();
      if (!reveal.select()) return;
      if (!reveal.isNew) rememberVisit(from);
      layout.current = reveal;
      setRevision(value => value + 1);
    });
    return () => { active = false; };
  }, [onVisit, visit]);

  const step = (by: -1 | 1) => {
    const target = (by === -1 ? back : forward).at(-1);
    if (isCurrent() && target) {
      const from = leaving();
      // Change paths immediately. A cold return can restore highlights
      // only until the next search, selection or visit.
      const fresh = browser && target.selected.length ? browser.get(target.path) : undefined;
      const keys = fresh ? matching(target, fresh) : browser ? [] : target.selected;
      update({ path: target.path, selected: keys });
      waiting.current = browser && target.selected.length && !fresh ? target : undefined;
      // Another refresh can finish before this visit's first render.
      choice.current = fresh ? { ...target, selected: keys, kinds: remember(keys, fresh) } : undefined;
      setSearch(target.search);
      setBack(by === -1 ? back.slice(0, -1) : [...back, from]);
      setForward(by === -1 ? [...forward, from] : forward.slice(0, -1));
    }
  };

  return {
    contentKey: revision ? `/${revision}/${path}` : path,
    search,
    canGoBack: back.length > 0,
    canGoForward: forward.length > 0,
    hasParent: !!parentPlace(path, hasHome),
    go,
    select,
    openFolder,
    step,
    parent: () => {
      const place = parentPlace(path, hasHome);
      if (place) go(place.path, [place.name]);
    },
    recordEdit(old, next) {
      if (!isCurrent()) return;
      // The operation already saved the selection. A normal search
      // change would erase it just as the new row becomes visible.
      const reveal = (query: string) => query && !searchMatch(query)(next) ? "" : query;
      waiting.current = undefined;
      setSearch(reveal(search));
      if (!old) return;

      const before = path ? `${path}/${old.name}` : old.name;
      const after = path ? `${path}/${next}` : next;
      const follow = (visits: Visit[]) => visits.map(item => {
        if (old.kind === "directory" && (item.path === before || item.path.startsWith(`${before}/`))) {
          return { ...item, path: after + item.path.slice(before.length) };
        }
        if (item.path !== path) return item;
        const index = item.selected.indexOf(old.name);
        if (index < 0 || (browser && item.kinds?.[index] !== old.kind)) return item;
        // A former sibling could have occupied the now available name.
        // Retain the renamed entry's kind and only one highlight.
        const sibling = item.selected.indexOf(next);
        const keys = item.selected.with(index, next);
        return {
          ...item, search: reveal(item.search),
          selected: sibling < 0 ? keys : keys.toSpliced(sibling, 1),
          kinds: sibling < 0 ? item.kinds : item.kinds?.toSpliced(sibling, 1),
        };
      });
      setBack(follow);
      setForward(follow);
    },
    setSearch(value) {
      if (!isCurrent()) {
        return;
      }
      onSearch?.();
      if (selected.length) {
        update({ selected: [] });
      } else {
        view.cancelRestore?.();
      }
      waiting.current = undefined;
      setSearch(value);
    },
  };
});
