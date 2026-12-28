// What the system menu needs to draw its rows, and what a chosen row does (T2200).
//
// A row is offered only where it works: Lock Screen where the compositor takes the order, and
// Restart, Shut Down and Sign Out where it takes the order to close the windows first. About This
// Computer and Settings have no window yet.
import { controller } from "@rouge-kit/react";
import { askForLock, watchCanLock, watchEnding } from "@rouge-kit/shell-feed";
import { accounts, loginSession, useSystemValue } from "@rouge-kit/system";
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
  const ends: readonly SessionEnd[] = ["restart", "shutDown", "signOut"];

  return {
    personName: own?.displayName ?? own?.signInName ?? process.env.USER ?? "",
    offered: ["sleep", ...(canLock ? (["lock"] as const) : []), ...(canEnd ? ends : [])],
    asked: isBusy ? ends : [],
    choose: (row) => {
      if (row === "lock") {
        askForLock();
      } else if (row === "sleep") {
        sessionEnd().sleep();
      } else if (row === "restart" || row === "shutDown" || row === "signOut") {
        sessionEnd().choose(row);
      }
    },
  };
});
