// Whether the compositor has brought the keyboard to the dock (Control-F3, T2613): the dock's controller of
// that (kit/docs/app-structure.md). The dock gives it back with `leaveDock`, where it opens something.
import { useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { dockKeysNow, watchDockKeys } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface DockKeysController {
  /** How often the key has brought it, while the dock has it; undefined while it has not. */
  readonly times: number | undefined;
}

//
// Controller.
//

export const useDockKeys = controller(function useDockKeys(): DockKeysController {
  return { times: useSyncExternalStore(watchDockKeys, dockKeysNow) };
});
