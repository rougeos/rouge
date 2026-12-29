// A network's name as the sign-in window shows it (T2161): a stranger's text, beside words of ours.
import { cleaned, isolated } from "@rouge-kit/system";

/** A network's name is 32 bytes at most; this holds what is not one to a line. */
const MAX = 40;

/** Characters that draw nothing and can hide in a name. The joiners of emoji and of scripts stay. */
const UNSEEN = /[\u00AD\u180E\u200B\u2060-\u2064\uFEFF\u{E0000}-\u{E007F}]/gu;

/** `name` on one line, held in an isolate; undefined where nothing of it can be seen. */
export function signInName(name: string): string | undefined {
  const characters = [...cleaned(name).replace(UNSEEN, "").replace(/\s+/g, " ").trim()];
  if (characters.every((c) => c === "\u200C" || c === "\u200D")) return undefined;
  return isolated(characters.length > MAX ? `${characters.slice(0, MAX - 1).join("")}…` : characters.join(""));
}
