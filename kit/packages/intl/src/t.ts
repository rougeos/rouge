// `t`: text for a prop, a default value or a constant, as a message value (D217); `t.string` for
// the places that need plain text at once (a file name, an API that is not ours), which does not
// follow a later change of language. `plural`, `select` and `ordinal` are the function forms of
// the components, for a value inside `t`.
//
// The build rewrites each `t` into the message it makes, with its id and named values (D217: a
// value that is not a name is a build error). What is here runs only where the build did not:
// the values are then numbered (`{$_0}`), and the message has no id.
import { writeMessage, type PatternPart } from "./messageFormat.ts";
import { formsMessage } from "./forms.ts";
import { msg, type Msg } from "./msg.ts";

//
// Types.
//

/** `id` replaces the generated one; `context` tells two equal English texts apart and is part of
 *  the id; `note` is for the translator only. */
export interface MessageOptions {
  readonly id?: string;
  readonly context?: string;
  readonly note?: string;
}

type Tag<R> = (strings: TemplateStringsArray, ...values: readonly unknown[]) => R;

interface TranslateString {
  (strings: TemplateStringsArray, ...values: readonly unknown[]): string;
  (options: MessageOptions): Tag<string>;
}

interface Translate {
  (strings: TemplateStringsArray, ...values: readonly unknown[]): Msg;
  (options: MessageOptions): Tag<Msg>;
  readonly string: TranslateString;
}

export interface PluralForms {
  readonly [exact: `_${number}`]: string | undefined;
  readonly zero?: string;
  readonly one?: string;
  readonly two?: string;
  readonly few?: string;
  readonly many?: string;
  readonly other: string;
}

export type SelectForms<T extends string> = { readonly other: string } & { readonly [K in T]?: string };

//
// The tag.
//

const isTemplate = (value: unknown): value is TemplateStringsArray => Array.isArray(value) && "raw" in value;

const fromTemplate = (strings: TemplateStringsArray, values: readonly unknown[], options: MessageOptions | undefined): Msg => {
  const named: Record<string, unknown> = {};
  const pattern = strings.flatMap((text, i): PatternPart[] => {
    const parts: PatternPart[] = text ? [{ kind: "text", value: text }] : [];
    if (i < values.length) {
      named[`_${i}`] = values[i];
      parts.push({ kind: "expression", expression: { arg: { kind: "variable", name: `_${i}` }, fn: undefined, options: {} } });
    }
    return parts;
  });
  return msg(options?.id, writeMessage({ kind: "pattern", inputs: [], pattern }), named);
};

const translateString = ((first: TemplateStringsArray | MessageOptions, ...values: readonly unknown[]) =>
  isTemplate(first)
    ? String(fromTemplate(first, values, undefined))
    : (strings: TemplateStringsArray, ...rest: readonly unknown[]) => String(fromTemplate(strings, rest, first))) as TranslateString;

export const t: Translate = Object.assign(
  (first: TemplateStringsArray | MessageOptions, ...values: readonly unknown[]) =>
    isTemplate(first) ? fromTemplate(first, values, undefined) : (strings: TemplateStringsArray, ...rest: readonly unknown[]) => fromTemplate(strings, rest, first),
  { string: translateString },
) as Translate;

//
// Function forms.
//

/** `plural(count, { one: "# task", other: "# tasks" })`, inside `t`. */
export const plural = (value: number, forms: PluralForms): Msg => msg(undefined, formsMessage("plural", "value", forms as unknown as Record<string, string>), { value });

/** `ordinal(place, { one: "#st", two: "#nd", few: "#rd", other: "#th" })`, inside `t`. */
export const ordinal = (value: number, forms: PluralForms): Msg => msg(undefined, formsMessage("ordinal", "value", forms as unknown as Record<string, string>), { value });

/** `select(status, { online: "online", other: "offline" })`, inside `t`. */
export function select<T extends string>(value: T, forms: SelectForms<T>): Msg {
  return msg(undefined, formsMessage("select", "value", forms as unknown as Record<string, string>), { value });
}
