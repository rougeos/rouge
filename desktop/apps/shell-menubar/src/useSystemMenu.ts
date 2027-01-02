// What the system menu needs to draw its rows, and what a chosen row does (T2200).
//
// A row is offered only where it works: Settings where the system has the app, Lock Screen where the
// compositor takes the order, and Restart, Shut Down and Sign Out where it takes the order to close the
// windows first. About This Computer has no window yet.
//
// The work under way is followed only while the menu is open: while it is watched the login service's
// list is read every second (T3046). It is also read once at the start (T3192). An opening draws the
// last reading at once and then the fresh one: to wait for that took longer than the key can on a busy
// machine. Its "…" may so be the last reading's for a moment; what is asked before an end does not
// come from here (useSessionEnd.ts).
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { useHasSettings } from "@rouge-kit/shell-controls/useHasSettings";
import { askForLock, watchCanLock, watchEnding } from "@rouge-kit/shell-feed";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import { accounts, loginSession, useSystemValue, type SessionWork, type SystemValue } from "@rouge-kit/system";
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
  /** The rows say what they will do: the menu is drawn then. */
  readonly isReady: boolean;
  /** Told as the menu opens and closes. */
  readonly follow: (isOpen: boolean) => void;
}

//
// Constants.
//

const SETTINGS = "com.rougeos.Settings";
/** A list that was never read holds the menu back no longer than this, Menu's own limit (`isReady`). At
 *  the key the compositor waits 250 ms for the menu (menu_key.rs, PATIENCE): one asked for later is
 *  refused, and the key has done nothing (T3191). */
const WORK_WAIT_MS = 100;
/** The reading at the start is given up after this: a login service that only fails is not asked every
 *  second for the whole session. */
const FIRST_READING_MS = 30_000;

//
// Functions.
//

/** Opens Settings, or brings its window forward. Called first thing in the press's handler: the window
 *  comes in front for that press. The dock says it where Settings is not started (`noteStart`). */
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
  const [isOpen, setIsOpen] = useState(false);
  const [lastWork, setLastWork] = useState<SystemValue<SessionWork>>();
  const [isStarting, setIsStarting] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsStarting(false), FIRST_READING_MS);
    return () => clearTimeout(timer);
  }, []);
  const work = useSystemValue(isOpen || (isStarting && !lastWork) ? loginSession.unfinishedWork : undefined);
  useEffect(() => {
    if (work.kind !== "unknown") setLastWork(work);
  }, [work]);
  const told = work.kind === "unknown" ? lastWork : work;
  // Keeps the session helper running, which reads nothing for this: one started as the menu opens
  // answers too late for the key (T3191).
  useSystemValue(loginSession.sleep);
  const [isLate, setIsLate] = useState(false);
  useEffect(() => {
    if (!isOpen) return;
    const timer = setTimeout(() => setIsLate(true), WORK_WAIT_MS);
    return () => {
      clearTimeout(timer);
      setIsLate(false);
    };
  }, [isOpen]);
  const isBusy = told?.kind === "value" && (told.value.apps.length > 0 || told.value.hasOthers);
  const hasSettings = useHasSettings();
  const ends: readonly SessionEnd[] = ["restart", "shutDown", "signOut"];

  return {
    personName: own?.displayName ?? own?.signInName ?? process.env.USER ?? "",
    offered: [...(hasSettings ? (["settings"] as const) : []), "sleep", ...(canLock ? (["lock"] as const) : []), ...(canEnd ? ends : [])],
    asked: isBusy ? ends : [],
    isReady: told !== undefined || isLate,
    follow: setIsOpen,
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
