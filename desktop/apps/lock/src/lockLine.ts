// The compositor's line to this program (T2218; desktop/compositor/src/lock_program.rs says all of it).
// It tells the lock's whole state at each change, how many characters are typed and never which, and
// between the states what a key for the volume or a light has just made of it, and which key was pressed
// while the keys are its bar's (T2219). This program says that it has drawn a state, that its button for
// Return was pressed, at the sign-in screen which person was, and what of the bar's menu. There is no word
// that opens the screen, here or there.
//
// A state may have a question for a password in it, which stands over the open desktop: one for an
// administrator (T2380), or one whether it is really the person, which an app asks for (T2530). What is typed for
// that is a count here too, and nothing here can say yes to it.
//
// A line that is not understood is left out, and nothing is drawn for it: the compositor then has no
// answer, and shows its cover. Of several that come together the newest state alone is read, and the newest
// level. What the line says is never written to a log.
import { Socket } from "node:net";
import { log, shellLock } from "@rouge-kit/react/platform";
import type { SystemChange } from "@rouge-kit/shell-menubar/overlay";
import { cleaned } from "@rouge-kit/system";

//
// Types.
//

const STAGES = ["open", "locking", "locked", "opening"] as const;
const CHECKS = ["ready", "checking", "wrong", "wait", "cannot"] as const;
const STEPS = ["checking", "starting", "showing", null];
/** What a state has at the sign-in screen alone. (`why` may be on every screen.) */
const SIGN_IN = ["people", "chosen", "step"];

export type LockStage = (typeof STAGES)[number];

const STARTS = ["sleep", "restart", "shutDown"] as const;
const JOINS = ["goes", "failed"] as const;
const LEAVES = ["asks", "goes", "begun", "work", "people", "held", "failed"] as const;
const WHATS = ["restart", "shutDown", "forgetNetwork", "forgetDevice", "appData"] as const;
/** The sentences of the question whether it is them; `else`: the general one. */
const OWN_WHATS = ["reauthenticate", "unlock", "commandLine", "sshAgent", "else"] as const;
const SURE = ["catalogue", "appSays", "notKnown"] as const;
const WORDS = ["up", "down", "left", "right", "tab", "backtab", "return"] as const;

/** What can be started here without the password: the compositor's whole list. */
export type LockStart = (typeof STARTS)[number];

/** What was started here. `asks`: the question before apps are closed; `goes`: it is being done; `begun`, at the
 *  sign-in screen alone: the computer goes, and nobody can take that back; the others say why it came to
 *  nothing. */
export interface LockLeave {
  readonly what: LockStart;
  readonly is: (typeof LEAVES)[number];
  /** Apps were asked to close before it came to nothing. */
  readonly hasClosed: boolean;
  /** At the sign-in screen, where that is why it came to nothing. */
  readonly signedIn: LockSignedIn | undefined;
}

/** Who is signed in. */
export interface LockSignedIn {
  /** Those who are on the screen, in the order of the service that says it. */
  readonly people: readonly SignInPerson[];
  /** How many there are beside them, whom the screen does not know. */
  readonly others: number;
}

/** A key that is this program's, as it has a menu, a question or the bar; and that the menu, or the bar, has
 *  no keys any more. */
export type LockKey = (typeof WORDS)[number] | "menuClosed" | "barClosed";

/** How the password stands. `wait`: it was not checked, as `until` was still to come, or, with none, as
 *  the service is busy with another check; `cannot`: not now, by nothing the person did. */
export type LockCheck = (typeof CHECKS)[number];

const WAYS = { password_by_administrator: "administrator", password_by_recovery_key: "recoveryKey", password_by_repair: "repair" } as const;

/** How the password that counts now was set, for somebody who still types the one before. */
export interface PasswordSet {
  /** `administrator`: `by` says who. `unknown`: in a way that has no word here. */
  readonly how: (typeof WAYS)[keyof typeof WAYS] | "unknown";
  /** Seconds since 1970, by the computer's clock of that moment; undefined for what no clock says. */
  readonly time: number | undefined;
  /** The administrator's name, as they were called then. */
  readonly by: string | undefined;
}

/** Somebody in a list of people. */
export interface NamedPerson {
  /** The sign-in name. */
  readonly user: string;
  /** The full name, or the sign-in name where the service has none that can be seen. */
  readonly name: string;
  /** Another of them has the same name, for whoever reads it. */
  readonly isNameShared: boolean;
}

/** One of those who have an account. */
export interface SignInPerson extends NamedPerson {
  readonly isSignedIn: boolean;
  /** Their last session is still being ended. */
  readonly isSigningOut: boolean;
  /** Their last sign-out could not save everything. */
  readonly hasUnsaved: boolean;
}

/** What the sign-in screen has beside the lock's state (T2326). */
export interface SignIn {
  /** In the service's order. */
  readonly people: readonly SignInPerson[];
  /** The list has people, and says of each that they are signed out: no session is in front or behind. Not so
   *  where there is no list yet, or of anybody it says any other word. */
  readonly isNobodyIn: boolean;
  /** By the sign-in name; undefined: nobody. */
  readonly chosen: string | undefined;
  /** Somebody can sign in, so there is a field. */
  readonly hasField: boolean;
  /** With no field: Return brings the chosen person's own locked screen, as they are signed in. */
  readonly canContinue: boolean;
  /** The password was right, and the desktop starts. */
  readonly isStarting: boolean;
  /** Somebody signs in, or goes to their own locked screen: the computer is not to restart now. */
  readonly isBusy: boolean;
  /** The service's word for why the last try came to nothing, beside `cannot` and `wait`; `desktop`: it did
   *  not start. Any other word may come, and undefined where no reason was given. */
  readonly why: string | undefined;
}

/** The way to another person, where the account service knows one (T2315). */
export interface Between {
  /** What is typed counts, so there is a field. There is none on a screen that nobody picked, before a press
   *  on it or Escape, nor while a change runs. */
  readonly hasField: boolean;
  /** Somebody else can be asked for. */
  readonly hasOthers: boolean;
  /** Somebody else is asked for, and their screen is not there yet. `check` is `wait` once that takes long. */
  readonly isChanging: boolean;
  /** Beside `cannot` and `wait`, the service's word for why the last change came to nothing; undefined where
   *  it was the password, or no reason was given. */
  readonly why: string | undefined;
}

/** Who asks whether it is the person, and how sure the computer is of its name: `catalogue`, the signed catalogue
 *  has the app, and the line brings the catalogue's `name` for it; `appSays`, a name is the app's own word;
 *  `notKnown`, a program outside a sandbox. */
export interface AskingApp {
  /** The app's id; undefined for a program that nothing names. */
  readonly id: string | undefined;
  readonly sure: (typeof SURE)[number];
  readonly name: string | undefined;
}

/** A question that wants a password: an administrator's, or with an `app` the person's own. */
export interface AskedQuestion {
  /** Which one it is: no two have the same. */
  readonly number: string;
  /** The display that it is on, by name. */
  readonly screen: string;
  readonly what: (typeof WHATS)[number] | (typeof OWN_WHATS)[number];
  /** Undefined: it is a question for an administrator. */
  readonly app: AskingApp | undefined;
  /** It has the keys. False: they are another window's until it is pressed. Undefined until that is known. */
  readonly hasKeys: boolean | undefined;
  /** The name of the network or the device that is to be forgotten. */
  readonly thing: string | undefined;
  /** Who else is signed in, or who saved the network or paired the device; there may be nobody to name. */
  readonly people: readonly NamedPerson[];
  /** How many there are beside those. */
  readonly morePeople: number;
  /** Those who can say yes here: one or more. */
  readonly administrators: readonly NamedPerson[];
  /** How many there are beside those, who can do it from their own account. */
  readonly moreAdministrators: number;
  /** The place in `administrators` of the one whose password it wants. */
  readonly chosen: number;
  readonly typed: number;
  readonly isCapsLockOn: boolean;
  readonly check: LockCheck;
  /** As the lock's own. */
  readonly until: number | undefined;
  /** Beside `cannot`, the service's word for why. */
  readonly why: string | undefined;
  /** Those to type its password with. */
  readonly layouts: LockLayouts | undefined;
}

/** The keyboard layouts to choose from (T2485), the account's own first, by the same names. */
export interface LockLayouts {
  readonly names: readonly string[];
  /** The place of the one that is on. */
  readonly on: number;
}

export interface LockState {
  /** The state's number, for `sayDrawn`. */
  readonly number: number;
  readonly stage: LockStage;
  /** Nobody sees it, or the computer goes to sleep: the finished picture, with no time in it, and then
   *  nothing more. */
  readonly isResting: boolean;
  /** The screen comes and goes with a move. Not with reduced motion, nor where there is no graphics card: the
   *  compositor fades it then, in its place. */
  readonly hasMoves: boolean;
  /** This person has just signed in: their desktop is about to come to the front, or opens now. The picture is the
   *  one that the sign-in screen left, which the move then takes away (T2765). */
  readonly isArriving: boolean;
  /** The displays, by name: the main one first, which has the time and the person. */
  readonly screens: readonly string[];
  readonly typed: number;
  /** How many states so far had something typed, those that were left out too: a letter that is gone again
   *  before it is drawn has been typed all the same. */
  readonly typings: number;
  readonly isCapsLockOn: boolean;
  /** What the keyboard types with, by its name in the keyboard's data: "English (US)". */
  readonly layout: string;
  /** Undefined: there is that one alone. */
  readonly layouts: LockLayouts | undefined;
  readonly check: LockCheck;
  /** When the next password can be tried, in seconds since the computer started, its sleeps included. One
   *  that is past is a wait that is over: no line comes for that. */
  readonly until: number | undefined;
  /** Beside `wrong` alone, and where the account service said it. */
  readonly passwordSet: PasswordSet | undefined;
  readonly leave: LockLeave | undefined;
  /** A saved network that was chosen here is being joined, or could not be. */
  readonly join: (typeof JOINS)[number] | undefined;
  /** Undefined: this is a person's own locked screen. */
  readonly signIn: SignIn | undefined;
  /** Undefined: there is no way to another person. */
  readonly between: Between | undefined;
  /** Over the open desktop. */
  readonly question: AskedQuestion | undefined;
  /** While the screen reader is on: how often it has come on. What this screen has to be heard is then said,
   *  and all of it again as the number changes (heard.tsx). Undefined: it is off. */
  readonly readerTurn: number | undefined;
}

//
// Constants.
//

const VERSION = 1;
/** The bytes of a sentence to be said that the voice takes. With no control character in it, its line is
 *  within what the compositor takes of one, whatever it holds. */
const SAID_MOST = 1000;
/** The compositor tells of no more characters. */
const TYPED_MOST = 13;
/** In a state's text. (In a name the quotes would be escaped.) */
const IS_TYPED = /"typed":[1-9]/;
const IS_LEVEL = /"level":"/;
const IS_KEY = /^\{"(key|menu|bar)":"/;

//
// The line.
//

const listeners = new Set<(state: LockState) => void>();
const levelListeners = new Set<(change: SystemChange) => void>();
const keyListeners = new Set<(key: LockKey) => void>();
let state: LockState | undefined;
let typings = 0;
let socket: Socket | undefined;

const isCount = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;

/** What a state says was started here; undefined for nothing, or what is not understood. */
function leaveOf(value: unknown, signIn: SignIn | undefined): LockLeave | undefined {
  const { what, is, closed, people, others } = (value !== null && typeof value === "object" ? value : {}) as Record<string, unknown>;
  const isWhat = STARTS.find(s => s === what);
  const isIs = LEAVES.find(l => l === is);
  const signedIn = signIn && Array.isArray(people) && isCount(others) ? signedInOf(people, others, signIn) : undefined;
  return isWhat !== undefined && isIs !== undefined ? { what: isWhat, is: isIs, hasClosed: closed === true, signedIn } : undefined;
}

/** `users`: by the sign-in name. Who has left the screen since then is one of the others. */
function signedInOf(users: readonly unknown[], others: number, signIn: SignIn): LockSignedIn {
  const people = users.flatMap(user => signIn.people.find(p => p.user === user) ?? []);
  return { people, others: others + users.length - people.length };
}

/** Undefined for one alone, or what is not understood. */
function layoutsOf(value: unknown): LockLayouts | undefined {
  const { names, on } = (value !== null && typeof value === "object" ? value : {}) as Record<string, unknown>;
  return Array.isArray(names) && names.every(name => typeof name === "string") && isCount(on) && on < names.length ? { names, on } : undefined;
}

function keyOf({ key, menu, bar }: Record<string, unknown>): LockKey | undefined {
  return menu === "closed" ? "menuClosed" : bar === "closed" ? "barClosed" : WORDS.find(w => w === key);
}

const isTextOrNull = (v: unknown): v is string | null => v === null || typeof v === "string";

/** A person's full name as it is shown: on one line, and the sign-in name where nothing of it can be seen. */
export function nameOf(full: string | null | undefined, user: string): string {
  const name = cleaned(full ?? "").trim();
  return /[^\p{Z}\p{C}\p{DI}]/u.test(name) ? name : user;
}

/** The same for two names that are read as one: in letters of either case or width, whatever cannot be seen in them. */
const readAs = (name: string): string => name.normalize("NFKC").replace(/\p{DI}/gu, "").replace(/\s+/g, " ").toLowerCase();

/** What a line tells, beside a wrong password, of the one that counts. Undefined where it does not tell that one was
 *  set: the password was wrong all the same. */
function passwordSetOf({ check, password_set: set }: Record<string, unknown>): PasswordSet | undefined {
  const { what, time, by } = (set ?? {}) as Record<string, unknown>;
  if (check !== "wrong" || typeof what !== "string") {
    return undefined;
  }
  const { name, display_name: full } = (by ?? {}) as Record<string, unknown>;
  const whose = typeof name === "string" ? nameOf(typeof full === "string" ? full : undefined, name) : undefined;
  const way = Object.hasOwn(WAYS, what) ? WAYS[what as keyof typeof WAYS] : "unknown";
  // One who is not named is not made up.
  const how = way === "administrator" && whose === undefined ? "unknown" : way;
  return { how, time: isCount(time) ? time : undefined, by: how === "administrator" ? whose : undefined };
}

/** Which of these names is read as another of them. */
function sharedOf(people: readonly { readonly name: string }[]): readonly boolean[] {
  const names = new Map<string, number>();
  const read = people.map(p => readAs(p.name));
  read.forEach(name => names.set(name, (names.get(name) ?? 0) + 1));
  return read.map(name => names.get(name)! > 1);
}

function personOf(v: unknown): SignInPerson | undefined {
  const { user, name, state: session, unsaved } = (v ?? {}) as Record<string, unknown>;
  // (The service may say more of a session than the two that count here: whoever it says that of has a password.)
  return typeof user === "string" && isTextOrNull(name) && typeof session === "string" && typeof unsaved === "boolean"
    ? { user, name: nameOf(name, user), isNameShared: false, isSignedIn: session === "active", isSigningOut: session === "closing", hasUnsaved: unsaved }
    : undefined;
}

/** What a line tells of the sign-in screen; undefined where it does not tell it whole. */
function signInOf({ people: all, chosen, step, why, check, field, change }: Record<string, unknown>): SignIn | undefined {
  const people = Array.isArray(all) ? all.map(personOf) : [undefined];
  if (!people.every(p => p !== undefined) || !isTextOrNull(chosen) || !STEPS.some(s => s === step) || !isTextOrNull(why)) {
    return undefined;
  }
  const person = people.find(p => p.user === chosen);
  if (new Set(people.map(p => p.user)).size < people.length || (chosen !== null && !person)) {
    return undefined;
  }
  const shared = sharedOf(people);
  return {
    people: people.map((p, i) => ({ ...p, isNameShared: shared[i]! })),
    isNobodyIn: people.length > 0 && (all as { state: string }[]).every(p => p.state === "inactive"),
    chosen: chosen ?? undefined,
    // As the compositor counts it for its own field (greet.rs, `has_field`), which a `field` of false takes away.
    hasField: field !== false && (check === "checking" || (chosen !== null && people.some(p => !p.isSigningOut))),
    canContinue: field === false && change !== true && person?.isSignedIn === true,
    isStarting: step === "starting" || step === "showing",
    isBusy: check === "checking" || change === true,
    why: why ?? undefined,
  };
}

/** What a line tells of the way to another person; undefined where it does not tell it whole. */
function betweenOf({ field, others, change, why }: Record<string, unknown>): Between | undefined {
  return typeof field === "boolean" && typeof others === "boolean" && typeof change === "boolean" && isTextOrNull(why)
    ? { hasField: field, hasOthers: others, isChanging: change, why: why ?? undefined }
    : undefined;
}

/** The people of a question; undefined where the list is not understood whole. */
function namedOf(all: unknown): readonly NamedPerson[] | undefined {
  const people = Array.isArray(all) ? all.map((v: unknown) => {
    const { user, name } = (v ?? {}) as Record<string, unknown>;
    return typeof user === "string" && typeof name === "string" ? { user, name: nameOf(name, user) } : undefined;
  }) : [undefined];
  if (!people.every(p => p !== undefined)) {
    return undefined;
  }
  const shared = sharedOf(people);
  return people.map((p, i) => ({ ...p, isNameShared: shared[i]! }));
}

/** Who asks whether it is the person; null for no such question, undefined where it is not told whole. */
function askingOf(value: unknown): AskingApp | null | undefined {
  if (value === null || value === undefined) {
    return null;
  }
  const { id, sure, name } = value as Record<string, unknown>;
  const isSure = SURE.find(s => s === sure);
  return isSure !== undefined && (typeof id === "string" || (id === null && isSure === "notKnown")) ? { id: id ?? undefined, sure: isSure, name: typeof name === "string" ? name : undefined } : undefined;
}

/** What a line tells of a question for a password; undefined where it does not tell it whole. */
function questionOf(value: unknown): AskedQuestion | undefined {
  const { number, screen, what, app: asking, keys, thing, people: all, more, by, moreBy, chosen, typed, caps, check, until, why, layouts } = (value ?? {}) as Record<string, unknown>;
  const [people, administrators] = [namedOf(all), namedOf(by)];
  const app = askingOf(asking);
  const [isWhat, isCheck] = [(app ? OWN_WHATS : WHATS).find(w => w === what), CHECKS.find(c => c === check)];
  const isWhole = typeof number === "string" && typeof screen === "string" && isWhat !== undefined && app !== undefined && (typeof keys === "boolean" || keys === null) && isCheck !== undefined && isTextOrNull(thing)
    && people !== undefined && administrators !== undefined && isCount(more) && isCount(moreBy) && isCount(chosen) && chosen < administrators.length
    && isCount(typed) && typed <= TYPED_MOST && typeof caps === "boolean" && (until === null || isCount(until)) && isTextOrNull(why);
  return isWhole ? {
    number, screen, what: isWhat, app: app ?? undefined, hasKeys: keys ?? undefined, thing: thing === null ? undefined : cleaned(thing), people, morePeople: more, administrators, moreAdministrators: moreBy, chosen,
    typed, isCapsLockOn: caps, check: isCheck, until: until ?? undefined, why: why ?? undefined, layouts: layoutsOf(layouts),
  } : undefined;
}

/** The state that a line tells; undefined for one that tells none. */
function stateOf(line: Record<string, unknown>): LockState | undefined {
  const { n, stage, rests, moves, arriving, screens, typed, caps, layout, layouts, check, until, leave, join, reader } = line;
  const isStage = STAGES.find(s => s === stage);
  const signIn = signInOf(line);
  const between = "field" in line ? betweenOf(line) : undefined;
  const question = "question" in line ? questionOf(line.question) : undefined;
  const isCheck = CHECKS.find(c => c === check);
  const isWhole = isCount(n) && isStage !== undefined && isCheck !== undefined && typeof rests === "boolean" && typeof moves === "boolean" && typeof caps === "boolean" && typeof layout === "string"
    && isCount(typed) && typed <= TYPED_MOST && (until === null || isCount(until))
    && Array.isArray(screens) && screens.length > 0 && screens.every(s => typeof s === "string") && new Set(screens).size === screens.length
    && "field" in line === (between !== undefined) && "question" in line === (question !== undefined)
    // The sign-in screen says who there is in each state, and nobody else in any: once told, it is that for good.
    && (signIn !== undefined || !(state?.signIn || SIGN_IN.some(word => word in line)));
  return isWhole ? { number: n, stage: isStage, isResting: rests, hasMoves: moves, isArriving: arriving === true, screens, typed, typings, isCapsLockOn: caps, layout, layouts: layoutsOf(layouts), check: isCheck, until: until ?? undefined, passwordSet: passwordSetOf(line), leave: leaveOf(leave, signIn), join: JOINS.find(j => j === join), signIn, between, question, readerTurn: typeof reader === "number" ? reader : undefined } : undefined;
}

/** What a line says; undefined where it is no object. */
function wordsOf(text: string): Record<string, unknown> | undefined {
  try {
    const line: unknown = JSON.parse(text);
    return line !== null && typeof line === "object" ? line as Record<string, unknown> : undefined;
  } catch {
    return undefined;
  }
}

/** What a line says of a level, from 0 to 10,000; undefined for one that says nothing of it. */
function changeOf({ level: kind, at, muted }: Record<string, unknown>): SystemChange | undefined {
  if (!isCount(at) || at > 10_000 || typeof muted !== "boolean") {
    return undefined;
  }
  const level = at / 10_000;
  return kind === "volume" ? { kind, level, isMuted: muted } : kind === "brightness" || kind === "keyboard" ? { kind, level } : undefined;
}

function openLine(): void {
  const fd = shellLock();
  if (socket || fd === undefined) {
    return;
  }
  socket = new Socket({ fd, readable: true, writable: true });
  let pending = "";
  let version: unknown;
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop()!;
    // The version is the first line.
    if (version === undefined && lines.length > 0) {
      version = wordsOf(lines.shift()!)?.lock ?? null;
      if (version !== VERSION) {
        log(`[lock] the compositor's line is of another version than ${VERSION}: nothing is drawn, and it shows its cover`);
      }
    }
    if (version !== VERSION) {
      return;
    }
    typings += lines.filter(text => IS_TYPED.test(text)).length;
    const level = lines.findLast(text => IS_LEVEL.test(text));
    const keys = lines.filter(text => IS_KEY.test(text)).map(text => keyOf(wordsOf(text) ?? {}));
    let next: LockState | undefined;
    while (next === undefined && lines.length > 0) {
      const line = wordsOf(lines.pop()!);
      next = line && stateOf(line);
    }
    if (next) {
      const told = next;
      state = told;
      listeners.forEach(listener => listener(told));
    }
    const change = level === undefined ? undefined : changeOf(wordsOf(level) ?? {});
    if (change) {
      levelListeners.forEach(listener => listener(change));
    }
    keys.filter(key => key !== undefined).forEach(key => keyListeners.forEach(listener => listener(key)));
  });
  // The compositor ends this program, or is gone itself.
  socket.on("error", () => {});
}

/** The lock as it is now (undefined: nothing told yet), and each change of it; returns the way to stop. */
export function watchLock(listener: (state: LockState) => void): { readonly now: LockState | undefined; readonly stop: () => void } {
  openLine();
  listeners.add(listener);
  return { now: state, stop: () => listeners.delete(listener) };
}

/** Each time a key has changed a level, as it stands then (an event, not a state); returns the way to stop. */
export function watchLevel(listener: (change: SystemChange) => void): () => void {
  openLine();
  levelListeners.add(listener);
  return () => levelListeners.delete(listener);
}

/** Each key that is this program's, in order; returns the way to stop. */
export function watchKeys(listener: (key: LockKey) => void): () => void {
  openLine();
  keyListeners.add(listener);
  return () => keyListeners.delete(listener);
}

const say = (line: object): void => void socket?.write(`${JSON.stringify(line)}\n`);

/** The pictures of a state are with the compositor, on every display. */
export const sayDrawn = (number: number): void => say({ drawn: number });

/** What is there to hear of the state `of`, in the language `lang`: the compositor has it said, while the screen
 *  reader is on, at the lock and at the sign-in screen (spoken.rs). */
export const sayAloud = (of: number, lang: string, text: string): void => say({ say: { of, lang, text: cutToBytes(text.replace(/\p{Cc}/gu, " ").replace(/\p{Surrogate}/gu, ""), SAID_MOST) } });

/** The longest start of `text` in whole characters that UTF-8 writes in `most` bytes. */
function cutToBytes(text: string, most: number): string {
  let bytes = 0;
  let end = 0;
  for (const c of text) {
    const at = c.codePointAt(0)!;
    bytes += at < 0x80 ? 1 : at < 0x800 ? 2 : at < 0x10000 ? 3 : 4;
    if (bytes > most) {
      break;
    }
    end += c.length;
  }
  return text.slice(0, end);
}

/** Return, by the pointer, at the lock or at a question for an administrator: it counts once for a press on this program that the compositor saw. */
export const askForCheck = (): void => say({ submit: "now" });

/** This person, by the sign-in name; undefined: somebody else, who is then picked at the sign-in screen. It
 *  counts once for a press on this program that the compositor saw, and the compositor decides. */
export const askForPerson = (user: string | undefined): void => say({ choose: user ?? null });

/** A menu of the bar opened or closed. The keys are its own while it is open; an opening that no press led to
 *  is answered with `menuClosed`. */
export const sayMenu = (isOpen: boolean): void => say({ menu: isOpen ? "open" : "closed" });

/** The bar's last stop was passed: the keys are the field's again. */
export const leaveBar = (): void => say({ bar: "closed" });

/** Sleep, Restart or Shut Down: it counts once for a press, and so does yes. */
export const askToStart = (what: LockStart): void => say({ start: what });
/** A saved network, by its `savedId`: once for a press too. */
export const askToJoin = (network: string): void => say({ join: network });
/** To type with that layout, by its place in the state's: the same. */
export const askToType = (place: number): void => say({ layout: place });
export const answer = (isYes: boolean): void => say({ answer: isYes ? "yes" : "no" });

/** At a question for an administrator: whose password it wants, by the place in its list. After a press, too. */
export const askForAdministrator = (place: number): void => say({ by: place });
