// The computer's accounts, as the accounts service writes them for each person who is signed in
// (T1813, os/accounts/com.rougeos.Accounts.varlink, "The file"): an administrator's file has everybody,
// anyone else's their own account alone. It is read here, followed as stateFile.ts says, and one
// watch serves every window of an app (family.ts).
//
// What a screen shows is this, never what a call said: the service writes the file before it answers.
//
// The file is taken whole or not at all. One that is missing, cannot be read, is of another version or
// does not keep the service's form is `unknown`, and the rows before it go with it: never an empty
// list, and never the old one. A field or a word in `may` that is not known here is passed over.
//
// The names are people's: they are in no log line and no error. What an account's own events say of
// somebody else's name is also cleaned and cut short, as a name from a service is.
import { countOf, fieldsOf, listOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { followStateFile, reread, type FollowedState, type StateReading } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";
import type { AccountPlace } from "./firstAccountOperation.ts";

/** What the reader may do with an account. `remove` is of one's own on the reader's own account, and of
 *  the other's on theirs. */
export type AccountAction =
  | "change" | "setPassword" | "newRecoveryKey" | "remove" | "setAdministrator" | "setAppDataChanges"
  /** Of one's own: `protect` or `unprotect`, whichever changes `hasAdvancedProtection`. */
  | "setAdvancedProtection"
  /** Of one's own: `turnOnDevMode` or `turnOffDevMode`, whichever changes `hasDevMode`. */
  | "setDevMode"
  /** Of another's: `resetPassword`. Its absence says nothing about their advanced protection. */
  | "resetPassword";

export interface Account {
  /** Stays with the account for life, and is never given again. A sign-in name can be. */
  readonly id: string;
  /** Another with each change of this account. A call sends the one the person was looking at. */
  readonly revision: number;
  readonly signInName: string;
  /** What a person typed: to show as plain text on one line, as it is. Undefined: not known until
   *  they sign in the next time. */
  readonly displayName: string | undefined;
  readonly isAdministrator: boolean;
  /** Whether this person can change their own app data in Files. Older systems omit it, meaning off. */
  readonly hasAppDataChanges: boolean;
  /** Whether the reader may switch this row to the opposite value. */
  readonly maySwitchAppDataChanges: boolean;
  /** Undefined: not known. */
  readonly isSignedIn: boolean | undefined;
  readonly may: readonly AccountAction[];
  /** This person has to sign in once before they can become an administrator, or, where they are one,
   *  before they can take the reader's place. Never true of the reader's own account. */
  readonly needsSignIn: boolean;
}

/** As the computer's own is named: layout `ch` with variant `fr`; two layouts are `us,ch`. */
export interface AccountKeyboard {
  readonly layout: string;
  readonly variant: string;
}

/** The person's own answers about privacy, each on its own: on, off, or undefined for never answered.
 *  Never answered is kept apart from off here; whoever acts on an answer treats it as off. These are
 *  private: they go in no log line and no error. */
export interface AccountPrivacy {
  /** Apps that are allowed may know roughly where the computer is. */
  readonly isLocationOn: boolean | undefined;
  /** Usage data may be sent. */
  readonly isUsageDataOn: boolean | undefined;
  /** Error reports may be sent. */
  readonly areErrorReportsOn: boolean | undefined;
  /** The city that the person chose by hand. Never there with location on. */
  readonly place: AccountPlace | undefined;
}

/** What happened to an account. `ownPassword`: a password of one's own was set, with the one before, in the
 *  place of one that an administrator had or may have had. `privacyChanged`: their privacy answers or city.
 *  It is for the list of what happened, never for an alert or a notice. `unknown`: something that this app
 *  does not know, to say as "Something about your account changed." */
export type AccountEventKind =
  | "passwordByAdministrator" | "passwordByAdministratorBegun" | "passwordByRecoveryKey" | "passwordByRepair"
  | "ownPassword" | "recoveryKeyUsed" | "newRecoveryKey" | "protectionOn" | "protectionOff" | "protectionByRepair" | "privacyChanged" | "unknown";

/** Somebody else, as they were called then: to show as plain text. Without `displayName`, show
 *  `signInName`. */
export interface AccountPerson {
  readonly signInName: string;
  readonly displayName: string | undefined;
}

export interface AccountEvent {
  readonly what: AccountEventKind;
  /** Seconds since 1970, by the computer's clock. */
  readonly time: number;
  /** To show without being asked, for as long as it is so. Nothing marks one as read. Never true of
   *  `privacyChanged`. */
  readonly isNew: boolean;
  /** Who did it. Undefined: the person, or whoever had their password or key. */
  readonly by: AccountPerson | undefined;
}

/** How often one thing happened, also the times that `events` has no more. */
export interface AccountEventCount {
  readonly what: AccountEventKind;
  readonly count: number;
  /** When it last did, in seconds since 1970. */
  readonly time: number;
}

/** The reader's own account. */
export interface OwnAccount extends Account {
  /** What is saved, such as `fr_CH.UTF-8`. Undefined: the computer's holds. A new one holds from the
   *  next sign-in. */
  readonly language: string | undefined;
  /** The languages after the saved one, in order. An older list gives none. */
  readonly moreLanguages: readonly string[];
  /** The locale of numbers, dates and paper. Undefined follows the language. */
  readonly formats: string | undefined;
  /** What is saved. Undefined: the computer's holds. */
  readonly keyboard: AccountKeyboard | undefined;
  /** Each answer undefined on a system from before them. */
  readonly privacy: AccountPrivacy;
  /** The system made this account and its person has not finished their personal setup. A list that could
   *  not be read is `unknown`, which says neither: end nothing and skip nothing then. */
  readonly isPersonalSetupDue: boolean;
  /** An administrator typed this account's password, or was shown it, and it is the password still.
   *  Undefined: the computer cannot say, which is not "no". */
  readonly isPasswordKnownToAdministrator: boolean | undefined;
  /** The same of its recovery key, each apart from the other. */
  readonly isRecoveryKeyKnownToAdministrator: boolean | undefined;
  /** True: nobody can give this person a new password, so with password and recovery key lost their files
   *  are too. Undefined: the account is an administrator's, which has no such switch, or the system does
   *  not say. */
  readonly hasAdvancedProtection: boolean | undefined;
  /** Dev mode, in an administrator's account. Undefined: this account has none, as on an older system or where
   *  it is no administrator's: show no switch. Only a list that is `unknown` leaves open whether it is on. */
  readonly hasDevMode: boolean | undefined;
  /** The last first. **It is this person's own:** an app shows it, and `eventCounts`, nowhere but on their
   *  own page, and puts neither in a log or in a notice that others see. */
  readonly events: readonly AccountEvent[];
  readonly eventCounts: readonly AccountEventCount[];
  /** Why this administrator cannot give anybody a new password yet. `ownKeys`: another administrator
   *  knows their password or recovery key, or may; they can make nobody an administrator either (`add` with
   *  the right, `setAdministrator`). `anotherAdministrator`: one of the others has to add, remove or change
   *  an account with their password once; a sign-in is not enough. Undefined: nothing is waited for. */
  readonly resetWaitsFor: "ownKeys" | "anotherAdministrator" | "unknown" | undefined;
}

export interface AccountList {
  readonly own: OwnAccount;
  /** By sign-in name. Nobody for a reader who is no administrator. */
  readonly others: readonly Account[];
  /** False: somebody may be missing. */
  readonly isComplete: boolean;
  /** Whether the reader may add an account. */
  readonly canAdd: boolean;
}

const VERSION = 1;
const MAX_FILE = 1024 * 1024;

const ACTIONS: Readonly<Record<string, AccountAction>> = {
  change: "change", password: "setPassword", recovery_key: "newRecoveryKey", remove: "remove", administrator: "setAdministrator",
  app_data_changes: "setAppDataChanges", advanced_protection: "setAdvancedProtection", reset_password: "resetPassword",
  dev_mode: "setDevMode",
};

const EVENTS: Readonly<Record<string, AccountEventKind>> = {
  password_by_administrator: "passwordByAdministrator", password_by_recovery_key: "passwordByRecoveryKey",
  password_by_administrator_begun: "passwordByAdministratorBegun", protection_by_repair: "protectionByRepair",
  password_by_repair: "passwordByRepair", own_password: "ownPassword", recovery_key_used: "recoveryKeyUsed", new_recovery_key: "newRecoveryKey",
  protection_on: "protectionOn", protection_off: "protectionOff", privacy_changed: "privacyChanged",
};

const WAITS: Readonly<Record<string, "ownKeys" | "anotherAdministrator">> = {
  own_keys: "ownKeys", another_administrator: "anotherAdministrator",
};

const MAX_NAME = 256;

const optional = <T>(v: unknown, read: (v: unknown) => T): T | undefined => (v === undefined ? undefined : read(v));

function readKeyboard(v: unknown): AccountKeyboard {
  const o = fieldsOf(v);
  return { layout: textOf(o.layout), variant: textOf(o.variant) };
}

function readPlace(v: unknown): AccountPlace {
  const o = fieldsOf(v);
  const degrees = (value: unknown) => {
    if (typeof value !== "number") throw new Error("not a number");
    return value;
  };
  return { city: countOf(o.city), name: textOf(o.name), latitude: degrees(o.latitude), longitude: degrees(o.longitude) };
}

function readPrivacy(v: unknown): AccountPrivacy {
  const o = v === undefined ? {} : fieldsOf(v);
  return {
    isLocationOn: optional(o.location, truthOf),
    isUsageDataOn: optional(o.usage, truthOf),
    areErrorReportsOn: optional(o.errors, truthOf),
    place: optional(o.place, readPlace),
  };
}

function readAccount(o: Fields, words: readonly string[]): Account {
  const may = words.filter((word) => Object.hasOwn(ACTIONS, word)).map((word) => ACTIONS[word]);
  return {
    id: textOf(o.account),
    revision: countOf(o.revision),
    signInName: textOf(o.name),
    displayName: optional(o.display_name, textOf),
    isAdministrator: truthOf(o.administrator),
    hasAppDataChanges: optional(o.app_data_changes, truthOf) ?? false,
    maySwitchAppDataChanges: may.includes("setAppDataChanges"),
    isSignedIn: optional(o.signed_in, truthOf),
    may,
    needsSignIn: optional(o.needs_sign_in, truthOf) ?? false,
  };
}

/** `table`'s word for `v`, and `unknown` for one it does not have, `constructor` too. */
function wordOf<T>(table: Readonly<Record<string, T>>, v: unknown): T | "unknown" {
  const word = textOf(v);
  return Object.hasOwn(table, word) ? table[word]! : "unknown";
}

/** Without controls and the characters that turn the direction of writing, and no longer than a name is. */
function nameOf(v: unknown): string {
  const name = textOf(v).replace(/[\p{Cc}\u2028\u2029\u202a-\u202e\u2066-\u2069]/gu, "");
  return [...name].slice(0, MAX_NAME).join("");
}

function readPerson(v: unknown): AccountPerson {
  const o = fieldsOf(v);
  return { signInName: nameOf(o.name), displayName: optional(o.display_name, nameOf) || undefined };
}

// A time is whatever the computer's clock said, also before 1970. One that is no whole number leaves out
// its own line, never the list.
const isTime = (v: unknown): v is number => Number.isSafeInteger(v);

function readEvent(v: unknown): AccountEvent[] {
  const o = fieldsOf(v);
  if (!isTime(o.time)) return [];
  const what = wordOf(EVENTS, o.what);
  // The service counts it as new like any other, for some sign-ins. No reader is to be alerted by it.
  const isNew = truthOf(o.new) && what !== "privacyChanged";
  return [{ what, time: o.time, isNew, by: optional(o.by, readPerson) }];
}

function readEventCount(v: unknown): AccountEventCount[] {
  const o = fieldsOf(v);
  return isTime(o.last) ? [{ what: wordOf(EVENTS, o.what), count: countOf(o.count), time: o.last }] : [];
}

/** What the reader's own row says an administrator knows. Absent: nothing. `unknown`, or a word not
 *  known here, leaves open whatever is not named. */
function readKnownToAdministrator(v: unknown) {
  const known = optional(v, (words) => listOf(words, textOf)) ?? [];
  const isLeftOpen = known.some((word) => word !== "password" && word !== "recovery_key");
  const isKnown = (word: string) => (known.includes(word) ? true : isLeftOpen ? undefined : false);
  return { isPasswordKnownToAdministrator: isKnown("password"), isRecoveryKeyKnownToAdministrator: isKnown("recovery_key") };
}

function readRow(v: unknown) {
  const o = fieldsOf(v);
  const words = listOf(o.may, textOf);
  return { o, words, isOwn: truthOf(o.own), account: readAccount(o, words) };
}

/** The file's text as a list. It throws at what is not one, a version not known here included. */
export function readAccountList(text: string): AccountList {
  const o = fieldsOf(JSON.parse(text));
  if (o.version !== VERSION) throw new Error("another version");
  const rows = listOf(o.accounts, readRow);
  if (new Set(rows.map((row) => row.account.id)).size !== rows.length) throw new Error("an account twice");
  const [own, second] = rows.filter((row) => row.isOwn);
  if (own === undefined || second !== undefined) throw new Error("not one account of the reader's own");
  return {
    own: {
      ...own.account,
      language: optional(own.o.language, textOf),
      moreLanguages: optional(own.o.more_languages, (value) => listOf(value, textOf)) ?? [],
      formats: optional(own.o.formats, textOf),
      keyboard: optional(own.o.keyboard, readKeyboard),
      privacy: readPrivacy(own.o.privacy),
      // A word that is not known here is as if the field were not there.
      isPersonalSetupDue: optional(own.o.personal_setup, textOf) === "due",
      ...readKnownToAdministrator(own.o.known_to_administrator),
      hasAdvancedProtection: optional(own.o.advanced_protection, truthOf),
      hasDevMode: optional(own.o.dev_mode, truthOf),
      events: optional(own.o.events, (value) => listOf(value, readEvent).flat()) ?? [],
      eventCounts: optional(own.o.event_counts, (value) => listOf(value, readEventCount).flat()) ?? [],
      resetWaitsFor: optional(own.o.reset_waits_for, (value) => wordOf(WAITS, value)),
    },
    others: rows.filter((row) => row !== own).map((row) => row.account),
    isComplete: truthOf(o.complete),
    // `add` is about the computer, and said on the reader's own row.
    canAdd: own.words.includes("add"),
  };
}

export type AccountReading = StateReading<AccountList>;

export interface Accounts {
  /** `noService`: there is no accounts service here. It and `unknown` both mean that no row is shown. */
  readonly list: OwnSource<AccountList>;
  /** Read again immediately. Unknown if the watch is gone or the check failed, timed out or was superseded. */
  readonly read: () => Promise<AccountReading>;
}

export interface ListAt extends Accounts {
  /** `reread` of what watches the list (stateFile.ts). For the calls (accountsService.ts). */
  readonly reread: () => Promise<void>;
}

// As in family.ts, every window watching the same file shares one observer.
const following = new Map<string, FollowedState<AccountList>>();

export function listAt(file: string): ListAt {
  return {
    list: {
      family: `accounts ${file}`,
      name: "accounts.list",
      observe: (onValue, onNoService, onUnknown) => {
        const followed = followStateFile({ file, maxBytes: MAX_FILE, read: readAccountList }, onValue, onNoService, onUnknown);
        following.set(file, followed);
        return () => {
          following.delete(file);
          followed.end();
        };
      },
    },
    read: () => following.get(file)?.readNow() ?? Promise.resolve({ kind: "unknown" }),
    reread: async () => {
      const followed = following.get(file);
      await reread(followed ? [followed] : []);
    },
  };
}

/** The accounts as `file` lists them: for a test, a stand-in's (`startFakeAccounts`). An app takes
 *  `accounts`. */
export function accountsAt(file: string): Accounts {
  const { list, read } = listAt(file);
  return { list, read };
}

/** The list of the person the app runs as, with what `accountsService` reads it again by. */
export const ownList: ListAt = listAt(`/run/rouge/accounts-list/${process.getuid?.()}.json`);

export const accounts: Accounts = { list: ownList.list, read: ownList.read };
