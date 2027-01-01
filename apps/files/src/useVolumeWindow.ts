import { useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { WindowStateController } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

// A disk visit belongs to one opening. Never persist its relative paths,
// selections or sort changes as if they were locations in the Files folder.
export const useVolumeWindow = controller(function useVolumeWindow(
  home: WindowStateController, initialPath: string | undefined,
): WindowStateController {
  const [state, setState] = useState<WindowState>(() => ({
    path: initialPath ?? "", selected: [], direction: home.state.direction,
  }));
  const current = useRef<WindowState | undefined>(state);
  useLayoutEffect(() => {
    current.current = state;
    return () => { current.current = undefined; };
  }, [state]);
  if (initialPath === undefined) return home;

  function update(change: Partial<WindowState>) {
    if (!current.current) return;
    current.current = { ...current.current, ...change };
    setState(current.current);
  }

  return {
    state,
    get: () => current.current,
    retainSelection: (shown, names) => {
      if (current.current === shown) update({ selected: shown.selected.filter(key => names.has(key)) });
    },
    update,
  };
});
