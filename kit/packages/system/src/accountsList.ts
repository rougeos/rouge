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
// The names are people's: they are in no log line and no error.
import { countOf, fieldsOf, listOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { followStateFile, reread, type FollowedState, type StateReading } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

/** What the reader may do with an account. `remove` is of one's own on the reader's own account, and of
 *  the other's on theirs. */
export type AccountAction = "change" | "setPassword" | "newRecoveryKey" | "remove" | "setAdministrator" | "setAppDataChanges";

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
}

/** As the computer's own is named: layout `ch` with variant `fr`; two layouts are `us,ch`. */
export interface AccountKeyboard {
  readonly layout: string;
  readonly variant: string;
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
  /** False: nobody has confirmed yet that they have the recovery key. Undefined: not said. */
  readonly isRecoveryKeySeen: boolean | undefined;
  /** An administrator typed this account's password, or was shown it, and it is the password still.
   *  Undefined: the computer cannot say, which is not "no". */
  readonly isPasswordKnownToAdministrator: boolean | undefined;
  /** The same of its recovery key, each apart from the other. */
  readonly isRecoveryKeyKnownToAdministrator: boolean | undefined;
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
  app_data_changes: "setAppDataChanges",
};

const optional = <T>(v: unknown, read: (v: unknown) => T): T | undefined => (v === undefined ? undefined : read(v));

function readKeyboard(v: unknown): AccountKeyboard {
  const o = fieldsOf(v);
  return { layout: textOf(o.layout), variant: textOf(o.variant) };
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
  };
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
      isRecoveryKeySeen: optional(own.o.recovery_key_seen, truthOf),
      ...readKnownToAdministrator(own.o.known_to_administrator),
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
