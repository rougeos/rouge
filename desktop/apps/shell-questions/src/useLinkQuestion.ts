// The controller of the question whether an app may be linked to a development environment
// (kit/docs/app-structure.md): one flow for the process (linkFlow.ts), over the environments service,
// the compositor's feed and the three other questions that it waits for. The app's name and icon are
// what is installed, never what the app says of itself.
import { useSyncExternalStore } from "react";
import { startApp } from "@rouge-kit/apps";
import type { Text } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { quitApps, sayOfQuestion, watchApps, watchQuestionFeed, watchQuit, watchWaitingKey, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, useSystemValue, type AppIconFile } from "@rouge-kit/system";
import { environments } from "@rouge-kit/system/environments";
import { linkFlow, type LinkFailure, type LinkFlow } from "./linkFlow.ts";
import { asker, plain } from "@rouge-kit/open-with/plain-text";
import type { LinkDownload } from "./questionFlow.ts";
import { diskQuestionStands, watchDiskQuestion } from "./useDiskQuestion.ts";
import { questionStands, watchLinkedByQuestion, watchQuestion } from "./useQuestion.ts";
import { watchWebLinkQuestion, webLinkQuestionStands } from "./useWebLinkQuestion.ts";

//
// Types.
//

export interface LinkEnvironment {
  readonly id: string;
  readonly name: Text;
}

export interface LinkQuestion {
  /** What the compositor knows this dialog by: another for each. */
  readonly number: string;
  readonly appName: Text;
  readonly icon: AppIconFile | undefined;
  /** `asking`, `linked`: an app that asked to run a command. The rest: an app that was opened and needs
   *  an environment to work (D585): `needed` can link it; `noEnvironment` has none to link to;
   *  `noDevMode` has Developer Mode off. */
  readonly stage: "asking" | "linked" | "needed" | "noEnvironment" | "noDevMode";
  readonly environments: readonly LinkEnvironment[];
  /** Left out where there is none to link to. */
  readonly chosen: LinkEnvironment | undefined;
  /** `needed`: of the chosen one, while its image is not there. */
  readonly download?: LinkDownload;
  /** The app has a window. */
  readonly isOpen: boolean;
  readonly failure: LinkFailure | undefined;
  /** `noEnvironment`, `noDevMode`: the card has a button to Settings. */
  readonly isSettingsOffered?: boolean;
  /** `noDevMode`: the person can turn Developer Mode on. */
  readonly isAdministrator?: boolean;
  /** The person's own press opened the app that this is about: the card takes the keyboard as it shows. */
  readonly isAsked?: boolean;
  /** How often the key that goes to what waits has led to it. */
  readonly reached: number;
}

export interface LinkQuestionController {
  /** The dialog; undefined while there is none to be seen. */
  readonly question: LinkQuestion | undefined;
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  readonly choose: (environment: string, input: InputBegan | undefined) => void;
  readonly link: (input: InputBegan | undefined) => void;
  readonly refuse: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
  readonly startAgain: (input: InputBegan | undefined) => void;
  /** The person pressed an empty part of the card. */
  readonly move: () => void;
}

//
// The flow, one for the process.
//

let flow: LinkFlow | undefined;

function theFlow(): LinkFlow {
  return (flow ??= linkFlow({
    service: environments,
    watchFeed: watchQuestionFeed,
    watchKey: watchWaitingKey,
    say: sayOfQuestion,
    isHeld: () => questionStands() || diskQuestionStands() || webLinkQuestionStands(),
    watchHeld: (listener) => {
      watchQuestion(listener);
      watchDiskQuestion(listener);
      watchWebLinkQuestion(listener);
    },
    watchLinked: watchLinkedByQuestion,
    watchWindows: (listener) => {
      const tell = (told: ToldApps | undefined) => listener(told && new Map(told.apps.map(({ id, windows }) => [id, windows])));
      tell(watchApps(tell).now);
    },
    quit: (app) => void quitApps("link", [app]),
    watchQuit: (listener) => void watchQuit(({ by, word, appId }) => by === "link" && listener(word, appId)),
    start: (app) => {
      startApp(app).then(
        (result) => result.kind !== "started" && result.kind !== "activated" && log(`[links] an app was not started again: ${result.kind}`),
        (error: Error) => log(`[links] an app was not started again: ${error.message}`),
      );
    },
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    now: Date.now,
    log,
  }));
}

/** For what waits while this dialog stands (useStartFailQuestion.ts). */
export const linkStands = (): boolean => theFlow().isTaken();
export const watchLink = (listener: () => void): void => void theFlow().subscribe(listener);

//
// Controller.
//

export const useLinkQuestion = controller(function useLinkQuestion(): LinkQuestionController {
  const { view: now, subscribe, drawn, choose, link, refuse, close, startAgain } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);

  const named = ({ id, name }: { readonly id: string; readonly name: string }): LinkEnvironment => ({ id, name: plain(name) });
  // An app that the system does not list, or with a name of which nothing is seen, is named by its id.
  const appName = view && installed.kind !== "unknown" ? asker(installed.kind === "value" ? installed.value.names.get(view.app) : undefined, view.app).name : undefined;
  const question = view && appName !== undefined
    ? {
        number: view.number,
        appName,
        icon: installed.kind === "value" ? installed.value.icons.get(view.app) : undefined,
        stage: view.stage,
        environments: view.environments.map(named),
        chosen: named(view.chosen),
        isOpen: view.isOpen,
        failure: view.failure,
        reached: view.reached,
      }
    : undefined;

  // Where it goes is the compositor's, and nobody is told.
  const move = () => {
    if (view) {
      sayOfQuestion({ question: "move", number: view.number });
    }
  };

  return { question, drawing: question && view?.drawing, drawn, choose, link, refuse, close, startAgain, move };
});
