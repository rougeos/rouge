import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { WindowStateController } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

interface Visit {
  readonly path: string;
  readonly selected: readonly string[];
  readonly search: string;
}

export interface NavigationController {
  readonly search: string;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly hasParent: boolean;
  readonly go: (path: string, selected?: readonly string[]) => void;
  readonly select: (keys: readonly string[]) => void;
  readonly openFolder: (key: string, shown: FolderSnapshot | undefined) => void;
  readonly step: (by: -1 | 1) => void;
  readonly parent: () => void;
  readonly setSearch: (value: string) => void;
}

// Only the current path and selection go to the window or dialog. A
// mounted view owns its history and search. Neither includes a Save name.
export const useNavigation = controller(function useNavigation(
  view: WindowStateController, onVisit?: (go: (path: string) => void) => void,
): NavigationController {
  const { state, update } = view;
  const { path, selected } = state;
  const cache = useContext(FolderCacheContext);
  const [search, setSearch] = useState("");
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

  const enter = (target: string, selection: readonly string[], from = visit) => {
    update({ path: target, selected: selection });
    setSearch("");
    setBack([...back, from]);
    setForward([]);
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
    justSelected = keys.length === 1 ? view.get() : undefined;
  };
  const openFolder = (key: string, shown: FolderSnapshot | undefined) => {
    // The table can keep its last rows while the parent is being replaced.
    if (visible.current !== visit || !shown || shown.error || (cache && cache.get(path) !== shown)) return;
    const current = view.get();
    const target = path ? `${path}/${key}` : key;
    if (current === state) {
      enter(target, []);
    } else if (current && current === justSelected && current.path === path
      && current.selected.length === 1 && current.selected[0] === key) {
      enter(target, [], { ...visit, selected: current.selected });
    }
  };

  // A desktop request applies once to the committed visit. A later
  // selection, search or visit invalidates a callback held by the caller.
  const delivered = useRef<typeof onVisit>(undefined);
  useLayoutEffect(() => {
    if (!onVisit || delivered.current === onVisit) {
      return;
    }
    delivered.current = onVisit;
    let active = true;
    onVisit(target => {
      if (active) {
        active = false;
        go(target);
      }
    });
    return () => { active = false; };
  }, [onVisit, visit]);

  const step = (by: -1 | 1) => {
    const target = (by === -1 ? back : forward).at(-1);
    if (isCurrent() && target) {
      update({ path: target.path, selected: target.selected });
      setSearch(target.search);
      setBack(by === -1 ? back.slice(0, -1) : [...back, visit]);
      setForward(by === -1 ? [...forward, visit] : forward.slice(0, -1));
    }
  };

  return {
    search,
    canGoBack: back.length > 0,
    canGoForward: forward.length > 0,
    hasParent: path !== "",
    go,
    select,
    openFolder,
    step,
    parent: () => {
      const split = path.lastIndexOf("/");
      go(split < 0 ? "" : path.slice(0, split), [path.slice(split + 1)]);
    },
    setSearch(value) {
      if (!isCurrent()) {
        return;
      }
      if (selected.length) {
        update({ selected: [] });
      } else {
        view.cancelRestore?.();
      }
      setSearch(value);
    },
  };
});
