// The part of Unicode MessageFormat 2 (MF2) that our messages use: parse, write in the one
// canonical form that ids are made from, and format with a language's plural rules into parts
// (text and markup). What is and is not supported is listed in the package's README. Our own
// implementation (D95), written from the standard's text, not from a library's code.

//
// Types.
//

/** A value or a literal, with its function: `{$count :integer}`, `{|text|}`. */
export interface Expression {
  readonly arg: { readonly kind: "variable"; readonly name: string } | { readonly kind: "literal"; readonly value: string } | undefined;
  readonly fn: string | undefined;
  readonly options: Readonly<Record<string, string>>;
}

export type PatternPart =
  | { readonly kind: "text"; readonly value: string }
  | { readonly kind: "expression"; readonly expression: Expression }
  | { readonly kind: "markup"; readonly markup: "open" | "close" | "standalone"; readonly name: string };

export type Pattern = readonly PatternPart[];

/** A variant's key: a literal, or `*` (the catch-all, written `other` in our components). */
export type Key = { readonly kind: "literal"; readonly value: string } | { readonly kind: "*" };

export interface Variant {
  readonly keys: readonly Key[];
  readonly pattern: Pattern;
}

export type Message =
  | { readonly kind: "pattern"; readonly inputs: readonly Input[]; readonly pattern: Pattern }
  | { readonly kind: "select"; readonly inputs: readonly Input[]; readonly selectors: readonly string[]; readonly variants: readonly Variant[] };

/** `.input {$count :integer}`: a value given by the caller, with the function that reads it. */
export interface Input {
  readonly name: string;
  readonly fn: string;
  readonly options: Readonly<Record<string, string>>;
}

/** A formatted message: text, and the markup around parts of it. */
export type FormattedPart =
  | { readonly kind: "text"; readonly value: string }
  | { readonly kind: "markup"; readonly markup: "open" | "close" | "standalone"; readonly name: string };

/** A language's rules, as formatting needs them. */
export interface LanguageRules {
  readonly plural: (n: number, type: "cardinal" | "ordinal") => string;
  readonly number: (n: number, fn: "integer" | "number") => string;
  readonly isRightToLeft: boolean;
}

export class MessageSyntaxError extends Error {
  readonly offset: number;
  constructor(message: string, offset: number) {
    super(`${message} (at character ${offset + 1})`);
    this.offset = offset;
  }
}

//
// Constants.
//

/** The functions we read: numbers for plural, ordinal and exact choices, strings for a choice by name. */
const FUNCTIONS = new Set(["integer", "number", "string"]);
/** What a number's `select` may be; no other option is followed, so none other is read. */
const SELECTS = new Set(["plural", "ordinal", "exact"]);
const NAME_START = /[A-Za-z_]/;
const NAME_CHAR = /[A-Za-z0-9_.-]/;
const NUMBER = /^-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?$/;
const SPACE = /[ \t\n\r\u3000]/;
/** The ranges Unicode keeps for right-to-left scripts, and the right-to-left mark. */
const RIGHT_TO_LEFT = /[\u0590-\u08FF\u200F\uFB1D-\uFDFF\uFE70-\uFEFE\u{10800}-\u{10FFF}\u{1E800}-\u{1EFFF}]/u;
/** What opens or closes a direction: embeddings, overrides and isolates. */
const DIRECTION_CONTROLS = /[\u202A-\u202E\u2066-\u2069]/g;
/** A line of a value: what ends a paragraph also ends every isolate that is open. */
const LINE = /[^\n\r\x1C-\x1E\x85\u2029]+/g;

//
// Parse.
//

/** Parses a message; anything outside the supported subset is a MessageSyntaxError that says so. */
export function parseMessage(source: string): Message {
  let at = 0;
  const fail = (what: string): never => {
    throw new MessageSyntaxError(what, at);
  };
  const peek = (s: string) => source.startsWith(s, at);
  const spaces = () => {
    while (at < source.length && SPACE.test(source[at])) {
      at++;
    }
  };
  const requireSpace = () => {
    if (at >= source.length || !SPACE.test(source[at])) {
      fail("expected a space");
    }
    spaces();
  };
  const expect = (s: string) => {
    if (!peek(s)) {
      fail(`expected "${s}"`);
    }
    at += s.length;
  };
  const name = () => {
    if (at >= source.length || !NAME_START.test(source[at])) {
      fail("expected a name");
    }
    const start = at;
    while (at < source.length && NAME_CHAR.test(source[at])) {
      at++;
    }
    return source.slice(start, at);
  };
  const quoted = () => {
    expect("|");
    let value = "";
    while (!peek("|")) {
      if (at >= source.length) {
        fail('a literal opened with "|" is never closed');
      }
      if (source[at] === "\\") {
        const next = source[at + 1];
        if (next !== "\\" && next !== "|" && next !== "{" && next !== "}") {
          fail("a backslash escapes only \\, |, { and }");
        }
        value += next;
        at += 2;
      } else {
        value += source[at++];
      }
    }
    at++;
    return value;
  };
  const literal = () => {
    if (peek("|")) {
      return quoted();
    }
    const start = at;
    while (at < source.length && (NAME_CHAR.test(source[at]) || source[at] === "+")) {
      at++;
    }
    const value = source.slice(start, at);
    if (!value || !(NUMBER.test(value) || NAME_START.test(value[0]))) {
      at = start;
      fail("expected a literal: a name, a number or |quoted text|");
    }
    return value;
  };
  const options = (allowVariables: boolean) => {
    const out: Record<string, string> = {};
    while (true) {
      const before = at;
      spaces();
      if (at === before || peek("}") || peek("/}") || peek("@")) {
        if (peek("@")) {
          fail("attributes (@name) are not supported");
        }
        at = before;
        return out;
      }
      const key = name();
      if (key in out) {
        fail(`the option ${key} is given twice`);
      }
      spaces();
      expect("=");
      spaces();
      if (peek("$")) {
        if (!allowVariables) {
          fail("an option's value is a literal here");
        }
        fail("an option whose value is a variable is not supported");
      }
      out[key] = literal();
    }
  };
  const expression = (): PatternPart => {
    expect("{");
    spaces();
    if (peek("#") || peek("/")) {
      const markup = peek("#") ? "open" : "close";
      at++;
      const tag = name();
      if (markup === "open") {
        const opts = options(false);
        if (Object.keys(opts).length) {
          fail("options on markup are not supported");
        }
      }
      spaces();
      if (markup === "open" && peek("/}")) {
        at += 2;
        return { kind: "markup", markup: "standalone", name: tag };
      }
      expect("}");
      return { kind: "markup", markup, name: tag };
    }
    let arg: Expression["arg"];
    if (peek("$")) {
      at++;
      arg = { kind: "variable", name: name() };
    } else if (peek(":")) {
      fail("a function with no value before it is not supported");
    } else {
      arg = { kind: "literal", value: literal() };
    }
    let fn: string | undefined;
    let opts: Record<string, string> = {};
    const before = at;
    spaces();
    if (peek(":")) {
      if (at === before) {
        fail("expected a space before the function");
      }
      at++;
      fn = name();
      if (!FUNCTIONS.has(fn)) {
        fail(`the function :${fn} is not supported`);
      }
      opts = options(true);
      const ignored = Object.entries(opts).find(([key, value]) => fn === "string" || key !== "select" || !SELECTS.has(value));
      if (ignored) {
        fail(`the option ${ignored.join("=")} of :${fn} is not supported (it reads ${fn === "string" ? "none" : `select=${[...SELECTS].join("|")}`})`);
      }
      spaces();
    }
    if (peek("@")) {
      fail("attributes (@name) are not supported");
    }
    expect("}");
    return { kind: "expression", expression: { arg, fn, options: opts } };
  };
  const pattern = (until: string | undefined): PatternPart[] => {
    const parts: PatternPart[] = [];
    let text = "";
    while (at < source.length && !(until && peek(until))) {
      const c = source[at];
      if (c === "\\") {
        const next = source[at + 1];
        if (next !== "\\" && next !== "{" && next !== "}" && next !== "|") {
          fail("a backslash escapes only \\, {, } and |");
        }
        text += next;
        at += 2;
      } else if (c === "{") {
        if (text) {
          parts.push({ kind: "text", value: text });
          text = "";
        }
        parts.push(expression());
      } else if (c === "}") {
        fail('a "}" in text is written "\\}"');
      } else {
        text += c;
        at++;
      }
    }
    if (until && !peek(until)) {
      fail(`expected "${until}"`);
    }
    if (text) {
      parts.push({ kind: "text", value: text });
    }
    return parts;
  };
  const quotedPattern = () => {
    expect("{{");
    const parts = pattern("}}");
    expect("}}");
    return parts;
  };

  // A message that starts with "." or "{{" (after spaces) is complex; any other is a pattern.
  spaces();
  if (!peek(".") && !peek("{{")) {
    at = 0;
    const parts = pattern(undefined);
    checkMarkup(parts, fail);
    return { kind: "pattern", inputs: [], pattern: parts };
  }
  const inputs: Input[] = [];
  while (peek(".input")) {
    at += ".input".length;
    spaces();
    const start = at;
    const part = expression();
    if (part.kind !== "expression" || part.expression.arg?.kind !== "variable" || !part.expression.fn) {
      at = start;
      fail(".input declares a value with its function: .input {$name :function}");
    }
    const { arg, fn, options: opts } = (part as { expression: Expression }).expression;
    const declared = (arg as { name: string }).name;
    if (inputs.some((i) => i.name === declared)) {
      at = start;
      fail(`$${declared} is declared twice`);
    }
    inputs.push({ name: declared, fn: fn as string, options: opts });
    spaces();
  }
  if (peek(".local")) {
    fail(".local is not supported");
  }
  if (peek("{{")) {
    const parts = quotedPattern();
    spaces();
    if (at < source.length) {
      fail("nothing may follow the message's pattern");
    }
    checkMarkup(parts, fail);
    return { kind: "pattern", inputs, pattern: parts };
  }
  expect(".match");
  const selectors: string[] = [];
  while (true) {
    const before = at;
    spaces();
    if (!peek("$")) {
      at = before;
      break;
    }
    if (at === before) {
      fail("expected a space before the selector");
    }
    at++;
    const selector = name();
    if (!inputs.some((i) => i.name === selector)) {
      fail(`$${selector} is chosen on without a function: declare it with .input {$${selector} :function}`);
    }
    selectors.push(selector);
  }
  if (!selectors.length) {
    fail(".match names at least one value");
  }
  const variants: Variant[] = [];
  spaces();
  while (at < source.length) {
    const keys: Key[] = [];
    while (!peek("{{")) {
      if (keys.length && !SPACE.test(source[at - 1])) {
        fail("keys are separated by spaces");
      }
      if (peek("*")) {
        at++;
        keys.push({ kind: "*" });
      } else {
        keys.push({ kind: "literal", value: literal() });
      }
      spaces();
    }
    if (keys.length !== selectors.length) {
      fail(`a variant has ${keys.length} keys for ${selectors.length} selectors`);
    }
    const parts = quotedPattern();
    checkMarkup(parts, fail);
    variants.push({ keys, pattern: parts });
    spaces();
  }
  if (!variants.some((v) => v.keys.every((k) => k.kind === "*"))) {
    fail("a .match needs a variant whose keys are all *");
  }
  return { kind: "select", inputs, selectors, variants };
}

/** Markup must open and close in order, as the English does; an unclosed tag is an error here. */
function checkMarkup(parts: Pattern, fail: (what: string) => never) {
  const open: string[] = [];
  parts.forEach((p) => {
    if (p.kind !== "markup") {
      return;
    }
    if (p.markup === "open") {
      open.push(p.name);
    } else if (p.markup === "close") {
      if (open.pop() !== p.name) {
        fail(`{/${p.name}} closes a tag that is not open`);
      }
    }
  });
  if (open.length) {
    fail(`{#${open[open.length - 1]}} is opened and never closed`);
  }
}

//
// Write.
//

const escapeText = (s: string) => s.replace(/[\\{}]/g, (c) => "\\" + c);
const writeLiteral = (s: string) => (NUMBER.test(s) || /^[A-Za-z_][A-Za-z0-9_.-]*$/.test(s) ? s : "|" + s.replace(/[\\|]/g, (c) => "\\" + c) + "|");
const writeOptions = (o: Readonly<Record<string, string>>) => Object.entries(o).map(([k, v]) => ` ${k}=${writeLiteral(v)}`).join("");

export function writePattern(parts: Pattern): string {
  return parts
    .map((p) => {
      if (p.kind === "text") {
        return escapeText(p.value);
      }
      if (p.kind === "markup") {
        return p.markup === "open" ? `{#${p.name}}` : p.markup === "close" ? `{/${p.name}}` : `{#${p.name}/}`;
      }
      const { arg, fn, options } = p.expression;
      const a = !arg ? "" : arg.kind === "variable" ? "$" + arg.name : writeLiteral(arg.value);
      const f = fn ? `${a ? " " : ""}:${fn}${writeOptions(options)}` : "";
      return `{${a}${f}}`;
    })
    .join("");
}

/**
 * The canonical text of a message: what ids are made from, and what the build writes. A plain
 * pattern as it is (quoted `{{…}}` only when it would read as complex); a choice as
 * `.input` lines, a `.match` line, and one line per variant, `key {{pattern}}`.
 */
export function writeMessage(m: Message): string {
  const inputs = m.inputs.map((i) => `.input {$${i.name} :${i.fn}${writeOptions(i.options)}}`);
  if (m.kind === "pattern") {
    const text = writePattern(m.pattern);
    const isComplex = inputs.length > 0 || /^[ \t\n\r\u3000]*(\.|\{\{)/.test(text) || /^[ \t\n\r\u3000]/.test(text);
    return isComplex ? [...inputs, `{{${text}}}`].join("\n") : text;
  }
  return [
    ...inputs,
    ".match " + m.selectors.map((s) => "$" + s).join(" "),
    ...m.variants.map((v) => v.keys.map((k) => (k.kind === "*" ? "*" : writeLiteral(k.value))).join(" ") + ` {{${writePattern(v.pattern)}}}`),
  ].join("\n");
}

/** The text of a message that is text alone: undefined for one with a value, a tag or a choice. */
export function plainText(message: string): string | undefined {
  const m = parseMessage(message);
  return m.kind === "pattern" && m.pattern.every((p) => p.kind === "text") ? m.pattern.map((p) => p.value).join("") : undefined;
}

//
// Format.
//

/**
 * Formats a message with its values into parts. A value that is missing shows as `{$name}`, as
 * MF2's fallback has it, and a choice on it takes the `*` variant. Values that are not numbers
 * or strings are made text with String(): a message value formats itself.
 */
export function formatMessage(m: Message, values: Readonly<Record<string, unknown>>, rules: LanguageRules): FormattedPart[] {
  const declared = new Map(m.inputs.map((i) => [i.name, i]));
  const pattern = m.kind === "pattern" ? m.pattern : choose(m, values, declared, rules);
  const out: FormattedPart[] = [];
  const push = (value: string) => {
    const last = out[out.length - 1];
    if (last?.kind === "text") {
      out[out.length - 1] = { kind: "text", value: last.value + value };
    } else if (value) {
      out.push({ kind: "text", value });
    }
  };
  pattern.forEach((p) => {
    if (p.kind === "text") {
      push(p.value);
    } else if (p.kind === "markup") {
      out.push({ kind: "markup", markup: p.markup, name: p.name });
    } else {
      push(formatExpression(p.expression, values, declared, rules));
    }
  });
  return out;
}

function formatExpression(e: Expression, values: Readonly<Record<string, unknown>>, declared: Map<string, Input>, rules: LanguageRules): string {
  if (e.arg?.kind === "literal") {
    return e.arg.value;
  }
  const name = (e.arg as { name: string }).name;
  if (!(name in values) || values[name] === undefined) {
    return `{$${name}}`;
  }
  const value = values[name];
  const fn = e.fn ?? declared.get(name)?.fn;
  if (typeof value === "string") {
    return isolated(value.replace(DIRECTION_CONTROLS, ""), rules);
  }
  return isolated(typeof value === "number" && fn !== "string" ? rules.number(value, fn === "integer" ? "integer" : "number") : String(value), rules);
}

/** A value's text as the message around it may hold it: where right-to-left text is involved,
 *  each of its lines stands in an isolate, so that a name a person or another program chose
 *  cannot reorder the message (the proposal's section 9.4). */
function isolated(text: string, rules: LanguageRules): string {
  return rules.isRightToLeft || RIGHT_TO_LEFT.test(text) ? text.replace(LINE, "\u2068$&\u2069") : text;
}

/** MF2's selection: for each selector, the keys that match in order of preference (an exact
 *  value before a plural category); the variants whose keys all match or are `*`; then the
 *  best by the first selector, ties broken by the next. */
function choose(m: Extract<Message, { kind: "select" }>, values: Readonly<Record<string, unknown>>, declared: Map<string, Input>, rules: LanguageRules): Pattern {
  const preferred = m.selectors.map((s) => {
    const input = declared.get(s) as Input;
    const value = values[s];
    if (value === undefined) {
      return [];
    }
    if (input.fn === "string") {
      return [String(value)];
    }
    // A text is a number when it is written as one.
    const given = typeof value === "number" ? value : NUMBER.test(String(value)) ? Number(value) : NaN;
    if (Number.isNaN(given)) {
      return [];
    }
    // :integer chooses on the number it shows, rounded half away from zero as it is formatted.
    const n = input.fn === "integer" ? Math.sign(given) * Math.round(Math.abs(given)) : given;
    const exact = m.variants.flatMap((v) => v.keys).filter((k): k is { kind: "literal"; value: string } => k.kind === "literal" && NUMBER.test(k.value) && Number(k.value) === n);
    const select = input.options.select ?? "plural";
    const category = select === "exact" ? [] : [rules.plural(n, select === "ordinal" ? "ordinal" : "cardinal")];
    return [...new Set([...exact.map((k) => k.value), ...category])];
  });
  const rank = (v: Variant, i: number) => {
    const k = v.keys[i];
    return k.kind === "*" ? preferred[i].length : preferred[i].indexOf(k.value);
  };
  const candidates = m.variants.filter((v) => v.keys.every((k, i) => k.kind === "*" || preferred[i].includes(k.value)));
  const best = candidates.reduce((a, b) => {
    const i = m.selectors.findIndex((_, j) => rank(a, j) !== rank(b, j));
    return i >= 0 && rank(b, i) < rank(a, i) ? b : a;
  });
  return best.pattern;
}
