// Which of the apps in one list are called by names that look the same (openWithDialog.tsx): those rows say
// their ids. A false match only shows an id, so the folding is generous.

/** As much of a name as a row is sure to show: it is cut after that. */
const COMPARED = 20;

// Cyrillic and Greek letters that are commonly read as Latin ones, the capitals apart from the small
// letters where only one of them looks like it. It is a short table: it has no other alphabet (Armenian,
// Cherokee, ...), and not the many rarer letters that Unicode's list of confusables has.
const LOOKS_LIKE: Readonly<Record<string, string>> = Object.fromEntries(
  [
    ["АВЕЁКМНОРСТУХІЇЈЅԀԚԜҺ", "ABEEKMHOPCTYXIIJSdQWH"],
    ["аеёкорсухіїјѕԁԛԝһмтнв", "aeekopcyxiijsdqwhmthb"],
    ["ΑΒΕΖΗΙΚΜΝΟΡΤΥΧ", "ABEZHIKMNOPTYX"],
    ["αβγεζηικμνορτυχ", "abyeznikuvoptux"],
  ].flatMap(([from, to]) => [...from!].map((letter, at) => [letter, [...to!][at]!])),
);

const SCRIPTS = [/\p{Script=Latin}/u, /\p{Script=Cyrillic}/u, /\p{Script=Greek}/u];

/** A word with letters of more than one of these alphabets. */
const isMixed = (name: string): boolean =>
  (name.normalize("NFKC").match(/[\p{L}\p{M}]+/gu) ?? []).some((word) => SCRIPTS.filter((script) => script.test(word)).length > 1);

/** What of a name is compared: without case, accents, punctuation and spaces, and with the letters and
 *  digits that pass for one another as one. */
const folded = (name: string): string => {
  const read = [...name.normalize("NFKC")].map((letter) => LOOKS_LIKE[letter] ?? letter).join("");
  const bare = read.toLowerCase().normalize("NFKD").replace(/\p{Mn}/gu, "").normalize("NFC");
  const one = bare.replace(/[i1|]/g, "l").replace(/0/g, "o").replace(/[^\p{L}\p{M}\p{N}]/gu, "");
  return [...one].slice(0, COMPARED).join("");
};

/** For each name, whether its row says the app's id. */
export function alikeNames(names: readonly string[]): readonly boolean[] {
  const keys = names.map(folded);
  const count = new Map<string, number>();
  for (const key of keys) {
    count.set(key, (count.get(key) ?? 0) + 1);
  }
  return names.map((name, at) => isMixed(name) || count.get(keys[at]!)! > 1);
}
