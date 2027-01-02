// The questions about what an app may do (com.rougeos.Permissions, T1733): the one to put to the person
// now, and what became of it. For the desktop's own piece alone: the service takes one follower, and a
// new one takes the place of the old. Its names and types are those of its interface file, which
// test/permissionQuestions.test.mjs holds this file to.
//
// Nothing here has a time limit of its own: a question stands until the service says that it does not.
import { followAlways } from "./followAlways.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { fieldsOf, foldersOf, listOf, oneOf, textOf, truthOf } from "./serviceRead.ts";

/** A folder that `files` asks for (T2882). */
export interface AskedFolder {
  /** Flatpak's name: `xdg-download`, one inside it (`xdg-documents/Zoom`), a folder of the person's
   *  (`~/files/Projects`), or `files` for all. */
  readonly name: string;
  readonly level: "read" | "write";
  /** The person has no such folder yet, and a yes makes it (T2882). */
  readonly willBeMade?: boolean;
}

export interface AskedPermission {
  /** `files`, `notifications`, `microphone`, `camera`, `location`, `background`, or one to come. */
  readonly word: string;
  /** Where its switch starts. */
  readonly isOn: boolean;
  /** Why, in the app's own words, which nobody has checked. */
  readonly reason?: string;
  /** Only with `files`: the folders asked for, in the order to show them. Left out: all of them, to
   *  see and change. For an `update`, only what is new. `not-known`: the service said one in a way
   *  that this file does not know; never show less than all then. */
  readonly folders?: readonly AskedFolder[] | "not-known";
  /** Only with `files`: the system keeps an answer for each of `folders` (T3235). Left out: one answer
   *  for all of them, and an answer that names folders is refused. */
  readonly takesEachFolder?: boolean;
}

export interface PermissionQuestion {
  /** Its own, never used again. */
  readonly number: string;
  /** `first`: the app's first start. `update`: a new build asks for more. `alone`: one thing, now.
   *  `link`: the app needs the computer's commands (D585) and opens once it is linked to a dev
   *  environment; `no_dev_mode`: the same, with Developer Mode off. Neither asks for a permission.
   *  `not-known` is a kind that this file does not know, which is not to be shown. */
  readonly kind: "first" | "update" | "alone" | "link" | "no_dev_mode" | "not-known";
  readonly id: string;
  readonly name: string;
  /** `source`: the name in the source's signed catalogue. Else it is the app's own claim. */
  readonly nameFrom: "source" | "app";
  /** Where it came from; empty when that is not known. */
  readonly source: string;
  readonly maker: "ours" | "confirmed" | "not_confirmed";
  /** A website or an account that the source confirmed the maker by; only with `confirmed`. */
  readonly publisher?: string;
  /** True: the source made the package and the maker has not verified the app. False: the maker did.
   *  Left out: not known. Only with `confirmed`. */
  readonly isPackagedBySource?: boolean;
  /** What to warn of. A word that is not known is a risk too. */
  readonly risks: readonly string[];
  /** A copy of the app is open. */
  readonly isRunning: boolean;
  /** The activation token of the start that waits: a secret, never to be logged. */
  readonly token?: string;
  readonly permissions: readonly AskedPermission[];
}

export interface PermissionSaid {
  readonly word: string;
  readonly isYes: boolean;
  /** Only with `files`, and only where the question says `takesEachFolder`: every folder of it. A
   *  folder left out is a no. */
  readonly folders?: readonly { readonly name: string; readonly isYes: boolean }[];
}

/** How a call about a question ended. */
export type PermissionEnd =
  | { readonly kind: "done" }
  /** The question does not stand any more, and nothing was kept. */
  | { readonly kind: "gone" }
  /** Nothing was kept, and the question stands. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notDone"; readonly reason: string }
  /** The connection ended without a reply: it may or may not have been done. Never sent again. */
  | { readonly kind: "notKnown" };

export interface PermissionQuestions {
  /** Says the question to show now at once and at each change, `undefined` while there is none or it
   *  cannot be known. Returns the end of the watch. One watch a process. */
  readonly watch: (onQuestion: (question: PermissionQuestion | undefined) => void) => () => void;
  /** It is on the screen, in front of the person. */
  readonly shown: (number: string) => Promise<PermissionEnd>;
  /** What the person said, after `shown`. A word left out is a no. */
  readonly answer: (number: string, answers: readonly PermissionSaid[]) => Promise<PermissionEnd>;
  /** The person closed it without an answer, after `shown`. */
  readonly close: (number: string) => Promise<PermissionEnd>;
}

const NAME = "com.rougeos.Permissions";

const KINDS = ["first", "update", "alone", "link", "no_dev_mode"] as const;
const NAMES_FROM = ["source", "app"] as const;
const MAKERS = ["ours", "confirmed", "not_confirmed"] as const;

/** The service of this runtime folder: a test's stand-in gives its own (`startFakePermissions`). An app
 *  takes `permissionQuestions`. */
export function permissionQuestionsAt(socket: { readonly path: string } | { readonly perPerson: string }): PermissionQuestions {
  const service = { interface: NAME, socket };
  const watch: ServiceMethod<Record<string, never>, { question: PermissionQuestion | undefined }> = {
    service, method: "Watch", read: readWatched, isSubscription: true,
  };
  const reply = (method: string): ServiceMethod<object, undefined> => ({ service, method, read: () => undefined });
  const [shown, answer, close] = [reply("Shown"), reply("Answer"), reply("Close")];
  return {
    watch: (onQuestion) => {
      const none = () => onQuestion(undefined);
      return followAlways(watch, {
        name: "permissions.question",
        onValue: ({ question }) => onQuestion(question),
        onLost: none,
        onNoService: none,
        onUnknown: none,
      });
    },
    shown: async (number) => endOf(await callService(shown, { number })),
    answer: async (number, answers) => endOf(await callService(answer, { number, answers: answers.map(saidOnWire) })),
    close: async (number) => endOf(await callService(close, { number })),
  };
}

/** Where the service listens, in the person's runtime folder. */
export const PERMISSIONS_SOCKET = "rouge-permissions/questions";

export const permissionQuestions: PermissionQuestions = permissionQuestionsAt({ perPerson: PERMISSIONS_SOCKET });

function saidOnWire({ word, isYes, folders }: PermissionSaid) {
  return { word, yes: isYes, ...(folders && { folders: folders.map(({ name, isYes }) => ({ name, yes: isYes })) }) };
}

function endOf(result: ServiceResult<undefined>): PermissionEnd {
  switch (result.kind) {
    case "done": return { kind: "done" };
    case "failed":
      return result.error === `${NAME}.Gone` ? { kind: "gone" } : { kind: "notDone", reason: result.error.slice(result.error.lastIndexOf(".") + 1) };
    case "notSent": return { kind: "notDone", reason: result.reason };
    default: return { kind: "notKnown" };
  }
}

function optional<T>(value: unknown, read: (value: unknown) => T): T | undefined {
  return value === undefined || value === null ? undefined : read(value);
}

function readPermission(item: unknown): AskedPermission {
  const o = fieldsOf(item);
  const word = textOf(o.word);
  const folders = word === "files" ? optional(o.folders, (v) => foldersOf<AskedFolder>(v, (name, level, o) => ({ name, level, ...(optional(o.will_be_made, truthOf) === true && { willBeMade: true }) }))) : undefined;
  const takesEachFolder = word === "files" && optional(o.takes_each_folder, truthOf) === true;
  return { word, isOn: truthOf(o.on), reason: optional(o.reason, textOf), ...(folders === undefined ? {} : { folders }), ...(takesEachFolder && { takesEachFolder }) };
}

function readQuestion(item: unknown): PermissionQuestion {
  const o = fieldsOf(item);
  const nameFrom = oneOf(o.name_from, NAMES_FROM);
  const maker = oneOf(o.maker, MAKERS);
  return {
    number: textOf(o.number),
    kind: oneOf(o.kind, KINDS),
    id: textOf(o.id),
    name: textOf(o.name),
    // What is not known is read as the one that claims less.
    nameFrom: nameFrom === "not-known" ? "app" : nameFrom,
    source: textOf(o.source),
    maker: maker === "not-known" ? "not_confirmed" : maker,
    publisher: maker === "confirmed" ? optional(o.publisher, textOf) : undefined,
    isPackagedBySource: maker === "confirmed" ? optional(o.is_packaged_by_source, truthOf) : undefined,
    risks: listOf(o.risks, textOf),
    isRunning: truthOf(o.running),
    token: optional(o.token, textOf),
    permissions: listOf(o.permissions, readPermission),
  };
}

function readWatched(answer: unknown): { question: PermissionQuestion | undefined } {
  return { question: optional(fieldsOf(answer).question, readQuestion) };
}
