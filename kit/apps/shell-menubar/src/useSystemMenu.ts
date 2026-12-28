// What the system menu needs to draw its rows, and what a chosen row does (T2200).
//
// A row is offered only where it works: Lock Screen where the compositor takes the order, and
// Restart, Shut Down and Sign Out where it takes the order to close the windows first, and Settings
// where the system has the app. About This Computer has no window yet.
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { askForLock, watchCanLock, watchEnding } from "@rouge-kit/shell-feed";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import { accounts, apps, loginSession, useSystemValue } from "@rouge-kit/system";
import { useEffect, useState } from "react";
import type { SessionEnd } from "./sessionEnd.ts";
import { sessionEnd } from "./useSessionEnd.ts";

//
// Types.
//

export type { SessionEnd };

export type SystemMenuRow = "about" | "settings" | "lock" | "sleep" | SessionEnd;

export interface SystemMenuController {
  /** The person's full name, or their account's name. */
  readonly personName: string;
  /** The rows that can do what they say now; the menu draws no other. */
  readonly offered: readonly SystemMenuRow[];
  /** Which ends would be asked about first: unfinished work, or someone else signed in. */
  readonly asked: readonly SessionEnd[];
  readonly choose: (row: SystemMenuRow) => void;
}

//
// Constants.
//

const SETTINGS = "com.rougeos.Settings";

//
// Functions.
//

/** Opens Settings, or brings its window forward. Called first thing in the press's handler: the window
 *  comes in front for that press. */
function openSettings(): void {
  const asked = startApp(SETTINGS);
  noteStart(SETTINGS, asked);
  asked.then(
    ({ kind }) => {
      if (kind !== "activated" && kind !== "started") {
        log(`[system menu] Settings was not opened: ${kind}`);
      }
    },
    (e: unknown) => log(`[system menu] Settings could not be asked to open: ${String(e)}`),
  );
}

//
// Controller.
//

export const useSystemMenu = controller(function useSystemMenu(): SystemMenuController {
  const [canLock, setCanLock] = useState(false);
  useEffect(() => {
    const { now, stop } = watchCanLock(setCanLock);
    setCanLock(now === true);
    return stop;
  }, []);
  const [canEnd, setCanEnd] = useState(false);
  useEffect(() => {
    const { now, stop } = watchEnding((ending) => setCanEnd(ending.canEnd));
    setCanEnd(now.canEnd);
    return stop;
  }, []);
  const accountList = useSystemValue(accounts.list);
  const own = accountList.kind === "value" ? accountList.value.own : undefined;
  const work = useSystemValue(loginSession.unfinishedWork);
  const isBusy = work.kind === "value" && (work.value.apps.length > 0 || work.value.hasOthers);
  const installed = useSystemValue(apps.names);
  // The system's own: an app that a person installed under its id is never taken for it.
  const hasSettings = installed.kind === "value" && installed.value.apps.get(SETTINGS)?.isSystem === true;
  const ends: readonly SessionEnd[] = ["restart", "shutDown", "signOut"];

  return {
    personName: own?.displayName ?? own?.signInName ?? process.env.USER ?? "",
    offered: [...(hasSettings ? (["settings"] as const) : []), "sleep", ...(canLock ? (["lock"] as const) : []), ...(canEnd ? ends : [])],
    asked: isBusy ? ends : [],
    choose: (row) => {
      if (row === "settings") {
        openSettings();
      } else if (row === "lock") {
        askForLock();
      } else if (row === "sleep") {
        sessionEnd().sleep();
      } else if (row === "restart" || row === "shutDown" || row === "signOut") {
        sessionEnd().choose(row);
      }
    },
  };
});
