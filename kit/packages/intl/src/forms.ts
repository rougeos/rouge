// The forms of a plural, an ordinal or a choice by name, as `Plural`, `Ordinal` and `Select` and
// their function forms take them: `_0` for exactly zero (a prop cannot be named `0`), CLDR's
// categories, a case's own name, and `other` for the rest. The build turns them into a `.match`
// of the message they sit in; this is what they do where the build did not run.
import { writeMessage, type Key, type PatternPart } from "./messageFormat.ts";
import { ENGLISH } from "./language.ts";

//
// Types.
//

export type FormsKind = "plural" | "ordinal" | "select";

//
// Constants.
//

/** CLDR's categories, in its order; `other` is MF2's `*`. */
export const CATEGORIES = ["zero", "one", "two", "few", "many"];

const EXACT = /^_(-?(0|[1-9][0-9]*))$/;

//
// Forms.
//

/** The form for this value: an exact `_N` first, then the value's category or case, then `other`. */
export function chooseForm<T>(kind: FormsKind, value: number | string, forms: Readonly<Record<string, T>>): T {
  if (kind !== "select") {
    const exact = forms[`_${value}`];
    if (exact !== undefined) {
      return exact;
    }
    const category = forms[ENGLISH.plural(Number(value), kind === "ordinal" ? "ordinal" : "cardinal")];
    if (category !== undefined) {
      return category;
    }
  } else if (String(value) !== "other" && String(value) !== "value" && forms[String(value)] !== undefined) {
    return forms[String(value)];
  }
  return forms.other;
}

/** The forms as one MF2 message choosing on `$name`, each form's `#` the number. */
export function formsMessage(kind: FormsKind, name: string, forms: Readonly<Record<string, string>>): string {
  const keys = Object.keys(forms).filter((k) => k !== "other" && forms[k] !== undefined);
  const exact = keys.filter((k) => EXACT.test(k));
  const named = kind === "select" ? keys.filter((k) => !EXACT.test(k)) : CATEGORIES.filter((c) => keys.includes(c));
  const pattern = (text: string): PatternPart[] =>
    kind === "select"
      ? [{ kind: "text", value: text }]
      : text.split("#").flatMap((piece, i): PatternPart[] => [
          ...(i > 0 ? [{ kind: "expression", expression: { arg: { kind: "variable", name }, fn: undefined, options: {} } } as PatternPart] : []),
          ...(piece ? [{ kind: "text", value: piece } as PatternPart] : []),
        ]);
  const literal = (value: string): Key => ({ kind: "literal", value });
  return writeMessage({
    kind: "select",
    inputs: [{ name, fn: kind === "select" ? "string" : "integer", options: kind === "ordinal" ? { select: "ordinal" } : {} }],
    selectors: [name],
    variants: [
      ...exact.map((k) => ({ keys: [literal((EXACT.exec(k) as RegExpExecArray)[1])], pattern: pattern(forms[k]) })),
      ...named.map((k) => ({ keys: [literal(k)], pattern: pattern(forms[k]) })),
      { keys: [{ kind: "*" } as Key], pattern: pattern(forms.other) },
    ],
  });
}
