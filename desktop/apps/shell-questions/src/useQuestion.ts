// The controller of the system's question (kit/docs/app-structure.md): one flow for the process
// (questionFlow.ts), and none at all in an image that asks nothing.
import { readFileSync } from "node:fs";
import { useSyncExternalStore } from "react";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { sayOfQuestion, watchQuestionFeed, watchWaitingKey } from "@rouge-kit/shell-feed";
import { permissionQuestions } from "@rouge-kit/system";
import { isAsking, questionFlow, type QuestionFlow, type QuestionView } from "./questionFlow.ts";

//
// Types.
//

export interface QuestionController {
  readonly view: QuestionView | undefined;
  readonly drawn: (drawing: number) => void;
  readonly change: (word: string, isAllowed: boolean, input: InputBegan | undefined) => void;
  readonly answer: (input: InputBegan | undefined) => void;
  readonly refuse: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
  /** The person pressed an empty part of the card. */
  readonly move: () => void;
}

//
// Constants.
//

/** The image's ceiling; a check names a file of its own. */
const CEILING = process.env.ROUGE_PERMISSIONS_CEILING ?? "/usr/share/rouge/flatpak/ceiling";

const NOTHING: QuestionFlow = { view: () => undefined, isTaken: () => false, subscribe: () => () => {}, drawn: () => {}, change: () => {}, answer: () => {}, refuse: () => {}, close: () => {} };

//
// The flow, one for the process.
//

let flow: QuestionFlow | undefined;

/** For what waits while this question stands (useLinkQuestion.ts). */
export const questionStands = (): boolean => theFlow().isTaken();
export const watchQuestion = (listener: () => void): void => void theFlow().subscribe(listener);

function theFlow(): QuestionFlow {
  return (flow ??= isAsking(ceiling())
    ? questionFlow({
        service: permissionQuestions,
        watchFeed: watchQuestionFeed,
        watchKey: watchWaitingKey,
        say: sayOfQuestion,
        after: (ms, then) => {
          const timer = setTimeout(then, ms);
          return () => clearTimeout(timer);
        },
        now: Date.now,
        log,
      })
    : NOTHING);
}

function ceiling(): string | undefined {
  try {
    return readFileSync(CEILING, "utf8");
  } catch {
    return undefined;
  }
}

//
// Controller.
//

export const useQuestion = controller(function useQuestion(): QuestionController {
  const { view: now, subscribe, drawn, change, answer, refuse, close } = theFlow();
  const view = useSyncExternalStore(subscribe, now);

  // Where it goes is the compositor's, and nobody is told.
  const move = () => {
    if (view) {
      sayOfQuestion({ question: "move", number: view.question.number });
    }
  };

  return { view, drawn, change, answer, refuse, close, move };
});
