// A stand-in for the first account, for the setup's canvas entries and its tests
// (@rouge-kit/system/first-account/testing; T1817): the operation that ships, over a connection in
// memory whose answers a script gives. So its states, its moves and its ends are the real ones.
//
// Whatever the script says, a `create` is refused for its form as the service refuses it, so that a page
// that sends a wrong one is seen here. What only the service can judge is in its comment below. The
// service may also say `busy` by itself to a `create` right after a `leave`: here the script says it.
//
//   const setup = fakeFirstAccount({ create: ["busy", "key"], confirm: ["closed"], delayMs: 800 });
//   <Fakes fakes={[fake(useAccountSetup, setup.useFirstAccount)]}><Setup /></Fakes>
import { useSyncExternalStore } from "react";
import { firstAccountOver, type Connect, type FirstAccount, type FirstAccountRefusal, type SignInStep } from "./firstAccountOperation.ts";
import { isFirstPrivacy } from "./privacyTesting.ts";

/** `closed`: the connection ends with no answer. `never`: nothing more comes, and the stage stays. */
type NoAnswer = "closed" | "never";

/** What each request is answered with, in order; the last one stands for all that follow. */
export interface FirstAccountScript {
  /** `new` if not given. */
  readonly state?: readonly ("new" | "not-new" | "unavailable" | NoAnswer)[];
  /** `key` if not given. */
  readonly create?: readonly ("key" | "not-new" | Exclude<FirstAccountRefusal, "noAnswer"> | NoAnswer)[];
  /** A key was shown before the program was started again: a computer that is `new` then begins with
   *  `undone`. */
  readonly isKeyShownBefore?: boolean;
  /** The connection ends while the key is shown, as it does after 30 minutes. */
  readonly held?: "closed";
  /** `done` if not given. */
  readonly confirm?: readonly ("done" | "again" | "unavailable" | NoAnswer)[];
  /** `done` if not given. A step's name: it gets that far and stays there. */
  readonly signin?: readonly ("done" | "wrong" | "early" | "busy" | "failed" | "unavailable" | SignInStep | NoAnswer)[];
  /** Before each line: 0 if not given. */
  readonly delayMs?: number;
  /** After how long `confirming` and `signingIn` are slow: a minute if not given, as in the real one. */
  readonly slowMs?: number;
  /** A system from before the privacy answers: it refuses a `create` that has any, as `request`. */
  readonly isWithoutPrivacy?: boolean;
}

export interface FakeFirstAccount {
  /** In place of the real one, for this stand-in's own operation. */
  readonly useFirstAccount: () => FirstAccount;
  /** The requests that were sent, by name, in order. What they held is not kept. */
  readonly sent: readonly string[];
}

const keyOf = (word: string) => [1, 2, 3, 4, 5, 6, 7, 8].map((n) => `${word}${n}`).join("-");

/** A key of a real one's length and groups. No real one has an `x`, an `m`, a `p` or a digit. */
export const sampleRecoveryKey = keyOf("example");

/** The lines before a sign-in's answer: it is refused at once, or goes through its steps. */
const STEPS: readonly SignInStep[] = ["checking", "starting", "showing"];
const IS_REFUSED: readonly string[] = ["wrong", "early", "busy", "unavailable"];

/** A layout, or a variant: letters and digits first. */
const PART = "[A-Za-z0-9][A-Za-z0-9_-]*";
/** The fields of a `create` and their form, in the order in which the service looks at them. The one for
 *  `language` is narrower than the service's, which looks at its letters only and would keep `fr-CH`. */
const FORMS: readonly (readonly [field: string, form: RegExp, reason: FirstAccountRefusal])[] = [
  ["language", /^[A-Za-z]+(_[A-Za-z0-9]+)?(\.[A-Za-z0-9-]+)?(@[A-Za-z0-9]+)?$/, "request"],
  ["layout", new RegExp(`^${PART}(,${PART})*$`), "request"],
  ["variant", new RegExp(`^(${PART})?(,(${PART})?)*$`), "request"],
  ["user", /^[a-z_][a-z0-9_-]{0,30}$/, "user"],
  ["name", /^[^:\p{Cc}]{0,256}$/u, "name"],
];

/** Why the service would not take this `create`. It alone judges whether a user is one of the system's
 *  own, how long a language or a keyboard may be, and whether a password can be set: one that is too
 *  long, or has the form of a recovery key, cannot. */
function refusalOf(request: Readonly<Record<string, unknown>>, passwordLength: number, isWithoutPrivacy: boolean): FirstAccountRefusal | undefined {
  if (request.privacy !== undefined && (isWithoutPrivacy || !isFirstPrivacy(request.privacy))) return "request";
  if (FORMS.some(([field]) => typeof request[field] !== "string")) return "request";
  const wrong = FORMS.find(([field, form]) => !form.test(String(request[field])));
  if (wrong) return wrong[2];
  return passwordLength === 0 || request.length !== passwordLength ? "password" : undefined;
}

export function fakeFirstAccount(script: FirstAccountScript = {}): FakeFirstAccount {
  const { state = ["new"], create = ["key"], isKeyShownBefore = false, isWithoutPrivacy = false, held, confirm = ["done"], signin = ["done"], delayMs = 0, slowMs } = script;
  const sent: string[] = [];
  /** The script's word for the request that was just sent. */
  const next = <W extends string>(op: string, words: readonly W[]): W | "never" => {
    sent.push(op);
    return words[Math.min(sent.filter((one) => one === op).length, words.length) - 1] ?? "never";
  };

  const connect: Connect = (onText, onClose) => {
    let isOpen = true;
    let hold: ReturnType<typeof setTimeout> | undefined;
    const close = () => {
      if (!isOpen) return;
      isOpen = false;
      setTimeout(onClose, 0);
    };
    const later = (run: () => void) => setTimeout(() => {
      if (isOpen) run();
    }, delayMs);
    const say = (answer: object) => onText(`${JSON.stringify(answer)}\n`);
    /** A word as the service says it, but for those with something of their own beside them. */
    const answer = (word: string) => {
      if (word === "never") return;
      later(() => (word === "closed" ? close() : say(word === "unavailable" ? { answer: word, reason: "error" } : { answer: word })));
    };

    const signIn = (word: string) => {
      const last = STEPS.findIndex((step) => step === word);
      const steps = word === "never" || word === "closed" ? [] : IS_REFUSED.includes(word) ? STEPS.slice(0, 1) : last < 0 ? STEPS : STEPS.slice(0, last + 1);
      const go = (at: number) => {
        const step = steps[at];
        if (step === undefined) {
          if (last >= 0) return;
          if (word === "wrong" || word === "early") return void later(() => say({ answer: word, seconds: 60 }));
          if (word === "failed") return void later(() => say({ answer: word, at: "frame" }));
          return answer(word);
        }
        later(() => {
          say({ step });
          go(at + 1);
        });
      };
      go(0);
    };

    const take = (request: Readonly<Record<string, unknown>>, passwordLength: number) => {
      const { op } = request;
      // The key is held no longer once there is a word on it.
      clearTimeout(hold);
      if (op === "state") return answer(next(op, state));
      if (op === "confirm") return answer(next(op, confirm));
      if (op === "signin") return signIn(next(op, signin));
      const scripted = next("create", create);
      const word = refusalOf(request, passwordLength, isWithoutPrivacy) ?? scripted;
      if (word === "key") {
        const isFirst = sent.filter((one) => one === "create").length % 2 === 1;
        return void later(() => {
          say({ answer: "key", recovery_key: isFirst ? sampleRecoveryKey : keyOf("another") });
          if (held !== undefined) hold = later(close);
        });
      }
      if (word === "not-new" || word === "busy" || word === "closed" || word === "never") return answer(word);
      later(() => say({ answer: "unavailable", reason: word }));
    };

    setTimeout(() => {
      if (isOpen) say({ answer: "ready" });
    }, 0);
    return {
      send: (bytes) => {
        const end = bytes.indexOf(10);
        take(JSON.parse(new TextDecoder().decode(bytes.subarray(0, end))) as Readonly<Record<string, unknown>>, bytes.length - end - 1);
      },
      close,
    };
  };

  // Long enough for a script's third answer, and short enough to look at what comes when there is none.
  // `never` is waited for as long, so that one stands for a service that says nothing at all.
  const askForMs = Math.max(200, 10 * delayMs);
  const keyMark = { isThere: () => isKeyShownBefore, make: () => {} };
  const operation = firstAccountOver(connect, { note: () => {}, keyMark, pauseMs: delayMs, questionMs: askForMs, askForMs, slowMs });
  return { sent, useFirstAccount: () => useSyncExternalStore(operation.subscribe, operation.current) };
}
