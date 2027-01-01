// The controller of the message on a window that does not answer (kit/docs/app-structure.md): one flow
// for the process (stuckFlow.ts), over how each app is, the compositor's feed and the other questions
// that it waits for. The app is named as in the bar: by what is installed; a program that is no app, by
// what it says of itself, held to a length.
import { useSyncExternalStore } from "react";
import { t } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { endApp, watchAppStates, type AppState } from "@rouge-kit/shell-app-states/watch";
import { sayOfQuestion, watchQuestionFeed } from "@rouge-kit/shell-feed";
import { apps, forceQuit as endStart, foreignName, useSystemValue } from "@rouge-kit/system";
import { asker } from "@rouge-kit/open-with/plain-text";
import { stuckFlow, type StuckFlow } from "./stuckFlow.ts";
import { diskQuestionStands, watchDiskQuestion } from "./useDiskQuestion.ts";
import { linkStands, watchLink } from "./useLinkQuestion.ts";
import { questionStands, watchQuestion } from "./useQuestion.ts";
import { startFailStands, watchStartFail } from "./useStartFailQuestion.ts";
import { watchWebLinkQuestion, webLinkQuestionStands } from "./useWebLinkQuestion.ts";

//
// Types.
//

export interface StuckQuestion {
  /** What the compositor knows this message by: another for each. */
  readonly number: string;
  readonly appName: string;
  readonly isAsked: boolean;
}

export interface StuckQuestionController {
  /** The message; undefined while there is none to be seen. */
  readonly question: StuckQuestion | undefined;
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  readonly wait: (input: InputBegan | undefined) => void;
  readonly forceQuit: (input: InputBegan | undefined) => void;
}

//
// The flow, one for the process.
//

let flow: StuckFlow | undefined;

function theFlow(): StuckFlow {
  return (flow ??= stuckFlow({
    watchApps: (listener) => listener(watchAppStates(({ states }) => listener(states)).now.states),
    watchFeed: watchQuestionFeed,
    say: sayOfQuestion,
    isHeld: () => questionStands() || diskQuestionStands() || webLinkQuestionStands() || linkStands() || startFailStands(),
    watchHeld: (listener) => {
      watchQuestion(listener);
      watchDiskQuestion(listener);
      watchWebLinkQuestion(listener);
      watchLink(listener);
      watchStartFail(listener);
    },
    // One copy where it is told (never the app's others, and what they have not saved), else as the dock.
    end: (app, start) => (start === undefined ? endApp(app) : endStart(start).then((result) => result.kind === "done")),
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    now: Date.now,
    log,
  }));
}

//
// Controller.
//

export const useStuckQuestion = controller(function useStuckQuestion(): StuckQuestionController {
  const { view: now, subscribe, drawn, wait, forceQuit } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);
  const names = installed.kind === "value" ? installed.value.names : undefined;

  // Of an entry of a package the whole package is named: its windows are all one program.
  const nameOf = ({ appId, of, claimed }: AppState): string => {
    const id = of ?? appId;
    if (id !== undefined) {
      return asker(names?.get(id), id).name;
    }
    // (What a program says it is, as in the bar: a claim.)
    const said = claimed?.appId ? names?.get(claimed.appId) || claimed.appId : claimed?.title;
    return foreignName(said) ?? t.string`Window`;
  };
  const question = view ? { number: view.number, appName: nameOf(view.app), isAsked: view.isAsked } : undefined;

  return { question, drawing: view?.drawing, drawn, wait, forceQuit };
});
