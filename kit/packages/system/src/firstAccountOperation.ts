// The first account of a new computer, as the setup program makes it (T1817): one operation from the
// password to the signed-in person, over the account service's socket for the setup
// (specs/26-account-service.md, section 6.9). The design, with every way it can end, is
// docs/proposals/first-account.md. An app takes it from firstAccount.ts.
//
// - There is no account before `confirm`, and closing a creation's connection undoes it until then.
//   After `confirm` nothing here closes it and nothing limits its time.
// - Nothing that changes something is sent twice. Only `state`, a read, is asked again by itself.
// - The password and the recovery key are held here until the operation is past them, and are in no
//   line of the log. Letting go of them wipes nothing: a JavaScript string cannot be wiped.
//
// The service speaks in lines of JSON, one request to a connection, the first line being its
// `{"answer":"ready"}`.
import type { Socket } from "node:net";

// The privacy answers are here, and not in a file of their own, because the trial runs this file with
// nothing beside it (trial/program.mjs). The accounts' list and calls take them from here too.

/** A city that the person chose, from the desktop's list. `city` is its number there, above 0. `name`: 1
 *  to 128 characters, none a control character, a colon, a quote or a backslash. */
export interface AccountPlace {
  readonly city: number;
  readonly name: string;
  readonly latitude: number;
  readonly longitude: number;
}

interface Answers {
  readonly isUsageDataOn?: boolean;
  readonly areErrorReportsOn?: boolean;
}

/** The answers that were given: one that was not is left out, never false. With location on there is no
 *  city, since the computer finds the place itself. */
export type FirstAccountPrivacy =
  | (Answers & { readonly isLocationOn: true; readonly place?: never })
  | (Answers & { readonly isLocationOn?: false; readonly place?: AccountPlace });

/** As the service takes and keeps it. */
export interface PrivacyForService {
  readonly location?: boolean;
  readonly usage?: boolean;
  readonly errors?: boolean;
  readonly place?: AccountPlace;
}

/** A city's four fields alone, whatever else the app's own object has, or undefined for one in a form that
 *  the service takes no city in. */
export function placeForService({ city, name, latitude, longitude }: AccountPlace): AccountPlace | undefined {
  const isName = typeof name === "string" && /^[^:"\\\p{Cc}\p{Cs}]+$/u.test(name) && [...name].length <= 128;
  const isWithin = (degrees: number, most: number) => typeof degrees === "number" && Math.abs(degrees) <= most;
  const isRight = Number.isSafeInteger(city) && city > 0 && isName && isWithin(latitude, 90) && isWithin(longitude, 180);
  return isRight ? { city, name, latitude, longitude } : undefined;
}

/** What a call sends of `privacy`: what is named, and nothing as null. `badPlace`: the city's form is not
 *  right. It throws at what the types rule out, with nothing of what was given in the error. */
export function privacyForService(
  privacy: Answers & { readonly isLocationOn?: boolean; readonly place?: AccountPlace },
): PrivacyForService | "badPlace" {
  const { isLocationOn: location, isUsageDataOn: usage, areErrorReportsOn: errors, place } = privacy;
  if ([location, usage, errors].some((answer) => answer !== undefined && typeof answer !== "boolean")) {
    throw new Error("privacy: an answer is true, false or left out");
  }
  if (place !== undefined && (typeof place !== "object" || place === null || location === true)) {
    throw new Error("privacy: no city goes with this");
  }
  const city = place && placeForService(place);
  if (place !== undefined && city === undefined) return "badPlace";
  return Object.fromEntries(Object.entries({ location, usage, errors, place: city }).filter(([, value]) => value !== undefined));
}

export interface FirstAccountAnswers {
  /** The account's short name. */
  readonly user: string;
  /** The person's name, as it is shown. */
  readonly name: string;
  /** As `LANG` has it: `fr_CH.UTF-8`. */
  readonly language: string;
  /** As the system names them: `ch` and `fr`. `variant` may be empty. */
  readonly layout: string;
  readonly variant: string;
  /** Left out where the setup asked nothing. A system from before these answers refuses a `create` that has
   *  any, as `request`. */
  readonly privacy?: FirstAccountPrivacy;
}

const REFUSALS = ["user", "name", "password", "space", "memory", "request", "error"] as const;
const STEPS = ["checking", "starting", "showing"] as const;
const SIGN_IN_ENDS = ["done", "wrong", "early", "busy", "failed", "unavailable"] as const;
/** Every word of the service's that the log may repeat. */
const WORDS: readonly string[] = [
  ...REFUSALS, ...SIGN_IN_ENDS, "ready", "new", "not-new", "key", "again",
  "closing", "image", "repair", "account", "start", "front", "frame",
];

/** `user`, `name`, `password`: the service does not take that one. `space`, `memory`: the computer has
 *  not enough. `busy`: an earlier creation is still being undone. `request`: a fault of the program's,
 *  or of the language or the keyboard it gave. `noAnswer`: the service went away. */
export type FirstAccountRefusal = (typeof REFUSALS)[number] | "busy" | "noAnswer";

export type SignInStep = (typeof STEPS)[number];

/** How a try ended that made no account. */
export type NotMade =
  /** Nothing was made, and no key was shown. */
  | { readonly kind: "refused"; readonly reason: FirstAccountRefusal }
  /** A key was shown, also before a start again, and it opens nothing: the person is told so. */
  | { readonly kind: "undone" };

/** Where the operation is, with the moves that are possible there. A move of a state that has passed
 *  does nothing. */
export type FirstAccount =
  /** The computer is asked whether it is new. */
  | { readonly kind: "asking" }
  /** It is. `before`: how the last try ended, if there was one. */
  | {
      readonly kind: "ready";
      readonly before?: NotMade;
      readonly create: (answers: FirstAccountAnswers, password: string) => void;
    }
  /** The folder is being made: some seconds. */
  | { readonly kind: "making"; readonly leave: () => void }
  /** The key is there to be shown, for 30 minutes at most. There is no account yet, and `leave` makes
   *  the key void. */
  | { readonly kind: "key"; readonly recoveryKey: string; readonly confirm: () => void; readonly leave: () => void }
  /** The person's word is given, and the account is being made. `isSlow`, here and in the next: it has
   *  taken a minute. Nothing is cut or sent again for that, and nothing is known of how it will end. */
  | { readonly kind: "confirming"; readonly isSlow: boolean }
  | { readonly kind: "signingIn"; readonly step: SignInStep; readonly isSlow: boolean }
  /** The rest is the system's, which ends this program. It says neither whose account there is nor
   *  that anybody is signed in: keep what is on the screen. */
  | { readonly kind: "over" }
  /** The computer did not say whether it is new. `isKeyConfirmed`: an account may be there, with the key
   *  just shown, which the person is to keep. */
  | { readonly kind: "notKnown"; readonly isKeyConfirmed: boolean; readonly askAgain: () => void };

export interface FirstAccountOperation {
  /** The first one to subscribe begins it. Nothing ends it when the last has gone. */
  readonly subscribe: (onChange: () => void) => () => void;
  readonly current: () => FirstAccount;
}

/** A connection to the service. Neither function is called before `connect` has returned. */
export type Connect = (onText: (text: string) => void, onClose: () => void) => {
  readonly send: (bytes: Uint8Array) => void;
  readonly close: () => void;
};

/** That a key was shown, kept over a start again, with nothing of the key. */
export interface KeyMark {
  readonly isThere: () => boolean;
  /** Back once it is on the disk. Throws if it cannot be. */
  readonly make: () => void;
}

export interface FirstAccountOptions {
  /** A line for the log. */
  readonly note: (line: string) => void;
  /** Without it, a start again knows of no key. */
  readonly keyMark?: KeyMark;
  /** Between a try to ask for the `state` that had no answer, and the next. */
  readonly pauseMs?: number;
  /** How long one such try waits for its answer. The service itself gives up after 5 s. */
  readonly questionMs?: number;
  /** How long it is asked before the person is to ask again. */
  readonly askForMs?: number;
  /** After how long `confirming` and `signingIn` are slow. */
  readonly slowMs?: number;
}

/** The longest password that the service reads, in bytes. */
const MAX_PASSWORD_BYTES = 1024;
/** Longer than any line of the service's. */
const MAX_LINE = 4096;

type Answer = Readonly<Record<string, unknown>>;

interface Talk {
  /** Whether something came that no request had asked for yet. It is no answer to the next one. */
  readonly hasUnread: () => boolean;
  readonly say: (request: object, password?: string) => void;
  /** Closes the connection. Nothing that comes on it is heard any more. */
  readonly leave: () => void;
}

export const connectTo = (path: string): Connect => (onText, onClose) => {
  const { createConnection } = process.getBuiltinModule("node:net");
  const socket: Socket = createConnection(path);
  socket.setEncoding("utf8");
  socket.on("data", onText);
  // `close` follows, and says all there is to know.
  socket.on("error", () => {});
  socket.on("close", onClose);
  return {
    // They may hold the password. Called when the write has failed too.
    send: (bytes) => void socket.write(bytes, () => void bytes.fill(0)),
    close: () => void socket.destroy(),
  };
};

/** The mark as an empty file, `key-shown`, in the setup's folder. The system empties that folder once there
 *  is an account, and nothing else takes the mark away: until then it stays true. */
export function keyMarkIn(folder: string): KeyMark {
  const { closeSync, existsSync, fsyncSync, openSync } = process.getBuiltinModule("node:fs");
  const file = `${folder}/key-shown`;
  const sync = (path: string, flags: string) => {
    const opened = openSync(path, flags);
    try {
      fsyncSync(opened);
    } finally {
      closeSync(opened);
    }
  };
  return {
    isThere: () => existsSync(file),
    make: () => {
      sync(file, "a");
      // Its name is the folder's to keep.
      sync(folder, "r");
    },
  };
}

/** The request's line and the password's bytes, for one write. The service may refuse by the line alone
 *  and close: a second write would then fail, and its answer be lost with the connection. In memory of
 *  their own, so that they can be overwritten: small buffers share Node's. */
function bytesOf(request: object, password: string | undefined): Uint8Array {
  const length = password === undefined ? undefined : Buffer.byteLength(password);
  const line = `${JSON.stringify({ ...request, length })}\n`;
  const lineLength = Buffer.byteLength(line);
  const bytes = Buffer.allocUnsafeSlow(lineLength + (length ?? 0));
  bytes.write(line);
  if (password !== undefined) bytes.write(password, lineLength);
  return bytes;
}

function answerIn(line: string): Answer | undefined {
  try {
    const answer: unknown = JSON.parse(line);
    return typeof answer === "object" && answer !== null && !Array.isArray(answer) ? (answer as Answer) : undefined;
  } catch {
    return undefined;
  }
}

/** One request on a connection of its own, sent once the service is ready. `onAnswer` has each line
 *  after that, `undefined` for one that is not an answer; `onEnd` is that the connection has closed. */
function talk(connect: Connect, request: object, password: string | undefined, onAnswer: (answer: Answer | undefined) => void, onEnd: () => void): Talk {
  let text = "";
  let isReady = false;
  let isLeft = false;
  /** In a line that is too long: what follows is the rest of it, up to its end. */
  let isTooLong = false;

  const forget = () => {
    isLeft = true;
    text = "";
    password = undefined;
  };
  const leave = () => {
    forget();
    connection.close();
  };
  const hasUnread = () => text !== "" || isTooLong;

  const take = (answer: Answer | undefined) => {
    if (isReady) return onAnswer(answer);
    if (answer?.answer !== "ready" || hasUnread()) {
      leave();
      return onEnd();
    }
    isReady = true;
    connection.send(bytesOf(request, password));
    password = undefined;
  };

  const connection = connect(
    (piece) => {
      if (isLeft) return;
      text += piece;
      while (!isLeft) {
        const end = text.indexOf("\n");
        if (end < 0 && !isTooLong && text.length <= MAX_LINE) return;
        const line = end < 0 ? text : text.slice(0, end);
        text = end < 0 ? "" : text.slice(end + 1);
        const isRest = isTooLong;
        isTooLong = end < 0;
        if (!isRest) take(line.length > MAX_LINE ? undefined : answerIn(line));
        if (end < 0) return;
      }
    },
    () => {
      if (isLeft) return;
      forget();
      onEnd();
    },
  );
  return { hasUnread, say: (next, secret) => connection.send(bytesOf(next, secret)), leave };
}

/** What an answer says, for the log: words of the contract's, and never what else the service sent. */
function wordsOf(answer: Answer | undefined): string {
  return [answer?.answer, answer?.reason, answer?.at]
    .filter((said, at) => at === 0 || said !== undefined)
    .map((said) => WORDS.find((word) => word === said) ?? "not readable")
    .join(" ");
}

export function firstAccountOver(connect: Connect, options: FirstAccountOptions): FirstAccountOperation {
  const { note, keyMark, pauseMs = 1000, questionMs = 10_000, askForMs = 30_000, slowMs = 60_000 } = options;
  const watchers = new Set<() => void>();
  let state: FirstAccount = { kind: "asking" };
  let count = 0;
  let hasBegun = false;
  let slow: ReturnType<typeof setTimeout> | undefined;

  /** What a state stands for is done before this: a watcher that throws leaves nothing undone. */
  const go = (next: FirstAccount) => {
    if (next.kind !== state.kind) {
      clearTimeout(slow);
      if (next.kind === "confirming" || next.kind === "signingIn") slow = setTimeout(goSlow, slowMs);
    }
    count++;
    state = next;
    for (const onChange of [...watchers]) onChange();
  };
  const goSlow = () => {
    if (state.kind === "confirming" || state.kind === "signingIn") go({ ...state, isSlow: true });
  };

  /** A move of the state that is gone to next. */
  const moveOfNext = <A extends unknown[]>(run: (...args: A) => void) => {
    const own = count + 1;
    return (...args: A) => {
      if (count === own) run(...args);
    };
  };

  const goReady = (before?: NotMade) => go({ kind: "ready", before, create: moveOfNext(create) });

  /** Asks whether the computer is new until it says. With `onNone`, for `askForMs` at most. */
  const askState = (onSaid: (isNew: boolean) => void, onNone?: () => void) => {
    let current: Talk;
    /** For this question's answer, or until the next one. */
    let wait: ReturnType<typeof setTimeout> | undefined;
    const limit = onNone && setTimeout(() => {
      clearTimeout(wait);
      current.leave();
      onNone();
    }, askForMs);
    const ask = () => {
      const settle = (answer?: Answer) => {
        clearTimeout(wait);
        current.leave();
        if (answer?.answer === "new" || answer?.answer === "not-new") {
          clearTimeout(limit);
          return onSaid(answer.answer === "new");
        }
        wait = setTimeout(ask, pauseMs);
      };
      current = talk(connect, { op: "state" }, undefined, settle, settle);
      wait = setTimeout(settle, questionMs);
    };
    ask();
  };

  const settleByState = (isKeyConfirmed: boolean) => askState(
    (isNew) => {
      if (isNew) goReady(isKeyConfirmed || keyMark?.isThere() ? { kind: "undone" } : undefined);
      else go({ kind: "over" });
    },
    () => {
      note("the computer did not say whether it is new");
      go({
        kind: "notKnown", isKeyConfirmed,
        askAgain: moveOfNext(() => {
          settleByState(isKeyConfirmed);
          go(isKeyConfirmed ? { kind: "confirming", isSlow: false } : { kind: "asking" });
        }),
      });
    },
  );

  const create = (answers: FirstAccountAnswers, given: string) => {
    if (Buffer.byteLength(given) > MAX_PASSWORD_BYTES) return goReady({ kind: "refused", reason: "password" });
    let password: string | undefined = given;
    const { user, name, language, layout, variant } = answers;
    let privacy: PrivacyForService | "badPlace" | undefined;
    try {
      privacy = answers.privacy && privacyForService(answers.privacy);
    } catch {
      privacy = "badPlace";
    }
    if (privacy === "badPlace") {
      note("the account was not made: request");
      return goReady({ kind: "refused", reason: "request" });
    }
    if (privacy && Object.keys(privacy).length === 0) privacy = undefined;

    /** There is no account of this creation, or it cannot be told: its connection is done with. */
    const drop = () => {
      password = undefined;
      creation.leave();
    };
    const refuse = (reason: FirstAccountRefusal) => {
      note(`the account was not made: ${reason}`);
      drop();
      goReady({ kind: "refused", reason });
    };
    const undone = () => {
      drop();
      goReady({ kind: "undone" });
    };
    /** `not-new`, said to `state`, is what lets the system end a setup that lost the end of its account.
     *  Should it be `new` after all, another creation is the only way on. */
    const endByState = (before: NotMade) => {
      askState((isNew) => {
        if (!isNew) return;
        drop();
        goReady(before);
      });
      go({ kind: "over" });
    };

    /** Before anybody can read the key. One that cannot be marked is shown all the same. */
    const markKey = () => {
      try {
        keyMark?.make();
      } catch {
        note("that a key is shown could not be kept");
      }
    };

    const onAnswerToCreate = (answer: Answer | undefined) => {
      if (answer?.answer === "key" && typeof answer.recovery_key === "string" && !creation.hasUnread()) {
        markKey();
        return go({
          kind: "key", recoveryKey: answer.recovery_key,
          confirm: moveOfNext(() => {
            if (creation.hasUnread()) return undone();
            creation.say({ op: "confirm" });
            go({ kind: "confirming", isSlow: false });
          }),
          leave: moveOfNext(undone),
        });
      }
      if (answer?.answer === "not-new") {
        drop();
        return endByState({ kind: "refused", reason: "error" });
      }
      if (answer?.answer === "busy") return refuse("busy");
      if (answer?.answer === "unavailable") return refuse(REFUSALS.find((reason) => reason === answer.reason) ?? "error");
      refuse("noAnswer");
    };

    const onAnswerToConfirm = (answer: Answer | undefined) => {
      if (answer?.answer === "done") {
        if (creation.hasUnread()) {
          drop();
          return endByState({ kind: "undone" });
        }
        creation.say({ op: "signin" }, password);
        password = undefined;
        return go({ kind: "signingIn", step: "checking", isSlow: false });
      }
      note(`the confirmation's answer: ${wordsOf(answer)}`);
      if (answer?.answer === "again") return undone();
      drop();
      settleByState(true);
    };

    // A line that says nothing is passed over: closing the connection here could take the sign-in back.
    const onAnswerToSignIn = (answer: Answer | undefined) => {
      const step = STEPS.find((known) => known === answer?.step);
      if (step !== undefined && state.kind === "signingIn") return go({ ...state, step });
      if (answer?.answer === undefined) return;
      note(`the sign-in's answer: ${wordsOf(answer)}`);
      if (SIGN_IN_ENDS.some((end) => end === answer.answer)) return go({ kind: "over" });
      endByState({ kind: "undone" });
    };

    const onAnswer = (answer: Answer | undefined) => {
      switch (state.kind) {
        case "making": return onAnswerToCreate(answer);
        // Nothing is said while the person reads.
        case "key": return undone();
        case "confirming": return onAnswerToConfirm(answer);
        case "signingIn": return onAnswerToSignIn(answer);
      }
    };

    const onEnd = () => {
      switch (state.kind) {
        case "making": return refuse("noAnswer");
        case "key": return undone();
        case "confirming": return onAnswerToConfirm(undefined);
        case "signingIn":
          note("the sign-in ended with no answer");
          return endByState({ kind: "undone" });
      }
    };

    const creation = talk(connect, { op: "create", user, name, language, layout, variant, privacy }, password, onAnswer, onEnd);
    go({
      kind: "making",
      leave: moveOfNext(() => {
        drop();
        goReady();
      }),
    });
  };

  return {
    subscribe: (onChange) => {
      watchers.add(onChange);
      if (!hasBegun) {
        hasBegun = true;
        settleByState(false);
      }
      return () => void watchers.delete(onChange);
    },
    current: () => state,
  };
}
