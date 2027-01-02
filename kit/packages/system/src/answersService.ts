// The system's answers service, com.rougeos.Answers (T1733, T1744), as Settings reads it: what the
// person said each app may do, and one change saved. It is asked over its socket (serviceCall.ts).
// Its names and types are those of its interface file, which test/answersService.test.mjs holds
// this file to.
//
// An app that goes on showing the answers reads `answers.list` (answersList.ts), which follows the
// changes made elsewhere, and saves here: `save` has it read again before it ends.
//
// A word that an app is not given here is not allowed: never draw it as a yes.
import { answersListOf, type AnswersList } from "./answersList.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, oneOf, textOf, truthOf } from "./serviceRead.ts";
import type { OwnSource } from "./sources.ts";
import { reread, type Followed } from "./stateFile.ts";
import type { Clock } from "./retry.ts";

/** What an app may be allowed to do, of what this file knows: to send notifications, to record from
 *  the microphone, to ask whether it is really the person (D475), and to be reached by another device
 *  at home, at a server inside the app (D454). */
export type AnswerWordName = "notifications" | "microphone" | "reauthentication" | "reached";

export type AnswerState = "yes" | "no" | "unanswered";

export interface AnswerWord {
  readonly word: AnswerWordName;
  readonly state: AnswerState;
  /** The app may still ask the person this by itself. */
  readonly mayAsk: boolean;
}

/** The word `files`, or a folder's: `folder:rw:NAME`, `folder:ro:NAME`. */
export type FolderWordName = "files" | `folder:${string}`;

/** One of those words as it was said. `not-known` is a state that this file does not know. */
export interface FolderAnswer {
  readonly word: FolderWordName;
  readonly state: AnswerState | "not-known";
}

export interface AppAnswers {
  readonly id: string;
  /** The service's words that this file knows, with a state it knows; the others are left out. */
  readonly words: readonly AnswerWord[];
  /** What was said of the person's folders; left out where the service says no word of them. Read it
   *  with `grantedFolders` (folderAnswers.ts). */
  readonly folderAnswers?: readonly FolderAnswer[];
}

export type AnswersRead =
  | {
      readonly kind: "read";
      readonly apps: readonly AppAnswers[];
      /** One number for the person, which `save` takes. */
      readonly revision: number;
    }
  /** There is no service here: which is never that anything was refused. */
  | { readonly kind: "noService" }
  /** `reason` is a word for a log, not for the person. */
  | { readonly kind: "notRead"; readonly reason: string };

/** Why nothing was kept. `changed`: something was, of any app, since `revision`: read again, show
 *  that, and let the person press again. `notSent`: the call did not go out. `other`: a refusal that
 *  this file does not know. */
export type AnswersRefusal = "changed" | "unknownWord" | "full" | "badRequest" | "notAllowed" | "noService" | "notSent" | "other";

export type AnswersSave =
  /** `app` is what is kept now: show that, not what was sent. */
  | { readonly kind: "kept"; readonly app: AppAnswers; readonly revision: number }
  | { readonly kind: "refused"; readonly reason: AnswersRefusal }
  /** It may or may not have been kept. Read again; never save again by itself. */
  | { readonly kind: "notKnown" };

export interface AnswersService {
  /** One app, or without `app` every app that has an answer. */
  readonly read: (app?: string, options?: { readonly signal?: AbortSignal }) => Promise<AnswersRead>;
  /** The person's own change in Settings, kept only if nothing has changed since `revision`. After
   *  it the app cannot ask by itself. */
  readonly save: (
    app: string,
    answers: readonly { readonly word: AnswerWordName | FolderWordName; readonly yes: boolean }[],
    options: { readonly revision: number; readonly signal?: AbortSignal },
  ) => Promise<AnswersSave>;
}

export interface Answers {
  /** What `read` without an app says, read again at each change. `noService`: there is no answers
   *  service, which is never that anything was refused; `unknown`: it could not be read. For
   *  Settings and the desktop alone: it names every app with an answer. */
  readonly list: OwnSource<AnswersList>;
  /** Reads `list` again: at a press of "Try Again", and when the app's window becomes active. Never
   *  on a timer. `isCurrent`: `list` shows a reading that began after this call, which may be
   *  `unknown` or `noService`. False: two seconds passed, or nothing watches `list`, and what it
   *  shows may be from before. */
  readonly refresh: () => Promise<{ readonly isCurrent: boolean }>;
}

const NAME = "com.rougeos.Answers";

const REFUSALS: Readonly<Record<string, AnswersRefusal>> = {
  [`${NAME}.Changed`]: "changed",
  [`${NAME}.UnknownWord`]: "unknownWord",
  [`${NAME}.Full`]: "full",
  [`${NAME}.BadRequest`]: "badRequest",
  [`${NAME}.NotAllowed`]: "notAllowed",
};

const WORDS: readonly AnswerWordName[] = ["notifications", "microphone", "reauthentication", "reached"];
const STATES: readonly AnswerState[] = ["yes", "no", "unanswered"];

/** The service at `path`, which writes each person's revision in `folder`: for a test, those of a
 *  stand-in (`startFakeAnswers`). An app takes `answers` and `answersService`. */
export function answersAt(path: string, folder: string, clock?: Clock): Answers & { readonly service: AnswersService } {
  const service = { interface: NAME, socket: { path } };
  const read: ServiceMethod<{ readonly app?: string }, { apps: readonly AppAnswers[]; revision: number }> = {
    service, method: "Read", read: readAll,
  };
  const save: ServiceMethod<object, { app: AppAnswers; revision: number }> = { service, method: "Save", read: readSaved };
  const following = new Set<Followed>();
  const reading: AnswersService["read"] = async (app, options) => asRead(await callService(read, { app }, options));
  return {
    list: answersListOf(`${folder}/${process.getuid!()}.json`, () => reading(), following, clock),
    refresh: async () => {
      const asked = [...following];
      const isRead = await reread(asked);
      // A watch that ended meanwhile was not read for: its end only stopped the wait.
      return { isCurrent: isRead && asked.length > 0 && asked.every((one) => following.has(one)) };
    },
    service: {
      read: reading,
      // The other origins, `first` and `alone`, are the desktop's own questions.
      save: async (app, answers, { revision, signal }) => {
        const result = await callService(save, { app, origin: "settings", answers, revision }, { signal });
        // Whatever it answered: only a reading says what is kept now.
        await reread(following);
        return asSave(result);
      },
    },
  };
}

/** Where the service listens. */
export const ANSWERS_SOCKET = "/run/rouge-answers/answers";

/** Where the service writes each person's revision. */
export const ANSWERS_FOLDER = "/run/rouge/answers";

const ownAnswers = answersAt(ANSWERS_SOCKET, ANSWERS_FOLDER);
export const answers: Answers = { list: ownAnswers.list, refresh: ownAnswers.refresh };
export const answersService: AnswersService = ownAnswers.service;

function asRead(result: ServiceResult<{ apps: readonly AppAnswers[]; revision: number }>): AnswersRead {
  switch (result.kind) {
    case "done": return { kind: "read", ...result.value };
    case "failed": return { kind: "notRead", reason: result.error.slice(result.error.lastIndexOf(".") + 1) };
    case "notSent": return result.reason === "noService" ? { kind: "noService" } : { kind: "notRead", reason: result.reason };
    default: return { kind: "notRead", reason: result.reason };
  }
}

function asSave(result: ServiceResult<{ app: AppAnswers; revision: number }>): AnswersSave {
  switch (result.kind) {
    case "done": return { kind: "kept", ...result.value };
    case "failed":
      return result.error === `${NAME}.Failed` ? { kind: "notKnown" } : { kind: "refused", reason: REFUSALS[result.error] ?? "other" };
    case "notSent": {
      const { reason } = result;
      return { kind: "refused", reason: reason === "noService" || reason === "notAllowed" ? reason : "notSent" };
    }
    default: return { kind: "notKnown" };
  }
}

/** The service says each app once, and each of its words once: an answer that says one twice could be
 *  read either way, so it is not one. */
function once(names: readonly string[]): void {
  if (new Set(names).size !== names.length) throw new Error("said twice");
}

const isFolderWord = (word: string): boolean => word === "files" || word.startsWith("folder:");

function readApp(item: unknown): AppAnswers {
  const o = fieldsOf(item);
  const known = listOf(o.words, fieldsOf).filter((w) => oneOf(w.word, WORDS) !== "not-known");
  const folders = listOf(o.words, fieldsOf).filter((w) => isFolderWord(textOf(w.word)));
  once([...known, ...folders].map((w) => textOf(w.word)));
  const folderAnswers = folders.map((w): FolderAnswer => ({ word: w.word as FolderWordName, state: oneOf(w.state, STATES) }));
  return {
    ...(folderAnswers.length > 0 ? { folderAnswers } : {}),
    id: textOf(o.id),
    words: known.flatMap((w) => {
      const state = oneOf(w.state, STATES);
      return state === "not-known" ? [] : [{ word: w.word as AnswerWordName, state, mayAsk: truthOf(w.may_ask) }];
    }),
  };
}

function readAll(answer: unknown): { apps: readonly AppAnswers[]; revision: number } {
  const o = fieldsOf(answer);
  const apps = listOf(o.apps, readApp);
  once(apps.map((app) => app.id));
  return { apps, revision: countOf(o.revision) };
}

function readSaved(answer: unknown): { app: AppAnswers; revision: number } {
  const o = fieldsOf(answer);
  return { app: readApp(o.app), revision: countOf(o.revision) };
}
