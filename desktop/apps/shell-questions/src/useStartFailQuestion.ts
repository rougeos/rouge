// The controller of the dialog of an app that did not open (kit/docs/app-structure.md): one flow for
// the process (startFailFlow.ts), over how each app is, the compositor's feed and the other questions
// that it waits for. The app's name and icon are what is installed, never what the app says of itself.
import { useSyncExternalStore } from "react";
import { startApp } from "@rouge-kit/apps";
import type { Text } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { dismissAppState, watchAppStates, type AppStates } from "@rouge-kit/shell-app-states/watch";
import { sayOfQuestion, watchQuestionFeed, watchWaitingKey } from "@rouge-kit/shell-feed";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import { apps, current, useSystemValue, watch, type AppIconFile } from "@rouge-kit/system";
import { asker } from "./plainText.ts";
import { startFailFlow, type Failed, type StartFailFlow } from "./startFailFlow.ts";
import { diskQuestionStands, watchDiskQuestion } from "./useDiskQuestion.ts";
import { linkStands, watchLink } from "./useLinkQuestion.ts";
import { questionStands, watchQuestion } from "./useQuestion.ts";

//
// Types.
//

export interface StartFailQuestion {
  /** What the compositor knows this dialog by: another for each. */
  readonly number: string;
  readonly appName: Text;
  readonly icon: AppIconFile | undefined;
  /** How often the key that goes to what waits has led to it. */
  readonly reached: number;
}

export interface StartFailQuestionController {
  /** The dialog; undefined while there is none to be seen. */
  readonly question: StartFailQuestion | undefined;
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  readonly tryAgain: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
  /** The person pressed an empty part of the card. */
  readonly move: () => void;
}

//
// The flow, one for the process.
//

let flow: StartFailFlow | undefined;

/** Those of the failed openings whose app is installed: any program can have a unit of any name. */
function watchInstalled(listener: (failed: readonly Failed[]) => void): void {
  let failed: AppStates["failed"] = [];
  const tell = () => {
    const names = current(apps.names);
    listener(names.kind === "value" ? failed.filter(({ appId }) => names.value.apps.has(appId)) : []);
  };
  failed = watchAppStates(states => {
    failed = states.failed;
    tell();
  }).now.failed;
  watch(apps.names, tell);
  tell();
}

function theFlow(): StartFailFlow {
  return (flow ??= startFailFlow({
    watchFailed: watchInstalled,
    watchFeed: watchQuestionFeed,
    watchKey: watchWaitingKey,
    say: sayOfQuestion,
    isHeld: () => questionStands() || diskQuestionStands() || linkStands(),
    watchHeld: (listener) => {
      watchQuestion(listener);
      watchDiskQuestion(listener);
      watchLink(listener);
    },
    dismiss: (appId) => dismissAppState({ appId }),
    start: (app) => {
      // The app alone: how it ended says nothing of what it was given to open.
      const asked = startApp(app);
      noteStart(app, asked);
      asked.catch((error: Error) => log(`[start] an app was not started again: ${error.message}`));
    },
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    now: Date.now,
  }));
}

//
// Controller.
//

export const useStartFailQuestion = controller(function useStartFailQuestion(): StartFailQuestionController {
  const { view: now, subscribe, drawn, tryAgain, close } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);

  const question = view && installed.kind === "value"
    ? {
        number: view.number,
        appName: asker(installed.value.names.get(view.app), view.app).name,
        icon: installed.value.icons.get(view.app),
        reached: view.reached,
      }
    : undefined;

  // Where it goes is the compositor's, and nobody is told.
  const move = () => {
    if (view) {
      sayOfQuestion({ question: "move", number: view.number });
    }
  };

  return { question, drawing: question && view?.drawing, drawn, tryAgain, close, move };
});
