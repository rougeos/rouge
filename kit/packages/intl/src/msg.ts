// A message value (D217): what `<Tr>` and `t` give, an id, the English message in MF2 and its
// values, formatted where it is shown. Made text with String() it formats itself in the current
// language; given to React as a child it is that text, or, for a message with elements inside,
// the text with the elements around their words.
import { cloneElement, type ReactElement, type ReactNode } from "react";
import { formatMessage, parseMessage, type FormattedPart, type Message } from "./messageFormat.ts";
import { translationOf } from "./catalog.ts";
import { currentChoice, ENGLISH, PSEUDO_CLOSE, PSEUDO_OPEN, pseudoMessage, pseudoPadding } from "./language.ts";

//
// Constants.
//

/** How code that cannot import this package (the reconciler) knows a message value. */
export const MESSAGE = Symbol.for("rouge-kit.message");

const parsed = new Map<string, Message>();
const pseudo = new Map<string, Message>();

//
// The message value.
//

export class Msg {
  readonly [MESSAGE] = true;
  /** The id the build made from the English and its context, or the one written; none for a message the build did not see. */
  readonly id: string | undefined;
  /** The English, in MF2. */
  readonly message: string;
  readonly values: Readonly<Record<string, unknown>>;
  /** The elements of the message's markup, by tag (`{#link}…{/link}` takes `link`). */
  readonly elements: Readonly<Record<string, ReactElement>> | undefined;

  constructor(id: string | undefined, message: string, values: Readonly<Record<string, unknown>>, elements: Readonly<Record<string, ReactElement>> | undefined) {
    this.id = id;
    this.message = message;
    this.values = values;
    this.elements = elements;
  }

  /** The message in the current language, as text and markup. */
  parts(): FormattedPart[] {
    let m = parsed.get(this.message);
    if (!m) {
      m = parseMessage(this.message);
      parsed.set(this.message, m);
    }
    const { language, rules, catalog } = currentChoice();
    if (language !== "pseudo-long") {
      const translation = catalog && this.id !== undefined ? translationOf(catalog, this.id, m, this.message) : undefined;
      return translation ? formatMessage(translation, this.values, rules) : formatMessage(m, this.values, ENGLISH);
    }
    let p = pseudo.get(this.message);
    if (!p) {
      p = pseudoMessage(m);
      pseudo.set(this.message, p);
    }
    const english = formatMessage(m, this.values, ENGLISH).reduce((n, part) => n + (part.kind === "text" ? part.value.length : 0), 0);
    // The brackets join the text they touch, so that the parts stay as the English's are.
    const parts = formatMessage(p, this.values, ENGLISH);
    const head = parts[0];
    const opened: FormattedPart[] = head?.kind === "text" ? [{ kind: "text", value: PSEUDO_OPEN + head.value }, ...parts.slice(1)] : [{ kind: "text", value: PSEUDO_OPEN }, ...parts];
    const tail = opened[opened.length - 1];
    const close = pseudoPadding(english) + PSEUDO_CLOSE;
    return tail.kind === "text" ? [...opened.slice(0, -1), { kind: "text", value: tail.value + close }] : [...opened, { kind: "text", value: close }];
  }

  /** The text: markup leaves its words. */
  toString(): string {
    return this.parts().reduce((s, part) => s + (part.kind === "text" ? part.value : ""), "");
  }

  /** As React children: the text, or the text and the message's elements around their words. */
  *[Symbol.iterator](): Iterator<ReactNode> {
    const parts = this.parts();
    if (!this.elements || !parts.some((p) => p.kind === "markup")) {
      yield this.toString();
      return;
    }
    const elements = this.elements;
    const stack: { name: string; children: ReactNode[] }[] = [{ name: "", children: [] }];
    let n = 0;
    const place = (name: string, children: ReactNode[]) => {
      const element = elements[name];
      const node = element ? cloneElement(element, { key: `${name}-${n++}` }, ...children) : children;
      stack[stack.length - 1].children.push(node);
    };
    parts.forEach((p) => {
      if (p.kind === "text") {
        stack[stack.length - 1].children.push(p.value);
      } else if (p.markup === "open") {
        stack.push({ name: p.name, children: [] });
      } else if (p.markup === "close") {
        const open = stack.pop() as { name: string; children: ReactNode[] };
        place(open.name, open.children);
      } else {
        place(p.name, []);
      }
    });
    yield* stack[0].children;
  }
}

/** What the build writes for each `<Tr>` and `t`: the id, the English and the named values. */
export function msg(id: string | undefined, message: string, values: Readonly<Record<string, unknown>> = {}, elements?: Readonly<Record<string, ReactElement>>): Msg {
  return new Msg(id, message, values, elements);
}

/** A message value, from this package or (through the shared symbol) from another copy of it. */
export const isMsg = (value: unknown): value is Msg => typeof value === "object" && value !== null && (value as Record<symbol, unknown>)[MESSAGE] === true;

/** Text a prop of ours takes: a string, or a message formatted where it is shown. */
export type Text = string | Msg;

/** A text as it is written in the source, in English: for what must be the same in every
 *  language (a test id, a key, a menu item's value), never for what is shown. */
export const sourceOf = (text: Text): string => (typeof text === "string" ? text : text.message);
