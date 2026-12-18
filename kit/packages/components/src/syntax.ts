// Syntax coloring for the code view (codeView.tsx): a small scanner of our own for TypeScript
// with JSX, and for Rust, good enough for examples. It splits source text into lines of tokens,
// each with one of ten kinds; the theme gives each kind its ink (`syntax-*`, kit/design/tokens.md).
//
// What it knows: comments (line, block, nested block in Rust), strings (quotes, template strings
// with `${...}` code inside, Rust's raw and byte strings, characters), numbers, keywords, names in
// capitals as types (a convention, not a type check), a name before `(` as a function, JSX tags
// and attributes (with `{...}` code inside), Rust macros (`name!`), lifetimes and attributes
// (`#[...]`). What it does not: it is not a parser, so a regular expression literal or a `<`
// that could be either a comparison or JSX is guessed from the token before it.
//
// It runs once per text: results are kept by language and text, so a component that shows the
// same code again does no work (never per frame, never while scrolling).

export type SyntaxLanguage = "tsx" | "rust" | "plain";

export type TokenKind =
  | "plain" | "keyword" | "string" | "number" | "comment" | "type" | "function" | "tag" | "attribute" | "punctuation";

export interface Token {
  kind: TokenKind;
  text: string;
}

/** One array of tokens per line; a token never spans a line break. */
export type TokenLines = Token[][];

const TS_KEYWORDS = new Set([
  "abstract", "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "declare",
  "default", "delete", "do", "else", "enum", "export", "extends", "false", "finally", "for", "from", "function", "get",
  "if", "implements", "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let", "new", "null", "of",
  "private", "protected", "public", "readonly", "return", "satisfies", "set", "static", "super", "switch", "this",
  "throw", "true", "try", "type", "typeof", "undefined", "var", "void", "while", "with", "yield",
]);
const TS_TYPES = new Set(["string", "number", "boolean", "unknown", "never", "any", "object", "bigint", "symbol"]);

const RUST_KEYWORDS = new Set([
  "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for",
  "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static",
  "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "yield",
]);
const RUST_TYPES = new Set([
  "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "bool", "char", "str",
]);

const isIdentStart = (c: string) => /[A-Za-z_$]/.test(c);
const isIdent = (c: string) => /[A-Za-z0-9_$]/.test(c);
const isDigit = (c: string) => c >= "0" && c <= "9";
const isSpace = (c: string) => c === " " || c === "\t" || c === "\r";

/** Collects tokens into lines, joining neighbours of the same kind and splitting at line breaks. */
class Out {
  lines: TokenLines = [[]];
  push(kind: TokenKind, text: string) {
    const parts = text.split("\n");
    parts.forEach((part, i) => {
      if (i > 0) this.lines.push([]);
      if (!part) return;
      const line = this.lines[this.lines.length - 1];
      const last = line[line.length - 1];
      if (last && last.kind === kind) last.text += part;
      else line.push({ kind, text: part });
    });
  }
}

/** A name's kind by convention: capitals alone are a constant, a capital first a type. */
function nameKind(name: string, src: string, end: number, keywords: Set<string>, types: Set<string>): TokenKind {
  if (keywords.has(name)) return "keyword";
  if (types.has(name)) return "type";
  if (/^[A-Z][A-Z0-9_]+$/.test(name)) return "number";
  if (/^[A-Z]/.test(name)) return "type";
  let j = end;
  while (isSpace(src[j] ?? "")) j++;
  if (src[j] === "(") return "function";
  return "plain";
}

function readNumber(src: string, i: number): number {
  let j = i;
  if (src[j] === "0" && /[xXbBoO]/.test(src[j + 1] ?? "")) j += 2;
  while (j < src.length && /[0-9A-Fa-f_.]/.test(src[j])) {
    if (src[j] === "." && !isDigit(src[j + 1] ?? "")) break;
    j++;
  }
  // A type suffix (Rust's 1u8, 2.0f32) or a bigint's n.
  while (j < src.length && /[a-z0-9]/.test(src[j])) j++;
  return j;
}

// ------------------------------------------------------------------ TypeScript and JSX

type Mode =
  | { m: "code"; depth: number }    // code; ends at the `}` that closes depth 0 (inside a `${` or a JSX `{`)
  | { m: "template" }               // inside a template string, after its opening backtick or a `}`
  | { m: "tag" }                    // inside a JSX opening tag, after its name
  | { m: "children" }               // between a JSX element's tags
  | { m: "close" };                 // inside a JSX closing tag

/** Tokenizes TypeScript with JSX. */
export function tokenizeTsx(src: string): TokenLines {
  const out = new Out();
  const stack: Mode[] = [{ m: "code", depth: 0 }];
  let i = 0;
  // The last significant token in code, to tell JSX and regular expressions from operators.
  const last: { prev: Token | null } = { prev: null };
  const emit = (kind: TokenKind, text: string) => {
    out.push(kind, text);
    if (kind !== "comment" && text.trim()) last.prev = { kind, text };
  };
  const expressionStart = () => {
    const p = last.prev;
    if (!p) return true;
    if (p.kind === "punctuation") return !/[)\]]$/.test(p.text);
    if (p.kind === "keyword") return ["return", "case", "default", "else", "in", "of", "typeof", "await", "yield", "do"].includes(p.text);
    return false;
  };

  // Opens a JSX tag at src[i] === "<"; returns the index after the tag's name.
  const openTag = () => {
    emit("punctuation", "<");
    i++;
    if (src[i] === ">") { emit("punctuation", ">"); i++; stack.push({ m: "children" }); return; }
    let j = i;
    while (j < src.length && (isIdent(src[j]) || src[j] === "." || src[j] === "-")) j++;
    emit("tag", src.slice(i, j));
    i = j;
    stack.push({ m: "tag" });
  };

  while (i < src.length) {
    const mode = stack[stack.length - 1];
    const c = src[i];

    if (mode.m === "template") {
      if (c === "`") { emit("string", "`"); i++; stack.pop(); continue; }
      if (c === "$" && src[i + 1] === "{") { emit("punctuation", "${"); i += 2; stack.push({ m: "code", depth: 0 }); continue; }
      let j = i;
      while (j < src.length && src[j] !== "`" && !(src[j] === "$" && src[j + 1] === "{")) j += src[j] === "\\" ? 2 : 1;
      emit("string", src.slice(i, j));
      i = j;
      continue;
    }

    if (mode.m === "children") {
      if (c === "<" && src[i + 1] === "/") {
        emit("punctuation", "</");
        i += 2;
        let j = i;
        while (j < src.length && (isIdent(src[j]) || src[j] === "." || src[j] === "-")) j++;
        emit("tag", src.slice(i, j));
        i = j;
        stack[stack.length - 1] = { m: "close" };
        continue;
      }
      if (c === "<") { openTag(); continue; }
      if (c === "{") { emit("punctuation", "{"); i++; stack.push({ m: "code", depth: 0 }); continue; }
      let j = i;
      while (j < src.length && src[j] !== "<" && src[j] !== "{") j++;
      emit("plain", src.slice(i, j));
      i = j;
      continue;
    }

    if (mode.m === "close") {
      if (c === ">") { emit("punctuation", ">"); i++; stack.pop(); continue; }
      emit("plain", c);
      i++;
      continue;
    }

    if (mode.m === "tag") {
      if (isSpace(c) || c === "\n") { let j = i; while (j < src.length && (isSpace(src[j]) || src[j] === "\n")) j++; emit("plain", src.slice(i, j)); i = j; continue; }
      if (c === "/" && src[i + 1] === ">") { emit("punctuation", "/>"); i += 2; stack.pop(); continue; }
      if (c === ">") { emit("punctuation", ">"); i++; stack[stack.length - 1] = { m: "children" }; continue; }
      if (c === "{") { emit("punctuation", "{"); i++; stack.push({ m: "code", depth: 0 }); continue; }
      if (c === '"' || c === "'") {
        let j = i + 1;
        while (j < src.length && src[j] !== c) j++;
        emit("string", src.slice(i, j + 1));
        i = j + 1;
        continue;
      }
      if (isIdentStart(c)) {
        let j = i;
        while (j < src.length && (isIdent(src[j]) || src[j] === "-" || src[j] === ":")) j++;
        emit("attribute", src.slice(i, j));
        i = j;
        continue;
      }
      emit("punctuation", c);
      i++;
      continue;
    }

    // Code.
    if (isSpace(c) || c === "\n") {
      let j = i;
      while (j < src.length && (isSpace(src[j]) || src[j] === "\n")) j++;
      out.push("plain", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "/" && src[i + 1] === "/") {
      let j = src.indexOf("\n", i);
      if (j < 0) j = src.length;
      emit("comment", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "/" && src[i + 1] === "*") {
      let j = src.indexOf("*/", i + 2);
      j = j < 0 ? src.length : j + 2;
      emit("comment", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === '"' || c === "'") {
      let j = i + 1;
      while (j < src.length && src[j] !== c && src[j] !== "\n") j += src[j] === "\\" ? 2 : 1;
      emit("string", src.slice(i, j + 1));
      i = j + 1;
      continue;
    }
    if (c === "`") { emit("string", "`"); i++; stack.push({ m: "template" }); continue; }
    if (isDigit(c) || (c === "." && isDigit(src[i + 1] ?? ""))) {
      const j = readNumber(src, i);
      emit("number", src.slice(i, j));
      i = j;
      continue;
    }
    if (isIdentStart(c)) {
      let j = i;
      while (j < src.length && isIdent(src[j])) j++;
      const name = src.slice(i, j);
      // A property after a dot is never a keyword (`props.default`).
      const afterDot = last.prev?.text === "." || last.prev?.text === "?.";
      const kind = afterDot && TS_KEYWORDS.has(name) ? "plain" : nameKind(name, src, j, TS_KEYWORDS, TS_TYPES);
      emit(kind, name);
      i = j;
      continue;
    }
    if (c === "<" && expressionStart() && (isIdentStart(src[i + 1] ?? "") || src[i + 1] === ">")) {
      openTag();
      continue;
    }
    if (c === "/" && expressionStart()) {
      // A regular expression literal.
      let j = i + 1;
      let cls = false;
      while (j < src.length && src[j] !== "\n" && (cls || src[j] !== "/")) {
        if (src[j] === "\\") j++;
        else if (src[j] === "[") cls = true;
        else if (src[j] === "]") cls = false;
        j++;
      }
      j++;
      while (j < src.length && /[a-z]/.test(src[j])) j++;
      emit("string", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "{") {
      if (mode.m === "code") mode.depth++;
      emit("punctuation", c);
      i++;
      continue;
    }
    if (c === "}") {
      if (mode.m === "code" && mode.depth === 0 && stack.length > 1) {
        stack.pop();
        // The `}` closing a template's `${` reads as part of the string's markup.
        emit("punctuation", "}");
        i++;
        continue;
      }
      if (mode.m === "code") mode.depth--;
      emit("punctuation", c);
      i++;
      continue;
    }
    // Operators: one run of symbols, so `=>`, `===` and `?.` stay whole.
    let j = i + 1;
    if (!"()[]{};,".includes(c)) while (j < src.length && "=<>!&|+-*%?:.^~".includes(src[j]) && !(src[j] === "<" && isIdentStart(src[j + 1] ?? ""))) j++;
    emit("punctuation", src.slice(i, j));
    i = j;
  }
  return out.lines;
}

// ------------------------------------------------------------------ Rust

/** Tokenizes Rust. */
export function tokenizeRust(src: string): TokenLines {
  const out = new Out();
  let i = 0;
  while (i < src.length) {
    const c = src[i];
    if (isSpace(c) || c === "\n") {
      let j = i;
      while (j < src.length && (isSpace(src[j]) || src[j] === "\n")) j++;
      out.push("plain", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "/" && src[i + 1] === "/") {
      let j = src.indexOf("\n", i);
      if (j < 0) j = src.length;
      out.push("comment", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "/" && src[i + 1] === "*") {
      // Block comments nest in Rust.
      let depth = 0;
      let j = i;
      while (j < src.length) {
        if (src[j] === "/" && src[j + 1] === "*") { depth++; j += 2; continue; }
        if (src[j] === "*" && src[j + 1] === "/") { depth--; j += 2; if (depth === 0) break; continue; }
        j++;
      }
      out.push("comment", src.slice(i, j));
      i = j;
      continue;
    }
    // Raw strings: r"..", r#".."#, br#".."#.
    const raw = /^b?r(#*)"/.exec(src.slice(i, i + 40));
    if (raw) {
      const close = '"' + raw[1];
      const start = i + raw[0].length;
      let j = src.indexOf(close, start);
      j = j < 0 ? src.length : j + close.length;
      out.push("string", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === '"' || (c === "b" && src[i + 1] === '"')) {
      let j = i + (c === "b" ? 2 : 1);
      while (j < src.length && src[j] !== '"') j += src[j] === "\\" ? 2 : 1;
      out.push("string", src.slice(i, j + 1));
      i = j + 1;
      continue;
    }
    if (c === "'") {
      // A character ('a', '\n', '\u{1F600}') or a lifetime ('a, 'static).
      const ch = /^'(\\(u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'/.exec(src.slice(i, i + 12));
      if (ch) { out.push("string", ch[0]); i += ch[0].length; continue; }
      let j = i + 1;
      while (j < src.length && isIdent(src[j])) j++;
      out.push("type", src.slice(i, j));
      i = j;
      continue;
    }
    if (c === "#" && (src[i + 1] === "[" || (src[i + 1] === "!" && src[i + 2] === "["))) {
      // An attribute, to its closing bracket.
      let j = src.indexOf("[", i);
      let depth = 0;
      for (; j < src.length; j++) {
        if (src[j] === "[") depth++;
        else if (src[j] === "]" && --depth === 0) { j++; break; }
      }
      out.push("attribute", src.slice(i, j));
      i = j;
      continue;
    }
    if (isDigit(c)) {
      const j = readNumber(src, i);
      out.push("number", src.slice(i, j));
      i = j;
      continue;
    }
    if (isIdentStart(c)) {
      let j = i;
      while (j < src.length && isIdent(src[j])) j++;
      const name = src.slice(i, j);
      if (src[j] === "!" && src[j + 1] !== "=") {
        out.push("function", name + "!");
        i = j + 1;
        continue;
      }
      // The name a `fn` declares is a function.
      const before = src.slice(Math.max(0, i - 3), i);
      const kind = /fn\s$/.test(before) ? "function" : nameKind(name, src, j, RUST_KEYWORDS, RUST_TYPES);
      out.push(kind, name);
      i = j;
      continue;
    }
    let j = i + 1;
    if (!"()[]{};,".includes(c)) while (j < src.length && "=<>!&|+-*/%?:.^~@".includes(src[j])) j++;
    out.push("punctuation", src.slice(i, j));
    i = j;
  }
  return out.lines;
}

/** A line's tokens as drawn: spaces join the token after them (a text element of spaces alone
 *  may be measured without them), and spaces at the end of a line are dropped. */
export function drawnRuns(line: readonly Token[]): Token[] {
  const out: Token[] = [];
  let pending = "";
  for (const t of line) {
    if (!t.text.trim()) { pending += t.text; continue; }
    out.push({ kind: t.kind, text: pending + t.text });
    pending = "";
  }
  return out;
}

// ------------------------------------------------------------------ the entry point

const cache = new Map<string, TokenLines>();

/** The text's tokens, one array per line, worked out once per language and text. */
export function tokenize(code: string, language: SyntaxLanguage): TokenLines {
  const key = `${language}\u0000${code}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const lines = language === "tsx" ? tokenizeTsx(code) : language === "rust" ? tokenizeRust(code) : code.split("\n").map((l) => (l ? [{ kind: "plain" as const, text: l }] : []));
  cache.set(key, lines);
  return lines;
}
