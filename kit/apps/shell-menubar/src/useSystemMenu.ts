// What the system menu needs to draw its rows, and what a chosen row does (T2200).
//
// A row is offered only where it works: Lock Screen where the compositor takes the order. About This
// Computer and Settings have no window yet, and Restart, Shut Down and Sign Out come with the
// question before a session ends.
import { controller } from "@rouge-kit/react";
import { askForLock, watchCanLock } from "@rouge-kit/shell-feed";
import { useEffect, useState } from "react";
import { sleepComputer } from "./sleepComputer.ts";

//
// Types.
//

export type SessionEnd = "restart" | "shutDown" | "signOut";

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

  return {
    personName: "",
    offered: canLock ? ["sleep", "lock"] : ["sleep"],
    asked: [],
    choose: (row) => {
      if (row === "lock") {
        askForLock();
      } else if (row === "sleep") {
        // A refusal is only in the log until the question's dialog is there.
        void sleepComputer().then((result) => {
          if (result.kind !== "done") {
            console.log(`[system-menu] no sleep: ${result.kind}`);
          }
        });
      }
    },
  };
});
