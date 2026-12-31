// The question whether a web page's link may open an app (com.rougeos.LinkQuestions), as the desktop's
// program takes it from the portal (desktop/portal/docs/app-links.md, "Between the portal and the
// desktop"). For the desktop's own piece alone: one follows, and a new one takes the place of the old.
//
// Nothing here has a time limit of its own: a question stands until the portal says that it does not.
import { followAlways } from "./followAlways.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, textOf, truthOf } from "./serviceRead.ts";

export interface WebLinkApp {
  readonly id: string;
  /** The app's own word; `undefined` where it has none that can be drawn. */
  readonly name: string | undefined;
  readonly source: string;
  /** The answer may be this one. */
  readonly canOpen: boolean;
}

export interface WebLinkAsked {
  /** Its own, never used again. */
  readonly number: string;
  /** The browser that asks, by its id. */
  readonly browser: string;
  /** The kind of link, without its colon. */
  readonly scheme: string;
  /** The activation token of the press in the browser: a secret, never to be logged. */
  readonly token: string;
  readonly apps: readonly WebLinkApp[];
  /** A yes will be remembered. False: the store is known to be full, and the person is asked again. */
  readonly isKept: boolean;
}

export interface WebLinkTold {
  readonly question: WebLinkAsked | undefined;
  /** The portal asks how the screen is now: say it with this number. */
  readonly check: number | undefined;
}

/** How a call about a question ended. `gone`: that question is not asked any more. */
export type WebLinkEnd = { readonly kind: "done" } | { readonly kind: "gone" } | { readonly kind: "notDone"; readonly reason: string };

export interface WebLinkQuestions {
  /** Says what is told at once and at each change; `undefined` while the portal cannot be reached.
   *  Returns the end of the watch. One watch a process. */
  readonly watch: (onTold: (told: WebLinkTold | undefined) => void) => () => void;
  /** The person's yes: this app, with the activation token of the press that said so. */
  readonly answer: (number: string, app: string, token: string | undefined) => Promise<WebLinkEnd>;
  /** The person's no, or a question that ends with nothing. */
  readonly close: (number: string) => Promise<WebLinkEnd>;
  /** How the screen is, with the number of the asking that this answers, if any. */
  readonly screen: (isLocked: boolean, check: number | undefined) => Promise<WebLinkEnd>;
}

const NAME = "com.rougeos.LinkQuestions";

/** Where the portal listens, in the person's runtime folder. */
export const WEB_LINKS_SOCKET = "rouge-portal/links";

/** The service of this socket: a test's stand-in gives its own. */
export function webLinkQuestionsAt(socket: { readonly path: string } | { readonly perPerson: string }): WebLinkQuestions {
  const service = { interface: NAME, socket };
  const watch: ServiceMethod<Record<string, never>, WebLinkTold> = { service, method: "Watch", read: readWebLinkTold, isSubscription: true };
  const reply = (method: string): ServiceMethod<object, undefined> => ({ service, method, read: () => undefined });
  const [answer, close, screen] = [reply("Answer"), reply("Close"), reply("Screen")];
  return {
    watch: (onTold) => {
      const none = () => onTold(undefined);
      return followAlways(watch, { name: "links.question", onValue: onTold, onLost: none, onNoService: none, onUnknown: none });
    },
    answer: async (number, app, token) => endOf(await callService(answer, { number, app, token })),
    close: async (number) => endOf(await callService(close, { number })),
    screen: async (isLocked, check) => endOf(await callService(screen, { locked: isLocked, check })),
  };
}

export const webLinkQuestions: WebLinkQuestions = webLinkQuestionsAt({ perPerson: WEB_LINKS_SOCKET });

function endOf(result: ServiceResult<undefined>): WebLinkEnd {
  switch (result.kind) {
    case "done": return { kind: "done" };
    case "failed":
      return result.error === `${NAME}.Gone` ? { kind: "gone" } : { kind: "notDone", reason: result.error.slice(result.error.lastIndexOf(".") + 1) };
    default: return { kind: "notDone", reason: result.reason };
  }
}

function optional<T>(value: unknown, read: (value: unknown) => T): T | undefined {
  return value === undefined || value === null ? undefined : read(value);
}

function readApp(item: unknown): WebLinkApp {
  const o = fieldsOf(item);
  return { id: textOf(o.id), name: optional(o.name, textOf), source: textOf(o.source), canOpen: truthOf(o.can_open) };
}

function readAsked(item: unknown): WebLinkAsked {
  const o = fieldsOf(item);
  const apps = listOf(o.apps, readApp);
  if (apps.length === 0) throw new Error("no app");
  return { number: textOf(o.number), browser: textOf(o.browser), scheme: textOf(o.scheme), token: textOf(o.token), apps, isKept: truthOf(o.kept) };
}

export function readWebLinkTold(answer: unknown): WebLinkTold {
  const o = fieldsOf(answer);
  return { question: optional(o.question, readAsked), check: optional(o.check, countOf) };
}
