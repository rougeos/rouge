// What is said after a wrong password where another one was set (T2499; specs/34-session.md, section 2.1):
// how, by whom and when, for somebody who still types the one before.
import { formatDate, formatTime, t, type Text } from "@rouge-kit/intl";
import type { PasswordSet } from "./lockLine.ts";

//
// Constants.
//

/** So many letters of a name are in the sentence, which is one line under the field. */
const NAME_LETTERS = 24;
/** Within these a day's name is one day alone. */
const DAYS = 6 * 24 * 60 * 60_000;
/** No account is older: a time before it is of a clock that was not set. */
const FIRST = Date.UTC(2026, 0, 1);

const letters = new Intl.Segmenter(undefined, { granularity: "grapheme" });

//
// Sentence.
//

function cut(name: string): string {
  const all = Array.from(letters.segment(name), s => s.segment);
  return all.length <= NAME_LETTERS ? name : `${all.slice(0, NAME_LETTERS - 1).join("").trimEnd()}…`;
}

/** With the day's name and the hour, from six days on with the date, and with neither for a time that cannot
 *  be: it is as the computer's clock was then, and as it is now. */
export function changedPasswordMessage({ how, time = 0, by = "" }: PasswordSet, now: Date): Text {
  const then = new Date(time * 1000);
  const ago = now.getTime() - then.getTime();
  const name = cut(by);

  if (!(ago >= 0 && then.getTime() >= FIRST)) {
    switch (how) {
      case "administrator": return t`Your password was changed by ${name}.`;
      case "recoveryKey": return t`Your password was changed with the recovery key.`;
      case "repair": return t`Your password was changed in a repair of the account.`;
      default: return t`A new password was set.`;
    }
  }
  if (ago < DAYS) {
    const day = formatDate(then, { weekday: "long" });
    const hour = formatTime(then);
    switch (how) {
      case "administrator": return t`Your password was changed by ${name} on ${day} at ${hour}.`;
      case "recoveryKey": return t`Your password was changed with the recovery key on ${day} at ${hour}.`;
      case "repair": return t`Your password was changed in a repair of the account on ${day} at ${hour}.`;
      default: return t`A new password was set on ${day} at ${hour}.`;
    }
  }
  const isThisYear = then.getFullYear() === now.getFullYear();
  const date = formatDate(then, { month: "long", day: "numeric", ...(isThisYear ? {} : { year: "numeric" }) });
  switch (how) {
    case "administrator": return t`Your password was changed by ${name} on ${date}.`;
    case "recoveryKey": return t`Your password was changed with the recovery key on ${date}.`;
    case "repair": return t`Your password was changed in a repair of the account on ${date}.`;
    default: return t`A new password was set on ${date}.`;
  }
}
