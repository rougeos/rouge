// The question before a session ends or the computer sleeps, what the end waits for, and the cover
// once it has begun (T2200, T933). What happens is in sessionEnd.ts; here it gets the system it
// stands on, and the apps their names and icons. Every name and text here is another's words: plain
// text, and in no log.
import { useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { appReopening, current, LEAVE_COVER_MS, loginSession, prepareLeave, useSystemValue, watch, type AppIconFile, type ReopenSettings, type SystemValue } from "@rouge-kit/system";
import { useInstalledNames } from "@rouge-kit/shell-app-states/names";
import { orderEnd, sayLeaves, sayReopenAfterEnd, watchEndRefused, watchEnding, watchLeave, watchLocked } from "@rouge-kit/shell-feed";
import { createSessionEnd, type SessionEnd, type SessionEndStore } from "./sessionEnd.ts";
import { sleepComputer } from "./sleepComputer.ts";

//
// Types.
//

/** An app of this person that has work under way, or that has to be waited for. */
export interface UnfinishedWork {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  /** What it says it is doing. */
  readonly summaries: readonly string[];
  /** It has stopped answering, so it cannot hold the session. */
  readonly isNotResponding?: boolean;
}

export type SessionQuestion =
  | { readonly kind: "unfinished"; readonly end: SessionEnd; readonly apps: readonly UnfinishedWork[]; readonly hasOthers: boolean }
  | { readonly kind: "signedIn"; readonly end: SessionEnd; readonly people: readonly string[]; readonly more: number }
  | { readonly kind: "held"; readonly end: SessionEnd; readonly lines: readonly { readonly who: string; readonly why: string }[] }
  /** `hasClosed`: windows were asked to close before it came to nothing. */
  | { readonly kind: "failed"; readonly end: SessionEnd; readonly hasClosed: boolean }
  /** The end was waited for too long, for this app. */
  | { readonly kind: "gaveUp"; readonly end: SessionEnd; readonly appName: string }
  | { readonly kind: "sleepRefused"; readonly apps: readonly string[] };

export interface SessionWaiting {
  readonly end: SessionEnd;
  /** The app waited for; empty for a program that is no app. */
  readonly appName: string;
}

export interface SessionEndController {
  /** The question on the screen, if one is. */
  readonly question: SessionQuestion | undefined;
  /** What an end that was chosen waits for. */
  readonly waiting: SessionWaiting | undefined;
  /** The end that has begun: the screen is covered. */
  readonly begun: SessionEnd | undefined;
  /** The box "Open Them Again When You Sign In" of the question; undefined where it has none: the
   *  question is no question about unfinished work, or the person's setting is off (T1806). */
  readonly reopening: { readonly isTicked: boolean; readonly onChange: (isTicked: boolean) => void } | undefined;
  /** The question's default button: wait, or try again. */
  readonly confirm: () => void;
  readonly cancel: () => void;
  /** Ends now, whatever is unfinished. */
  readonly endAnyway: () => void;
}

//
// Functions.
//

/** The setting as last read: on, where nothing is set and where it is not known. */
function isReopeningOn(setting: SystemValue<ReopenSettings>): boolean {
  return setting.kind !== "value" || setting.value.isReopeningApps !== false;
}

//
// The one end of the process.
//

let store: SessionEndStore | undefined;

/** Made at its first use, so that a preview that stands in for the controllers reads nothing. */
export function sessionEnd(): SessionEndStore {
  store ??= createSessionEnd({
    prepare: (end) => prepareLeave(end),
    watchWork: (listener) => {
      const source = loginSession.unfinishedWork;
      const report = () => {
        const read = current(source);
        listener(read.kind === "value" ? read.value : read.kind === "noService" ? { apps: [], hasOthers: false } : undefined);
      };
      const stop = watch(source, report);
      report();
      return stop;
    },
    order: orderEnd,
    watchEnding: (listener) => watchEnding(listener).stop,
    watchRefused: watchEndRefused,
    watchLocked: (listener) => watchLocked(listener).stop,
    watchLeave,
    sayLeaves,
    sleep: sleepComputer,
    isReopeningOn: () => isReopeningOn(current(appReopening.settings)),
    sayReopens: sayReopenAfterEnd,
    coverMs: LEAVE_COVER_MS,
  });
  return store;
}

//
// Controller.
//

export const useSessionEnd = controller(function useSessionEnd(): SessionEndController {
  const { subscribe, state, confirm, cancel, endAnyway, setReopening } = sessionEnd();
  const { question, waiting, begun, isUnticked } = useSyncExternalStore(subscribe, state);
  const reopenSetting = useSystemValue(appReopening.settings);
  const installed = useInstalledNames();
  const nameOf = (app: string) => (installed.kind === "value" ? installed.value.names.get(app) : undefined) ?? app;

  let shown: SessionQuestion | undefined;
  if (question?.kind === "unfinished") {
    const apps = question.work.apps.map(({ app, summaries }) => ({
      id: app,
      name: nameOf(app),
      icon: installed.kind === "value" ? installed.value.icons.get(app) : undefined,
      summaries,
    }));
    shown = { kind: "unfinished", end: question.end, apps, hasOthers: question.work.hasOthers };
  } else if (question?.kind === "gaveUp") {
    shown = { kind: "gaveUp", end: question.end, appName: nameOf(question.app) };
  } else if (question?.kind === "sleepRefused") {
    shown = { kind: "sleepRefused", apps: question.apps.map(nameOf) };
  } else {
    shown = question;
  }

  return {
    question: shown,
    waiting: waiting && { end: waiting.end, appName: waiting.app === undefined ? "" : nameOf(waiting.app) },
    begun,
    reopening: question?.kind === "unfinished" && isReopeningOn(reopenSetting) ? { isTicked: !isUnticked, onChange: setReopening } : undefined,
    confirm,
    cancel,
    endAnyway,
  };
});
