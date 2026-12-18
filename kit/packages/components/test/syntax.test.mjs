// The code view's tokenizer (src/syntax.ts): TSX and Rust split into the kinds the theme colors.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { drawnRuns, tokenize, tokenizeRust, tokenizeTsx } from "../src/syntax.ts";

/** The tokens of a text as "kind:text" strings, spaces dropped. */
const kinds = (lines) => lines.flat().filter((t) => t.text.trim()).map((t) => `${t.kind}:${t.text.trim()}`);
const has = (lines, ...want) => { const k = kinds(lines); for (const w of want) assert.ok(k.includes(w), `${w} not in ${JSON.stringify(k)}`); };

test("the text is kept: joining the tokens gives the source back, line by line", () => {
  const kit = new URL("../../../", import.meta.url).pathname;
  const files = [
    ...readdirSync(join(kit, "apps/canvas/examples/tsx")).map((f) => ["tsx", join(kit, "apps/canvas/examples/tsx", f)]),
    ...readdirSync(join(kit, "apps/canvas/examples/rust-proposed")).map((f) => ["rust", join(kit, "apps/canvas/examples/rust-proposed", f)]),
    ["rust", join(kit, "crates/kit-macros/examples/styling.rs")],
    ["tsx", join(kit, "packages/components/src/Button.tsx")],
  ];
  for (const [lang, f] of files) {
    const src = readFileSync(f, "utf8");
    const lines = tokenize(src, lang);
    assert.deepEqual(lines.map((l) => l.map((t) => t.text).join("")), src.split("\n"), f);
  }
});

test("TypeScript: keywords, strings, numbers, comments, types and functions", () => {
  const l = tokenizeTsx(`import { useState } from "react";\n// a comment\nconst MAX = 3; let n: number = 0.5;\nfunction go(x) { return Card(x); }\nconst o = { default: 1 }; o.default;`);
  has(l, "keyword:import", "string:\"react\"", "comment:// a comment", "keyword:const", "number:MAX", "number:3",
    "type:number", "number:0.5", "function:go", "type:Card", "keyword:return");
  // A keyword after a dot is a property.
  has(l, "plain:default");
});

test("TypeScript: template strings hold code; a regular expression is a string", () => {
  const l = tokenizeTsx("const s = `a ${count + 1} b`;\nconst r = /x+/g;");
  has(l, "string:`a", "punctuation:${", "plain:count", "number:1", "string:b`", "string:/x+/g");
});

test("TSX: tags, attributes, expressions in braces, text between tags", () => {
  const l = tokenizeTsx(`const a = <Button variant="primary" onPress={() => go(1)} disabled>Save {n} times</Button>;`);
  has(l, "tag:Button", "attribute:variant", "string:\"primary\"", "attribute:onPress", "function:go", "number:1",
    "attribute:disabled", "plain:Save", "plain:n", "plain:times");
  // A generic call is not a tag.
  const g = tokenizeTsx(`const [x, setX] = useState<string[]>([]);`);
  assert.ok(!kinds(g).some((k) => k.startsWith("tag:")), kinds(g).join(" "));
  // Self-closing tags, nested elements and fragments return to code.
  const n = tokenizeTsx(`return (<>\n  <view className="p-2"><Icon icon={star} /></view>\n</>);\nconst after = 1;`);
  has(n, "tag:view", "attribute:className", "tag:Icon", "plain:star", "keyword:const", "number:1");
});

test("Rust: macros, lifetimes, characters, attributes, raw strings, nested comments", () => {
  const l = tokenizeRust(`#[derive(Clone)]\nstruct P<'a> { s: &'a str, c: char }\nfn main() { let c = 'x'; println!("{}", r#"raw "q""#); /* a /* nested */ b */ 42u8; }`);
  has(l, "attribute:#[derive(Clone)]", "keyword:struct", "type:P", "type:'a", "type:str", "type:char", "keyword:fn",
    "function:main", "keyword:let", "string:'x'", "function:println!", "string:\"{}\"", "string:r#\"raw \"q\"\"#",
    "comment:/* a /* nested */ b */", "number:42u8");
});

test("Rust: types by convention, functions by their call", () => {
  const l = tokenizeRust(`let s = Card::new().size(CardSize::Compact).style();\nconst MAX: usize = 3;`);
  has(l, "type:Card", "function:new", "function:size", "type:CardSize", "type:Compact", "function:style", "number:MAX", "type:usize");
});

test("a line is drawn as runs: spaces join the next token, trailing spaces go", () => {
  const runs = drawnRuns([{ kind: "plain", text: "  " }, { kind: "keyword", text: "let" }, { kind: "plain", text: " x" }, { kind: "plain", text: "  " }]);
  assert.deepEqual(runs, [{ kind: "keyword", text: "  let" }, { kind: "plain", text: " x" }]);
});

test("each text is tokenized once", () => {
  const a = tokenize("let x = 1;", "rust");
  assert.equal(tokenize("let x = 1;", "rust"), a);
});
