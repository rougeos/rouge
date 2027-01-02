// The controller of the system's question (kit/docs/app-structure.md): one flow for the process
// (questionFlow.ts), and none at all in an image that asks nothing.
import { readFileSync } from "node:fs";
import { useSyncExternalStore } from "react";
import { openSettings, takePress } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { sayOfQuestion, watchQuestionFeed, watchWaitingKey } from "@rouge-kit/shell-feed";
import { accounts, apps, network, permissionQuestions, useSystemValue, type AppIconFile } from "@rouge-kit/system";
import { developmentEnvironments, developmentEnvironmentsService, environmentLinksService } from "@rouge-kit/system/environments";
import { asker, plain } from "@rouge-kit/open-with/plain-text";
import { isAsking, questionFlow, type QuestionFlow, type QuestionView } from "./questionFlow.ts";
import type { LinkQuestion } from "./useLinkQuestion.ts";

//
// Types.
//

export interface QuestionController {
  readonly view: QuestionView | undefined;
  /** The link dialog's card, for a question about an app that needs the computer's commands. */
  readonly linkQuestion: LinkQuestion | undefined;
  readonly drawn: (drawing: number) => void;
  readonly change: (word: string, isAllowed: boolean, input: InputBegan | undefined) => void;
  readonly answer: (input: InputBegan | undefined) => void;
  readonly refuse: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
  readonly choose: (environment: string, input: InputBegan | undefined) => void;
  /** Called first thing in the press's handler. */
  readonly showSettings: (input: InputBegan | undefined) => void;
  /** The person pressed an empty part of the card. */
  readonly move: () => void;
}

//
// Constants.
//

/** The image's ceiling; a check names a file of its own. */
const CEILING = process.env.ROUGE_PERMISSIONS_CEILING ?? "/usr/share/rouge/flatpak/ceiling";

const NOTHING: QuestionFlow = { view: () => undefined, isTaken: () => false, subscribe: () => () => {}, drawn: () => {}, change: () => {}, choose: () => {}, showSettings: () => {}, answer: () => {}, refuse: () => {}, close: () => {} };

//
// The flow, one for the process.
//

let flow: QuestionFlow | undefined;

/** For what waits while this question stands (useLinkQuestion.ts). */
export const questionStands = (): boolean => theFlow().isTaken();
export const watchQuestion = (listener: () => void): void => void theFlow().subscribe(listener);

const linkedListeners = new Set<(app: string) => void>();
/** Each app that a question here linked (useLinkQuestion.ts). */
export const watchLinkedByQuestion = (listener: (app: string) => void): void => void linkedListeners.add(listener);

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
        watchEnvironments: (listener) => developmentEnvironments.list.observe(
          (state) => state.kind === "read" ? listener(state.environments) : log(`[questions] the environments are refused: ${state.reason}`),
          () => log("[questions] there is no environments service"),
          () => log("[questions] the environments could not be read"),
        ),
        link: environmentLinksService.link,
        fetch: developmentEnvironmentsService.fetch,
        watchMetered: (listener) => network.state.observe(
          (state) => listener(state.isMetered === true),
          () => listener(false),
          () => listener(false),
        ),
        linked: (app) => linkedListeners.forEach((listener) => listener(app)),
        openSettings: (page, press) => {
          openSettings({ page }, { press }).then(
            ({ kind }) => kind !== "delivered" && log(`[questions] Settings did not say that it has the request for ${page}`),
            (error: unknown) => log(`[questions] Settings could not be asked to open ${page}: ${String(error)}`),
          );
        },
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
  const { view: now, subscribe, drawn, change, choose, showSettings: flowShowSettings, answer, refuse, close } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);
  // Only an administrator can turn Developer Mode on.
  const list = useSystemValue(view?.question.kind === "no_dev_mode" ? accounts.list : undefined);
  const isAdministrator = list.kind === "value" && list.value.own.isAdministrator;
  const linkQuestion = view && linkQuestionOf(view, installed.kind === "value" ? installed.value : undefined, isAdministrator);
  const showSettings = (input: InputBegan | undefined) => flowShowSettings(input, takePress());

  // Where it goes is the compositor's, and nobody is told.
  const move = () => {
    if (view) {
      sayOfQuestion({ question: "move", number: view.question.number });
    }
  };

  return { view, linkQuestion, drawn, change, choose, showSettings, answer, refuse, close, move };
});

/** The app's name and icon are what is installed, as on the link dialog; while that is not known, what
 *  the question says. */
function linkQuestionOf(view: QuestionView, installed: { readonly names: ReadonlyMap<string, string>; readonly icons: ReadonlyMap<string, AppIconFile> } | undefined, isAdministrator: boolean): LinkQuestion | undefined {
  const { question, link, isAsked, reached } = view;
  if (question.kind !== "link" && question.kind !== "no_dev_mode") {
    return undefined;
  }
  const named = ({ id, name }: { readonly id: string; readonly name: string }) => ({ id, name: plain(name) });
  return {
    number: question.number,
    appName: asker(installed?.names.get(question.id) ?? question.name, question.id).name,
    icon: installed?.icons.get(question.id),
    stage: link?.stage ?? "noDevMode",
    environments: link?.environments.map(named) ?? [],
    chosen: link?.chosen && named(link.chosen),
    download: link?.download,
    isOpen: false,
    isSettingsOffered: link ? link.stage !== "needed" : isAdministrator,
    isAdministrator,
    failure: link?.failure ?? (view.isFailed ? "notSaved" : undefined),
    isAsked,
    reached,
  };
}
