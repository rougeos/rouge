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
import { RecoveryKey } from "@rouge-kit/react/recovery-key";
import { ownList, type AccountKeyboard } from "./accountsList.ts";
import { privacyForService, type AccountPlace } from "./firstAccountOperation.ts";
import { callService, callServiceHolding, type CallOptions, type ServiceMethod, type ServiceResult, type ServiceSocket } from "./serviceCall.ts";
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
 *  and a page that goes by that does not offer it. `lapsed`: the recovery key's offer had ended before it was
 *  confirmed, and the key opens nothing.
 *
 *  Of advanced protection and a new password from an administrator: `protected`, nobody can give this person
 *  a new password (`resetPassword`: only their own recovery key helps), or it is on already (`protect`:
 *  read again). `ownKeys`, `anotherAdministrator`: as `resetWaitsFor` in the list; the first also of `add`
 *  and `setAdministrator` where somebody is to become an administrator, the second also of `remove` and
 *  `setAdministrator`, where the person on the page is the one to add, remove or change an account with
 *  their password first. `ownPassword`: an administrator knows the password, or may, so set one of
 *  one's own first. `needsSignIn`: the person of `accountId` has to sign in once first.
 *
 *  Of `change`: `locationOn`, a city was given while location is on; turn it off in the same call, or leave
 *  the city. `notYet` there with `privacy` or `isPersonalSetupDue`: a system from before them.
 *
 *  Wrong passwords given here are counted by themselves: after three, the next try waits 1 minute, then 5,
 *  15 and on. `seconds` says how long, with `wrong` and with `early`.
 *
 *  These come from here: `notShown`, `confirm` of a recovery key that has not been drawn; `noPassword`, a field is empty; `notSame`, a new password and its repetition are not
 *  the same, or there is no repetition; `noService`, there is no such service; `notSent`, it could not be
 *  asked; `other`, a refusal that this file does not know. */
export type AccountRefusal =
  | "notAllowed" | "changed" | "declined" | "wrong" | "early" | "lastAdministrator" | "signedIn" | "value" | "taken" | "space" | "memory" | "busy"
  | "repair" | "failed" | "notYet" | "lapsed" | "protected" | "ownKeys" | "anotherAdministrator" | "ownPassword" | "needsSignIn"
  | "locationOn" | "notShown" | "noPassword" | "notSame" | "noService" | "notSent" | "other";

export type AccountNotDone =
  | {
      readonly kind: "refused";
      readonly reason: AccountRefusal;
      /** With `value` and `taken`, the parameter it is about, by its name in the call here. */
      readonly field?: string;
      /** How long until the next try of a password. */
      readonly seconds?: number;
      /** With `needsSignIn`, whose sign-in is waited for, by the list's `id`: it can be another account than
       *  the one the call was about. */
      readonly accountId?: string;
    }
  /** It may or may not have been done: the service does not know, or the connection closed without an answer.
   *  Read again. Never ask again by itself. */
  | { readonly kind: "notKnown" };

/** `revision` is the result of this request. The list may already show a later change. */
export type AccountChange = { readonly kind: "done"; readonly revision: number } | AccountNotDone;

export type AccountRemoval = { readonly kind: "done" } | AccountNotDone;

/** `id` is the new account's, as in the list. */
export type AccountAddition = { readonly kind: "done"; readonly id: string } | AccountNotDone;

/** A new recovery key, before it counts. **Nothing has changed until `confirm`.** Show `recoveryKey` with
 *  `RecoveryKeyText`, and call `confirm` once the person says that it is kept. Call `leave` when the page that
 *  shows it goes.
 *
 *  The app never has the key: the framework reads it from the service's answer and draws it (T1984). It is
 *  wiped by `confirm`'s end, by `leave`, when the offer lapses, and when what shows it leaves the tree.
 *
 *  **Only Settings, which comes with the system, asks for a key.** */
export interface RecoveryKeyOffer<Done> {
  readonly kind: "key";
  readonly recoveryKey: RecoveryKey;
  /** Somebody keeps the key. It is sent once: a second call gives the end of the first. `notKnown`: it may
   *  have been done. Read the list, and ask for nothing again by itself. Before the key has been drawn it is
   *  `notShown`, and nothing is sent: nobody can have kept a key that was never on screen. */
  readonly confirm: () => Promise<Done>;
  /** Gives the key up: nothing changes. After `confirm`, it does nothing. */
  readonly leave: () => void;
  /** Resolves if the service ends the offer before `confirm` or `leave`: after 30 minutes, or as it stops.
   *  Nothing has changed, and `confirm` is then refused as `lapsed`. */
  readonly lapsed: Promise<void>;
}

/** The answers to change: what is left out stays, and none goes back to never answered. Turning location
 *  on takes the saved city away by itself. `place: "none"` takes it away alone. */
export type AccountPrivacyEdit = {
  readonly isUsageDataOn?: boolean;
  readonly areErrorReportsOn?: boolean;
} & (
  | { readonly isLocationOn: true; readonly place?: never }
  | { readonly isLocationOn?: false; readonly place?: AccountPlace | "none" }
);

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
  readonly privacy: AccountPrivacyEdit;
  /** `false` ends the personal setup. Nothing can ask for it again. */
  readonly isPersonalSetupDue: false;
}

/** Name at least one change to one's own account. What is left out stays as it is. */
export type AccountEdit = { readonly revision: number } & {
  [K in keyof Edits]: Pick<Edits, K> & Partial<Omit<Edits, K>>;
}[keyof Edits];

export interface AccountsService {
  /** Changes one's own name, languages, formats, keyboard or privacy answers, or ends one's personal setup,
   *  without a password. Rejects an empty edit. */
  readonly change: (edit: AccountEdit, options?: CallOptions) => Promise<AccountChange>;
  /** Give the target account, the revision shown and the desired value. Turning it on needs that
   *  revision. Turning it off works even if the revision has changed. No password goes in this call. */
  readonly setAppDataChanges: (
    change: { readonly id: string; readonly revision: number; readonly hasAppDataChanges: boolean },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Changes one's own password. `password` is the one until now, or the recovery key where the password was
   *  forgotten. */
  readonly setPassword: (
    change: { readonly revision: number; readonly password: Password; readonly newPassword: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Turns advanced protection on for one's own account: no administrator can give it a new password any
   *  more. It comes with a new recovery key, the only way back in: **nothing has changed until `confirm`**
   *  (`RecoveryKeyOffer`). `password` is the password; the recovery key does not do (`wrong`). An
   *  administrator has no such switch (`notAllowed`). One key at a time for each person: `busy` otherwise.
   *  For Settings alone: the key passes through the app's program. */
  readonly protect: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<RecoveryKeyOffer<AccountChange> | AccountNotDone>;
  /** Turns advanced protection off again. `password` is the password; the recovery key does not do. */
  readonly unprotect: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Turns dev mode on for one's own account, an administrator's (`notAllowed` for anybody else). `password`
   *  is the password, or the recovery key. `busy`: try again. `done` says that it is written, not that
   *  anything has started. */
  readonly turnOnDevMode: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Turns dev mode off again, at any revision and with no password. It goes off by itself when the account
   *  stops being an administrator's. */
  readonly turnOffDevMode: (account: { readonly revision: number }, options?: CallOptions) => Promise<AccountChange>;
  /** An administrator gives another person, who forgot theirs, a new password. `password` is the
   *  administrator's own; their recovery key does not do (`wrong`). The person's files, recovery key and
   *  open session stay, and they are asked to choose another. */
  readonly resetPassword: (
    change: { readonly password: Password; readonly id: string; readonly revision: number; readonly newPassword: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** A new recovery key of one's own. The old one counts until the new one is confirmed. One key at a time
   *  for each person: `busy` otherwise. For Settings alone: the key passes through the app's program
   *  (`RecoveryKeyOffer`). */
  readonly newRecoveryKey: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<RecoveryKeyOffer<AccountChange> | AccountNotDone>;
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
  /** An administrator adds an account. `firstPassword` opens it the first time, and is typed twice. The
   *  answer is the new person's recovery key, for the administrator to keep: **there is no account until
   *  `confirm`**. One key at a time for each person: `busy` otherwise. For Settings alone: the key passes
   *  through the app's program (`RecoveryKeyOffer`). */
  readonly add: (
    account: {
      readonly password: Password;
      readonly signInName: string;
      readonly displayName: string;
      readonly firstPassword: Password;
      readonly isAdministrator: boolean;
    },
    options?: CallOptions,
  ) => Promise<RecoveryKeyOffer<AccountAddition> | AccountNotDone>;
}

const NAME = "com.rougeos.Accounts";
/** How the service takes a city away. */
const NO_PLACE: AccountPlace = { city: 0, name: "", latitude: 0, longitude: 0 };

/** `privacy` as the service takes it, or undefined where it names nothing. */
function privacyEditFor(privacy: AccountPrivacyEdit) {
  const isTakingAway = privacy.place === "none";
  const answers = privacyForService({ ...privacy, place: privacy.place === "none" ? undefined : privacy.place });
  if (answers === "badPlace") return answers;
  if (!isTakingAway) return Object.keys(answers).length ? answers : undefined;
  if (answers.location === true) throw new Error("privacy: no city goes with this");
  return { ...answers, place: NO_PLACE };
}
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
  protected: "protected",
  own_keys: "ownKeys",
  another_administrator: "anotherAdministrator",
  own_password: "ownPassword",
  needs_sign_in: "needsSignIn",
};

/** The service's parameters that we call otherwise, for the `field` of a refusal. */
const NAMES: Readonly<Record<string, string>> = {
  app_data_changes: "hasAppDataChanges",
  account: "id", signed_in: "isSignedIn", administrator: "isAdministrator",
  more_languages: "moreLanguages", personal_setup: "isPersonalSetupDue",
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
  // The native part puts its number for the key in the key's place. The key itself is taken from a stand-in
  // alone, which has no native part to send its call.
  const keyOf = (answer: unknown) => {
    const key = fieldsOf(answer).recovery_key;
    return { recoveryKey: new RecoveryKey(passwords === undefined ? textOf(key) : countOf(key)) };
  };
  const add = method("Add", keyOf, passwords);
  const newRecoveryKey = method("NewRecoveryKey", keyOf, passwords);
  const protect = method("Protect", keyOf, passwords);
  const unprotect = method("Unprotect", revisionOf, passwords);
  const resetPassword = method("ResetPassword", revisionOf, passwords);
  const devModeOn = method("SetDevMode", revisionOf, passwords);
  // Off takes no password, and so goes over the socket like any other call.
  const devModeOff = method("SetDevMode", revisionOf);
  const confirmAddition = method("Confirm", (answer) => ({ id: textOf(fieldsOf(answer).account) }));
  const confirmKey = method("Confirm", revisionOf);

  const ask = async <R extends object>(called: ServiceMethod<object, R>, parameters: object, options?: CallOptions) => {
    const end = asEnd(await callService(called, parameters, options));
    await afterCall();
    return end;
  };

  /** A call that answers with a recovery key, which counts from `confirmation` on the same connection. */
  const offer = async <R extends object>(
    called: ServiceMethod<object, { readonly recoveryKey: RecoveryKey }>, parameters: object,
    confirmation: ServiceMethod<object, R>, options?: CallOptions,
  ): Promise<RecoveryKeyOffer<({ readonly kind: "done" } & R) | AccountNotDone> | AccountNotDone> => {
    const { result, held } = await callServiceHolding(called, parameters, options);
    if (result.kind !== "done" || !held) {
      const end = asEnd(result);
      if (result.kind === "done") result.value.recoveryKey.forget();
      await afterCall();
      // Done with no connection to confirm on cannot be: the key opens nothing.
      return end.kind === "done" ? { kind: "refused", reason: "lapsed" } : end;
    }
    const key = result.value.recoveryKey;
    const signal = options?.signal;
    let confirmed: Promise<({ readonly kind: "done" } & R) | AccountNotDone> | undefined;
    // The offer is its key: given up, ended by the service or no longer on screen, the key is wiped, and
    // with the key the offer ends.
    const forget = () => key.forget();
    const ended = () => {
      unsubscribe();
      signal?.removeEventListener("abort", forget);
      if (!confirmed) held.close();
    };
    const unsubscribe = key.subscribe(ended);
    signal?.addEventListener("abort", forget);
    // Wiped before anything listened, as by the app's code being loaded anew: nothing more will be said.
    if (key.isForgotten) ended();
    else if (signal?.aborted) forget();
    void held.lapsed.then(forget);
    const confirm = async () => {
      const second = await held.send(confirmation);
      const end = second.kind === "notSent" ? { kind: "refused", reason: "lapsed" } as const : asEnd(second);
      key.forget();
      await afterCall();
      return end;
    };
    return {
      kind: "key",
      recoveryKey: key,
      confirm: () => {
        if (confirmed) return confirmed;
        if (key.isForgotten) return Promise.resolve({ kind: "refused", reason: "lapsed" });
        if (!key.isShown) return Promise.resolve({ kind: "refused", reason: "notShown" });
        return (confirmed = confirm());
      },
      // Once the key is kept, the answer is waited for.
      leave: () => {
        if (!confirmed) forget();
      },
      lapsed: held.lapsed,
    };
  };

  return {
    change: async ({ revision, displayName, language, moreLanguages, formats, keyboard, privacy, isPersonalSetupDue }, options) => {
      if (isPersonalSetupDue !== undefined && isPersonalSetupDue !== false) {
        throw new Error("change: a personal setup can only be ended");
      }
      const answers = privacy && privacyEditFor(privacy);
      if ([displayName, language, moreLanguages, formats, keyboard, answers, isPersonalSetupDue].every((value) => value === undefined)) {
        throw new Error("change: nothing is named");
      }
      if (answers === "badPlace") return { kind: "refused", reason: "value", field: "privacy" };
      const result = await callService(change, {
        revision,
        display_name: displayName,
        language: language === "computer" ? "" : language,
        more_languages: moreLanguages,
        formats: formats === "language" ? "" : formats,
        keyboard: keyboard === "computer" ? { layout: "", variant: "" } : keyboard,
        privacy: answers,
        personal_setup: isPersonalSetupDue === false ? "" : undefined,
      }, options);
      await afterCall();
      // A service from before these two fields says that it cannot read the call, and has done nothing.
      const isWithNewFields = answers !== undefined || isPersonalSetupDue !== undefined;
      if (isWithNewFields && result.kind === "failed" && result.error === `${NAME}.BadRequest`) {
        return { kind: "refused", reason: "notYet" };
      }
      const end = asEnd(result);
      // The city's form was right, and the call leaves location as it is: what the service will not take
      // with it is location on.
      const isCityAlone = answers?.place !== undefined && answers.place.city > 0 && answers.location === undefined;
      return isCityAlone && end.kind === "refused" && end.reason === "value" && end.field === "privacy"
        ? { ...end, reason: "locationOn" }
        : end;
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
    newRecoveryKey: ({ revision, password }, options) => offer(newRecoveryKey, { revision, password }, confirmKey, options),
    protect: ({ revision, password }, options) => offer(protect, { revision, password }, confirmKey, options),
    unprotect: ({ revision, password }, options) => ask(unprotect, { revision, password }, options),
    turnOnDevMode: ({ revision, password }, options) => ask(devModeOn, { revision, dev_mode: true, password }, options),
    turnOffDevMode: ({ revision }, options) => ask(devModeOff, { revision, dev_mode: false }, options),
    resetPassword: ({ password, id, revision, newPassword }, options) =>
      ask(resetPassword, { password, account: id, revision, new_password: newPassword }, options),
    add: ({ password, signInName, displayName, firstPassword, isAdministrator }, options) => offer(add, {
      password, name: signInName, display_name: displayName, first_password: firstPassword, administrator: isAdministrator,
    }, confirmAddition, options),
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
      const { reason, field, seconds, account } = result.parameters;
      return {
        kind: "refused",
        reason: own(REASONS, reason) ?? "other",
        ...(typeof field === "string" && { field: own(NAMES, field) ?? field }),
        ...(typeof seconds === "number" && { seconds }),
        ...(typeof account === "string" && { accountId: account }),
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
