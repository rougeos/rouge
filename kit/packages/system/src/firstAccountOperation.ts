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
}

const REFUSALS = ["user", "name", "password", "space", "memory", "request", "error"] as const;
const STEPS = ["checking", "starting", "showing"] as const;

/** `user`, `name`, `password`: the service does not take that one. `space`, `memory`: the computer has
 *  not enough. `busy`: an earlier creation is still being undone. `request`: a fault of the program's,
 *  or of the language or the keyboard it gave. `noAnswer`: the service went away. */
export type FirstAccountRefusal = (typeof REFUSALS)[number] | "busy" | "noAnswer";

export type SignInStep = (typeof STEPS)[number];

/** How a try ended that made no account. */
export type NotMade =
  /** Nothing was made, and no key was shown. */
  | { readonly kind: "refused"; readonly reason: FirstAccountRefusal }
  /** A key was shown, and it opens nothing: the person is told so. */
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
  /** The person's word is given, and the account is being made. */
  | { readonly kind: "confirming" }
  | { readonly kind: "signingIn"; readonly step: SignInStep }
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

export interface FirstAccountOptions {
  /** A line for the log. */
  readonly note: (line: string) => void;
  /** Between a try to ask for the `state` that had no answer, and the next. */
  readonly pauseMs?: number;
  /** How long it is asked before the person is to ask again. */
  readonly askForMs?: number;
}

/** The longest password that the service reads, in bytes. */
const MAX_PASSWORD_BYTES = 1024;
/** Longer than any line of the service's. */
const MAX_LINE = 4096;

type Answer = Readonly<Record<string, unknown>>;

interface Talk {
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
  return { send: (bytes) => void socket.write(bytes), close: () => void socket.destroy() };
};

/** The request's line and the password's bytes, for one write. The service may refuse by the line alone
 *  and close: a second write would then fail, and its answer be lost with the connection. */
function bytesOf(request: object, password: string | undefined): Uint8Array {
  if (password === undefined) return Buffer.from(`${JSON.stringify(request)}\n`);
  const bytes = Buffer.from(password);
  return Buffer.concat([Buffer.from(`${JSON.stringify({ ...request, length: bytes.length })}\n`), bytes]);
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

  const leave = () => {
    isLeft = true;
    text = "";
    connection.close();
  };

  const take = (line: string) => {
    const answer = line.length > MAX_LINE ? undefined : answerIn(line);
    if (isReady) return onAnswer(answer);
    if (answer?.answer !== "ready") {
      leave();
      return onEnd();
    }
    isReady = true;
    connection.send(bytesOf(request, password));
    password = undefined;
  };

  const connection = connect(
    (piece) => {
      text += piece;
      while (!isLeft) {
        const end = text.indexOf("\n");
        if (end < 0 && text.length <= MAX_LINE) return;
        const line = end < 0 ? text : text.slice(0, end);
        text = end < 0 ? "" : text.slice(end + 1);
        take(line);
      }
    },
    () => {
      if (isLeft) return;
      isLeft = true;
      onEnd();
    },
  );
  return { say: (next, secret) => connection.send(bytesOf(next, secret)), leave };
}

/** What an answer says, for the log: its own words, and never a value. */
function wordsOf(answer: Answer | undefined): string {
  const words = [answer?.answer, answer?.reason, answer?.at].filter((word) => typeof word === "string" && /^[a-z-]{1,16}$/.test(word));
  return words.length > 0 ? words.join(" ") : "not readable";
}

export function firstAccountOver(connect: Connect, options: FirstAccountOptions): FirstAccountOperation {
  const { note, pauseMs = 1000, askForMs = 30_000 } = options;
  const watchers = new Set<() => void>();
  let state: FirstAccount = { kind: "asking" };
  let count = 0;
  let hasBegun = false;

  const go = (next: FirstAccount) => {
    count++;
    state = next;
    for (const onChange of [...watchers]) onChange();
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
    let pause: ReturnType<typeof setTimeout> | undefined;
    const limit = onNone && setTimeout(() => {
      clearTimeout(pause);
      current.leave();
      onNone();
    }, askForMs);
    const ask = () => {
      const settle = (answer?: Answer) => {
        current.leave();
        if (answer?.answer === "new" || answer?.answer === "not-new") {
          clearTimeout(limit);
          return onSaid(answer.answer === "new");
        }
        pause = setTimeout(ask, pauseMs);
      };
      current = talk(connect, { op: "state" }, undefined, settle, settle);
    };
    ask();
  };

  const settleByState = (isKeyConfirmed: boolean) => askState(
    (isNew) => {
      if (isNew) goReady(isKeyConfirmed ? { kind: "undone" } : undefined);
      else go({ kind: "over" });
    },
    () => {
      note("the computer did not say whether it is new");
      go({
        kind: "notKnown", isKeyConfirmed,
        askAgain: moveOfNext(() => {
          go({ kind: isKeyConfirmed ? "confirming" : "asking" });
          settleByState(isKeyConfirmed);
        }),
      });
    },
  );

  /** `not-new`, said to `state`, is what lets the system end a setup that lost the end of its account. */
  const endByState = () => {
    go({ kind: "over" });
    askState(() => {});
  };

  const create = (answers: FirstAccountAnswers, given: string) => {
    if (Buffer.byteLength(given) > MAX_PASSWORD_BYTES) return goReady({ kind: "refused", reason: "password" });
    let password: string | undefined = given;
    const { user, name, language, layout, variant } = answers;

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

    const onAnswerToCreate = (answer: Answer | undefined) => {
      if (answer?.answer === "key" && typeof answer.recovery_key === "string") {
        return go({
          kind: "key", recoveryKey: answer.recovery_key,
          confirm: moveOfNext(() => {
            go({ kind: "confirming" });
            creation.say({ op: "confirm" });
          }),
          leave: moveOfNext(undone),
        });
      }
      if (answer?.answer === "not-new") {
        drop();
        return endByState();
      }
      if (answer?.answer === "busy") return refuse("busy");
      if (answer?.answer === "unavailable") return refuse(REFUSALS.find((reason) => reason === answer.reason) ?? "error");
      refuse("noAnswer");
    };

    const onAnswerToConfirm = (answer: Answer | undefined) => {
      if (answer?.answer === "done") {
        go({ kind: "signingIn", step: "checking" });
        creation.say({ op: "signin" }, password);
        password = undefined;
        return;
      }
      note(`the confirmation's answer: ${wordsOf(answer)}`);
      if (answer?.answer === "again") return undone();
      drop();
      settleByState(true);
    };

    // A line that says nothing is passed over: closing the connection here could take the sign-in back.
    const onAnswerToSignIn = (answer: Answer | undefined) => {
      const step = STEPS.find((known) => known === answer?.step);
      if (step !== undefined) return go({ kind: "signingIn", step });
      if (typeof answer?.answer !== "string") return;
      note(`the sign-in's answer: ${wordsOf(answer)}`);
      go({ kind: "over" });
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
          return endByState();
      }
    };

    const creation = talk(connect, { op: "create", user, name, language, layout, variant }, password, onAnswer, onEnd);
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
