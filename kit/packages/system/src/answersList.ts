// What the person said each app may do, kept current (T1744). The answers come from the answers
// service's `Read` alone; the file of the person's revision says when to ask it again, by the rule at
// the head of its interface file (os/services/answers/com.rougeos.Answers.varlink). The file is
// followed as stateFile.ts says, so nothing polls and nothing asks on a timer.
//
// One `Read` at a time; what comes meanwhile is one more after it. So a later answer is never older,
// and the numbers are never compared for order: after a restore the service's revision is lower, and
// that is what is held. An answer whose number the file has passed while it was on its way is not
// told: the next one is. The third such in a row is told all the same, so that a service that changes
// at every reading cannot keep the list still.
//
// A `Read` that fails leaves the value `unknown`, never the answers from before. It is not tried
// again by itself: the file's next word, or `refresh`, ends it.
//
// The value names every app with an answer: it is in no log line and no error.
import type { AnswersRead, AppAnswers } from "./answersService.ts";
import { FIRST_PAUSE_MS, LAST_PAUSE_MS } from "./followAlways.ts";
import { followStateFile, type Followed } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

export interface AnswersList {
  /** Every app that has an answer, by id. */
  readonly apps: readonly AppAnswers[];
  /** One number for the person, which `answersService.save` takes. */
  readonly revision: number;
}

/** How many passed answers in a row are kept back. */
const MAX_PASSED = 2;

/** The file holds one number. */
const MAX_FILE = 100;

/** The revision in the file's text, if it has one. */
function revisionIn(text: string): number | undefined {
  try {
    const file: unknown = JSON.parse(text);
    const { version, revision } = file as { version?: unknown; revision?: unknown };
    return version === 1 && Number.isSafeInteger(revision) ? (revision as number) : undefined;
  } catch {
    return undefined;
  }
}

/** The source over `read`, asked again as `file` says. `following` gets each watch of it, for who has
 *  to have it read again (`reread`, stateFile.ts). */
export function answersListOf(file: string, read: () => Promise<AnswersRead>, following: Set<Followed>): OwnSource<AnswersList> {
  return {
    family: `answers ${file}`,
    name: "answers.list",
    observe: (onValue, onNoService, onUnknown) => {
      let isOver = false;
      let isReading = false;
      /** The file's last word: its number, or `none` where there is no file to read a number from. */
      let said: number | "none" = "none";
      /** It said something during a `Read`. */
      let hasNews = false;
      /** `refresh` calls that no `Read` has begun after. */
      let waiting: (() => void)[] = [];
      /** Those of the reading that is under way: the watch's end settles them too. */
      let asked: (() => void)[] = [];
      /** The revision of the answers held, and the whole value as a text. */
      let held: number | undefined;
      let told: string | undefined;
      let lastReason: string | undefined;
      /** The next try after a reading that was closed with no answer: the file may say nothing more. */
      let pauseMs = FIRST_PAUSE_MS;
      let retry: ReturnType<typeof setTimeout> | undefined;

      const ask = async () => {
        if (isReading || isOver) return;
        clearTimeout(retry);
        isReading = true;
        let isClosedNow = false;
        let isPassed = false;
        let passed = 0;
        do {
          hasNews = false;
          asked = waiting;
          waiting = [];
          // It never rejects: `callService` ends every call with a result (serviceCall.ts).
          const answer = await read();
          if (isOver) return;
          // Passed while it was on its way: it is not told, and whoever waits, waits for the next.
          isPassed = answer.kind === "read" && hasNews && said !== "none" && said !== answer.revision && passed < MAX_PASSED;
          passed = isPassed ? passed + 1 : 0;
          if (isPassed) {
            waiting.push(...asked);
            continue;
          }
          isClosedNow = answer.kind === "notRead" && (answer.reason === "closed" || answer.reason === "noConnection");
          if (answer.kind === "read") {
            pauseMs = FIRST_PAUSE_MS;
            const value: AnswersList = { apps: answer.apps, revision: answer.revision };
            const text = JSON.stringify(value);
            held = value.revision;
            if (text !== told) onValue(value);
            told = text;
            lastReason = undefined;
          } else {
            held = undefined;
            told = undefined;
            if (answer.kind === "noService") {
              onNoService();
            } else {
              onUnknown();
              if (answer.reason !== lastReason) process.stderr.write(`kit-system: answers.list: not read (${answer.reason})\n`);
              lastReason = answer.reason;
            }
          }
          for (const resolve of asked) resolve();
        } while (isPassed || waiting.length > 0 || (hasNews && said !== held));
        isReading = false;
        if (isClosedNow) {
          retry = setTimeout(ask, pauseMs);
          pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
        }
      };

      const hear = (word: number | "none") => {
        said = word;
        if (isReading) hasNews = true;
        else if (word !== held) void ask();
      };
      // A file that goes, one that cannot be read and a folder that is not there all say that the
      // number is not known. Each is told once, until something else is.
      const unheard = () => {
        said = "none";
        if (isReading) hasNews = true;
        else void ask();
      };
      const followed = followStateFile(
        { file, maxBytes: MAX_FILE, read: (text) => text },
        (text) => hear(revisionIn(text) ?? "none"), unheard, unheard,
      );
      const own: Followed = {
        end: () => {
          isOver = true;
          clearTimeout(retry);
          followed.end();
          for (const resolve of [...asked, ...waiting]) resolve();
          waiting = [];
        },
        refresh: () => new Promise<void>((resolve) => {
          if (isOver) return resolve();
          waiting.push(resolve);
          void ask();
        }),
      };
      following.add(own);
      return () => {
        following.delete(own);
        own.end();
      };
    },
  };
}
