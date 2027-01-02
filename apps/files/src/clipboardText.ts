import type { ClipboardRefusal } from "@rouge-kit/react";
import { t, type Text } from "@rouge-kit/intl";

/** Why Copy or Paste did nothing, where the clipboard or what is on it is the reason. */
export type ClipboardProblem = "notCopied" | "tooMany" | "outside" | Exclude<ClipboardRefusal, "notPressed">;

export function clipboardText(problem: ClipboardProblem): Text {
  switch (problem) {
    case "notCopied": return t`Files couldn’t copy these items. Try again.`;
    case "tooMany": return t`There are too many items to copy at once. Copy fewer items and try again.`;
    case "outside": return t`Only items in your Files folder can be pasted here.`;
    case "tooLarge": return t`Too much was copied to paste at once. Copy fewer items and try again.`;
    case "unreadableName": return t`One of the copied names can’t be read, so nothing was pasted.`;
    case "noAnswer": return t`The app you copied from didn’t answer. Copy again, then paste.`;
  }
}
