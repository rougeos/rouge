// The system's accounts service, com.rougeos.Accounts (T1813), as Settings asks it to change something:
// of one's own account, or, as an administrator, of another. Where it takes a password, that is typed in a
// `PasswordInput`, and what is given here is its handle (`usePassword`): the text goes from the field into
// the call, and never through JavaScript (D248).
//
// What the accounts are is read from the service's own file, not here (accountsList.ts). Every change of an
// account says which revision the person saw. Turning off app data changes also works with an older one.
//
// A call ends once the service has answered and the list has been read again, or after two seconds of
// reading, whether anything changed or not, so that a page that draws the list shows what is so when it
// hears the end. Nothing is asked again.
//
// A call waits for as long as the service works on it, which can be minutes, and goes on when the page that
// asked has closed. One person has at most four at once: the service closes a fifth without a word.
import type { Password } from "@rouge-kit/react";
import { passwordCalls, type PasswordCalls } from "@rouge-kit/react/password-call";
import { ownList, type AccountKeyboard } from "./accountsList.ts";
import { callService, type CallOptions, type ServiceMethod, type ServiceResult, type ServiceSocket } from "./serviceCall.ts";
import { countOf, fieldsOf, textOf } from "./serviceRead.ts";

/** Why nothing was done. `notAllowed`: not to this program, or not to this person (any more). `changed`: the
 *  account has changed since `revision`, or is gone: read again. `declined` means no administrator approved
 *  the desktop's question about app data. `wrong`, `early`: the password is wrong, or
 *  the next try comes too early (`seconds`). `lastAdministrator`: the computer would have none. `signedIn`:
 *  they are signed in. `value`: `field` cannot be set to that. Of a password: it is empty, over 1024 bytes
 *  or not UTF-8; of a new one also over 256 bytes, or of a recovery key's form. `taken`: the sign-in name is
 *  in use. `space`: there is no room for a new account. `memory`: not enough now to take the call, or to
 *  check a password; it can end any call, `change` too. `busy`: it is somebody else's turn, or the service
 *  has too many callers just now. `repair`: the account needs a repair first. `failed`: an error, with
 *  nothing left of the change. `notYet`: this service cannot do it yet; the account's `may` does not have it,
 *  and a page that goes by that does not offer it.
 *
 *  Wrong passwords given here are counted by themselves: after three, the next try waits 1 minute, then 5,
 *  15 and on. `seconds` says how long, with `wrong` and with `early`.
 *
 *  These come from here: `noPassword`, a field is empty; `notSame`, a new password and its repetition are not
 *  the same, or there is no repetition; `noService`, there is no such service; `notSent`, it could not be
 *  asked; `other`, a refusal that this file does not know. */
export type AccountRefusal =
  | "notAllowed" | "changed" | "declined" | "wrong" | "early" | "lastAdministrator" | "signedIn" | "value" | "taken" | "space" | "memory" | "busy"
  | "repair" | "failed" | "notYet" | "noPassword" | "notSame" | "noService" | "notSent" | "other";

export type AccountNotDone =
  | {
      readonly kind: "refused";
      readonly reason: AccountRefusal;
      /** With `value` and `taken`, the parameter it is about, by its name in the call here. */
      readonly field?: string;
      /** How long until the next try of a password. */
      readonly seconds?: number;
    }
  /** It may or may not have been done: the service does not know, or the connection closed without an answer.
   *  Read again. Never ask again by itself. */
  | { readonly kind: "notKnown" };

/** `revision` is the result of this request. The list may already show a later change. */
export type AccountChange = { readonly kind: "done"; readonly revision: number } | AccountNotDone;

export type AccountRemoval = { readonly kind: "done" } | AccountNotDone;

/** `id` is the new account's, as in the list. */
export type AccountAddition = { readonly kind: "done"; readonly id: string } | AccountNotDone;

interface Edits {
  /** 1 to 256 characters, none a control character or a colon. */
  readonly displayName: string;
  /** Such as `de_CH.UTF-8`, or `"computer"` for the computer's again. */
  readonly language: string;
  /** Up to eight after a language of one's own, in order. Give [] to clear them. */
  readonly moreLanguages: readonly string[];
  /** The locale of numbers, dates and paper, or "language" to follow the language again. */
  readonly formats: string;
  /** Or `"computer"` for the computer's again. */
  readonly keyboard: AccountKeyboard | "computer";
}

/** Name at least one change to one's own account. What is left out stays as it is. */
export type AccountEdit = { readonly revision: number } & {
  [K in keyof Edits]: Pick<Edits, K> & Partial<Omit<Edits, K>>;
}[keyof Edits];

export interface AccountsService {
  /** Changes one's own name, languages, formats or keyboard without a password. Rejects an empty edit. */
  readonly change: (edit: AccountEdit, options?: CallOptions) => Promise<AccountChange>;
  /** Give the target account, the revision shown and the desired value. Turning it on needs that
   *  revision. Turning it off works even if the revision has changed. No password goes in this call. */
  readonly setAppDataChanges: (
    change: { readonly id: string; readonly revision: number; readonly hasAppDataChanges: boolean },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Changes one's own password. `password` is the one until now. */
  readonly setPassword: (
    change: { readonly revision: number; readonly password: Password; readonly newPassword: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Removes one's own account. **`done` says that the removal has begun, not that it is over:** then the
   *  sign-in screen comes and the session ends. Show "Removing your account…", and leave the window open until
   *  it does. `lastAdministrator`: the computer would have none. */
  readonly removeOwn: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<AccountRemoval>;
  /** An administrator removes another's account and everything in it, which can take minutes. `password` is
   *  the administrator's own. `isSignedIn` is what the page showed as the person pressed, whose words said
   *  whether that session ends with it: a page that reads it from the list at the press defeats this. */
  readonly remove: (
    account: { readonly password: Password; readonly id: string; readonly revision: number; readonly isSignedIn: boolean },
    options?: CallOptions,
  ) => Promise<AccountRemoval>;
  /** An administrator makes any account one, or no longer one, their own too. */
  readonly setAdministrator: (
    change: { readonly password: Password; readonly id: string; readonly revision: number; readonly isAdministrator: boolean },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** An administrator adds an account. `firstPassword` opens it the first time, and is typed twice. */
  readonly add: (
    account: {
      readonly password: Password;
      readonly signInName: string;
      readonly displayName: string;
      readonly firstPassword: Password;
      readonly isAdministrator: boolean;
    },
    options?: CallOptions,
  ) => Promise<AccountAddition>;
}

const NAME = "com.rougeos.Accounts";
const REASONS: Readonly<Record<string, AccountRefusal>> = {
  not_allowed: "notAllowed",
  changed: "changed",
  declined: "declined",
  wrong: "wrong",
  early: "early",
  last_administrator: "lastAdministrator",
  signed_in: "signedIn",
  value: "value",
  taken: "taken",
  space: "space",
  memory: "memory",
  busy: "busy",
  repair: "repair",
  failed: "failed",
};

/** The service's parameters that we call otherwise, for the `field` of a refusal. */
const NAMES: Readonly<Record<string, string>> = {
  app_data_changes: "hasAppDataChanges",
  more_languages: "moreLanguages",
  display_name: "displayName", new_password: "newPassword", first_password: "firstPassword", name: "signInName",
};

/** The calls, to the service at `socket`. `passwords` sends those that take one, and only the service's own
 *  address is on its list; a stand-in has none, and is sent the handles, which say no more than whether
 *  something was typed. `afterCall` resolves once the list has been read again, or has been waited for long
 *  enough. For the package and its stand-in: an app takes `accountsService`. */
export function accountsServiceOver(
  socket: ServiceSocket, passwords: PasswordCalls | undefined, afterCall: () => Promise<void>,
): AccountsService {
  const service = { interface: NAME, socket };
  const method = <R>(name: string, read: (answer: unknown) => R, sender?: PasswordCalls): ServiceMethod<object, R> =>
    ({ service, method: name, read, timeoutMs: Infinity, passwords: sender });
  const revisionOf = (answer: unknown) => ({ revision: countOf(fieldsOf(answer).revision) });
  const nothing = () => ({});

  const change = method("Change", revisionOf);
  const setAppDataChanges = method("SetAppDataChanges", revisionOf);
  const setPassword = method("SetPassword", revisionOf, passwords);
  const removeOwn = method("RemoveOwn", nothing, passwords);
  const remove = method("Remove", nothing, passwords);
  const setAdministrator = method("SetAdministrator", revisionOf, passwords);
  const add = method("Add", (answer) => ({ id: textOf(fieldsOf(answer).account) }), passwords);

  const ask = async <R extends object>(called: ServiceMethod<object, R>, parameters: object, options?: CallOptions) => {
    const end = asEnd(await callService(called, parameters, options));
    await afterCall();
    return end;
  };

  return {
    change: async ({ revision, displayName, language, moreLanguages, formats, keyboard }, options) => {
      if ([displayName, language, moreLanguages, formats, keyboard].every((value) => value === undefined)) {
        throw new Error("change: nothing is named");
      }
      return ask(change, {
        revision,
        display_name: displayName,
        language: language === "computer" ? "" : language,
        more_languages: moreLanguages,
        formats: formats === "language" ? "" : formats,
        keyboard: keyboard === "computer" ? { layout: "", variant: "" } : keyboard,
      }, options);
    },
    setAppDataChanges: ({ id, revision, hasAppDataChanges }, options) =>
      ask(setAppDataChanges, { account: id, revision, app_data_changes: hasAppDataChanges }, options),
    setPassword: ({ revision, password, newPassword }, options) =>
      ask(setPassword, { revision, password, new_password: newPassword }, options),
    // Done, the removal has only begun: there is nothing new to read, and the session is about to end.
    removeOwn: async ({ revision, password }, options) => {
      const end = asEnd(await callService(removeOwn, { revision, password }, options));
      if (end.kind !== "done") await afterCall();
      return end;
    },
    remove: ({ password, id, revision, isSignedIn }, options) =>
      ask(remove, { password, account: id, revision, signed_in: isSignedIn }, options),
    setAdministrator: ({ password, id, revision, isAdministrator }, options) =>
      ask(setAdministrator, { password, account: id, revision, administrator: isAdministrator }, options),
    add: ({ password, signInName, displayName, firstPassword, isAdministrator }, options) => ask(add, {
      password, name: signInName, display_name: displayName, first_password: firstPassword, administrator: isAdministrator,
    }, options),
  };
}

export const accountsService: AccountsService = accountsServiceOver(
  { path: "/run/rouge/accounts-ask" }, passwordCalls, ownList.reread,
);

/** The errors that say that nothing was done: the service's own, and those of its protocol for a call that it
 *  does not have. Any other error is one that this file does not know, so nor is what became of the change. */
const NOT_DONE: Readonly<Record<string, AccountRefusal>> = {
  [`${NAME}.NotYet`]: "notYet",
  [`${NAME}.BadRequest`]: "other",
  "org.varlink.service.InterfaceNotFound": "noService",
  "org.varlink.service.MethodNotFound": "notYet",
  "org.varlink.service.MethodNotImplemented": "notYet",
};

/** What a table has for a word of the service's, and nothing for one like `constructor`, which every object
 *  has. */
function own<T>(table: Readonly<Record<string, T>>, word: unknown): T | undefined {
  return typeof word === "string" && Object.hasOwn(table, word) ? table[word] : undefined;
}

function asEnd<R extends object>(result: ServiceResult<R>): ({ readonly kind: "done" } & R) | AccountNotDone {
  switch (result.kind) {
    case "done": return { ...result.value, kind: "done" };
    case "failed": {
      if (result.error !== `${NAME}.Refused`) {
        const reason = own(NOT_DONE, result.error);
        return reason ? { kind: "refused", reason } : { kind: "notKnown" };
      }
      const { reason, field, seconds } = result.parameters;
      return {
        kind: "refused",
        reason: own(REASONS, reason) ?? "other",
        ...(typeof field === "string" && { field: own(NAMES, field) ?? field }),
        ...(typeof seconds === "number" && { seconds }),
      };
    }
    case "notSent": {
      const { reason } = result;
      const isOurs = reason === "noPassword" || reason === "notSame" || reason === "noService" || reason === "notAllowed" || reason === "busy";
      return { kind: "refused", reason: isOurs ? reason : "notSent" };
    }
    default: return { kind: "notKnown" };
  }
}
