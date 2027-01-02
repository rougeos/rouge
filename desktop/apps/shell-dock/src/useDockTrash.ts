// The Trash in the dock (T2884): its controller. Files says how it is over the dock's own service
// (foldersService.ts): empty or full with a count, never a name nor where a file came from. What it said
// last is kept, and drawn while it says nothing. Until it has reported once on the account there is none.
// Opening and emptying are actions of Files, asked with the press: Files asks before it empties.
import { useSyncExternalStore } from "react";
import { askApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { leaveDock } from "@rouge-kit/shell-feed";
import { TRASH_REPORTER } from "./foldersService.ts";
import { subscribeTrashReport, trashReport } from "./trashReports.ts";
import { useDockSettings } from "./useDockSettings.ts";

//
// Types.
//

export interface DockTrash {
  readonly isFull: boolean;
  /** How many items are in it, where that is told. */
  readonly count: number | undefined;
  /** A file is held over it. */
  readonly isTarget: boolean;
  /** Files does not say how it is now: `isFull` is as last known. */
  readonly isUnknown?: boolean;
}

export interface DockTrashController {
  /** Undefined while there is none to show. */
  readonly trash: DockTrash | undefined;
  readonly onOpenTrash: () => void;
  /** Files asks before it empties it. */
  readonly onEmptyTrash: () => void;
}

//
// Controller.
//

export const useDockTrash = controller(function useDockTrash(): DockTrashController {
  const { keptTrash } = useDockSettings();
  const report = useSyncExternalStore(subscribeTrashReport, trashReport);
  const known = report?.state === "empty" || report?.state === "full" ? report : undefined;

  // First in the press's handler: the press goes with it.
  const ask = (action: "open-trash" | "empty-trash") => {
    void askApp(TRASH_REPORTER, action)
      .then(result => {
        if (result.kind !== "activated" && result.kind !== "started") {
          log(`[dock] Files was not asked for ${action}: ${result.kind}`);
        }
      })
      .catch((error: Error) => log(`[dock] Files was not asked for ${action}: ${error.name}`));
    leaveDock();
  };

  return {
    trash: keptTrash === undefined && report === undefined ? undefined : {
      isFull: known ? known.state === "full" : keptTrash?.state === "full",
      count: known?.state === "full" ? known.count : undefined,
      isTarget: false,
      isUnknown: known === undefined,
    },
    onOpenTrash: () => ask("open-trash"),
    onEmptyTrash: () => ask("empty-trash"),
  };
});
