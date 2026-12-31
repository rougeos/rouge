// What can be a computer's name (T2947): the rule of the base, which keeps the name
// (`check_name` in os/files/computer/rouge-computer). The system helper has the same one.

export interface ComputerNameCheck {
  /** What was typed can be the name, as it stands. */
  readonly isUsable: boolean;
  /** A usable form of what was typed: the same text where it is usable. `undefined` where nothing
   *  of it can be kept (empty, or written in other letters). */
  readonly suggestion: string | undefined;
}

const MOST = 64;
const MOST_LABEL = 63;
const LABEL = /^[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?$/;
// Letters that no decomposition turns into the alphabet.
const SPELLED: Readonly<Record<string, string>> = {
  ß: "ss", æ: "ae", Æ: "AE", œ: "oe", Œ: "OE", ø: "o", Ø: "O", đ: "d", Đ: "D", ł: "l", Ł: "L", þ: "th", Þ: "Th",
};

const isUsable = (name: string) =>
  name.length <= MOST && name.split(".").every((label) => label.length <= MOST_LABEL && LABEL.test(label));

/** For a field: whether `typed` can be the computer's name, and what to offer where it cannot
 *  ("Anna's laptop": "Annas-laptop"). Show the offer; do not put it over what is being typed. */
export function checkComputerName(typed: string): ComputerNameCheck {
  if (isUsable(typed)) return { isUsable: true, suggestion: typed };
  const form = typed
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .replace(/[ßæÆœŒøØđĐłŁþÞ]/g, (letter) => SPELLED[letter] ?? "")
    .replace(/['’ʼ]/g, "")
    .split(".")
    .map((part) => part.replace(/[^A-Za-z0-9]+/g, "-").replace(/^-/, "").slice(0, MOST_LABEL).replace(/-$/, ""))
    .filter((label) => label !== "")
    .join(".")
    .slice(0, MOST)
    .replace(/[.-]+$/, "");
  return { isUsable: false, suggestion: form === "" ? undefined : form };
}
