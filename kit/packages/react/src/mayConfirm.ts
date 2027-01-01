// Whether the input an app is handling may confirm something in its window (docs/app-structure.md, "A
// press that confirms"). The backend says of each press and key when it came too early (docs/protocol.md,
// `early`); here that answer is kept while the handlers of the one input run.
import { log } from "./platform.ts";

/** A press or a key while its handlers run. */
export interface Input {
  /** Why it came too early to confirm something, if it did. */
  readonly early?: "shown" | "focus" | "pointer" | "repeat";
  /** The window it was made in, as a line in the log names it: a `<Window>`, or a shell surface that takes
   *  the keyboard. None: it was made in neither. */
  readonly window?: string;
  /** When it went down, and whether it is a held key that came again. */
  readonly began?: InputBegan;
}

/** When the press or the key being handled went down. */
export interface InputBegan {
  /** In ms since 1970, on the clock of `Date.now()`. */
  readonly at: number;
  /** A held key that came again. */
  readonly isRepeat: boolean;
}

/** One for the process's JavaScript thread, whichever copy of this module reads it (as surfaces.ts has
 *  its map). */
const handled: { input?: Input; hasLogged?: boolean } = ((globalThis as any).__kitInput ??= {});

/** The press or key whose handlers run now, for what is done of them a moment later. */
export const currentInput = () => handled.input;

/** Runs the handlers of an event; `input` when it is a press or a key. */
export function handling(input: Input | undefined, run: () => void) {
  const { input: before, hasLogged } = handled;
  handled.input = input;
  handled.hasLogged = false;
  try {
    run();
  } finally {
    handled.input = before;
    handled.hasLogged = hasLogged;
  }
}

/** When the press or the key being handled went down: for what takes it only if it went down after something was on the screen. Undefined outside of a press or a key, for a press that no device made, and after an await. Ask on the first line of the handler. */
export const inputBegan = (): InputBegan | undefined => handled.input?.began;

const REASONS = {
  shown: "it began less than 500 ms after the window was first on the screen",
  focus: "it began less than 500 ms after the window got the keyboard",
  pointer: "it began less than 500 ms after the pointer came into the window, which did not have the keyboard",
  repeat: "it is a held key that came again",
};

/** Whether the press or the key that is being handled may confirm something: open a document, save,
 *  replace, delete, allow. False when it began in the first half second in which its window was on the
 *  screen, or had the keyboard, or had the pointer over it without the keyboard: it may have been meant
 *  for what was there before. False for a held key that comes again. The person presses again, and that
 *  one is judged by itself. A shell surface that takes the keyboard is judged as a window is; in one that
 *  never does the answer is false.
 *
 *  Ask on the first line of the function that confirms, before anything is awaited: outside of a press
 *  or a key there is nothing to judge, and the answer is false. Cancel does not ask. In development a line
 *  in the log says why the answer was false. */
export function mayConfirm(): boolean {
  const { input } = handled;
  if (input?.window && !input.early) return true;
  if (process.env.NODE_ENV !== "production" && !(input && handled.hasLogged)) {
    handled.hasLogged = true;
    const why = !input ? "it was asked outside of a press or a key, or after an await"
      : !input.window ? "the input was made in no <Window>, nor in a shell surface that takes the keyboard"
      : `of an input in ${input.window}: ${REASONS[input.early!]}`;
    log(`[react] mayConfirm() is false: ${why} (docs/app-structure.md, "A press that confirms")`);
  }
  return false;
}
