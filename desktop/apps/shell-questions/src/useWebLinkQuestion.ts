// The controller of the question whether a web page's link may open an app (kit/docs/app-structure.md):
// one flow for the process (webLinkFlow.ts), over the portal, the compositor's feed and the two questions
// that it waits for. An app's icon and the browser's name are what is installed.
import { useMemo, useRef, useSyncExternalStore } from "react";
import { controller, launchEnvironment, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { sayOfQuestion, watchLocked, watchQuestionFeed } from "@rouge-kit/shell-feed";
import { apps, useSystemValue } from "@rouge-kit/system";
import { webLinkQuestions } from "@rouge-kit/system/web-link-questions";
import type { OpenWithLink } from "@rouge-kit/open-with/asked";
import { asker } from "@rouge-kit/open-with/plain-text";
import { diskQuestionStands, watchDiskQuestion } from "./useDiskQuestion.ts";
import { questionStands, watchQuestion } from "./useQuestion.ts";
import { webLinkFlow, type WebLinkFlow } from "./webLinkFlow.ts";

//
// Types.
//

export interface WebLinkDialog {
  readonly number: string;
  /** What the dialog shows (@rouge-kit/open-with). */
  readonly asked: OpenWithLink;
  readonly isAsked: boolean;
  readonly isSaid: boolean;
}

export interface WebLinkQuestionController {
  /** The dialog; undefined while there is none to be seen. */
  readonly question: WebLinkDialog | undefined;
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  readonly open: (index: number, input: InputBegan | undefined) => void;
  readonly cancel: (input: InputBegan | undefined) => void;
}

//
// The flow, one for the process.
//

let flow: WebLinkFlow | undefined;

function theFlow(): WebLinkFlow {
  return (flow ??= webLinkFlow({
    service: webLinkQuestions,
    watchFeed: watchQuestionFeed,
    say: sayOfQuestion,
    isHeld: () => questionStands() || diskQuestionStands(),
    watchHeld: (listener) => {
      watchQuestion(listener);
      watchDiskQuestion(listener);
    },
    watchLocked,
    // The token stands for the person's press on the card, which the compositor has just counted.
    token: () => launchEnvironment().then((given) => given.XDG_ACTIVATION_TOKEN),
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    now: Date.now,
    firstPress: 0x40000000 + Math.floor(Math.random() * 0x40000000),
    log,
  }));
}

/** For what waits while this question stands (useLinkQuestion.ts). */
export const webLinkQuestionStands = (): boolean => theFlow().stands();
export const watchWebLinkQuestion = (listener: () => void): void => void theFlow().subscribe(listener);

//
// Controller.
//

export const useWebLinkQuestion = controller(function useWebLinkQuestion(): WebLinkQuestionController {
  const { view: now, subscribe, drawn, open, cancel } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);
  // (The apps that are installed can be unknown for a moment: what was last known of them stays, so
  // that the dialog is not made anew.)
  const last = useRef<Extract<typeof installed, { kind: "value" }>["value"]>(undefined);
  if (installed.kind === "value") {
    last.current = installed.value;
  }
  const names = last.current?.names;
  const icons = last.current?.icons;

  // (Until the apps are read, the browser would be named by its id.)
  const isRead = !!last.current || installed.kind !== "unknown";
  const told = view?.asked;
  const asked = useMemo<OpenWithLink | undefined>(
    () => told && {
      kind: "link",
      browser: asker(names?.get(told.browser), told.browser).name,
      scheme: told.scheme,
      apps: told.apps.map(({ id, name, source, canOpen }) => ({ id, name, source, canOpen, icon: icons?.get(id) })),
      isKept: told.isKept,
    },
    [told, names, icons],
  );
  const question = view && asked && isRead
    ? { number: view.asked.number, asked, isAsked: view.isAsked, isSaid: view.isSaid }
    : undefined;

  return { question, drawing: question && view?.drawing, drawn, open, cancel };
});
