// The Style sections of the code examples, read from their files, so that the TSX and the Rust
// of an example can be proved to declare the same components and to resolve to the same styles
// (kit/docs/component-style.md; T162).
//
// - `tsxStyles(text)` reads every Tiwi declaration of a TSX file: `const Name = tiwi.view\`…\``
//   or `tiwi(Base)\`…\``, its classes and its variants.
// - `rustStyles(text)` reads every item of the `tiwi! { … }` blocks of a Rust file.
// - Both give the same shape, so a test compares them as values.
// - `node apps/canvas/examples/styles.mjs --write` writes the two halves of the style equality
//   test from the files as they are: tests/style-conformance/examples.tsx (the TSX declarations,
//   copied as written) and crates/kit-macros/tests/generated/examples.rs (the tiwi! blocks,
//   copied as written). The unit test fails when either is not what this would write, so the
//   declarations compared are always the ones the pages show.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const kit = resolve(here, "../../..");
export const TS_OUT = resolve(kit, "tests/style-conformance/examples.tsx");
export const RUST_OUT = resolve(kit, "crates/kit-macros/tests/generated/examples.rs");
const LAYOUT = ["row.tsx", "column.tsx"].map((f) => resolve(kit, "packages/components/src", f));
/** The components an example's Tiwi components may extend, besides the host elements. */
export const BASES = ["Row", "Column"];

const KINDS = ["view", "text", "input", "scroll", "icon"];
const snake = (s) => s.replace(/[A-Z]/g, (c) => "_" + c.toLowerCase());
const pascal = (s) => s.split("_").filter(Boolean).map((p) => p[0].toUpperCase() + p.slice(1)).join("");
const words = (s) => s.split(/\s+/).filter(Boolean);
const IDENT = /^[a-z_][a-z0-9_]*$/;

/** A file's Style section: from its `// Style.` separator to the next separator, or the whole
 *  file when it has none. */
export function styleSection(text) {
  const m = /^\/\/\n\/\/ Style\.\n\/\/\n/m.exec(text);
  if (!m) return /^\/\/\n\/\/ [A-Z]\w*\.\n\/\/\n/m.test(text) ? "" : text;
  const rest = text.slice(m.index + m[0].length);
  const next = /^\/\/\n\/\/ [A-Z][\w ]*\.\n\/\/\n/m.exec(rest);
  return next ? rest.slice(0, next.index) : rest;
}

// ------------------------------------------------------------------ TSX

/** The end of a JS expression starting at `i` (after `${`): the index of its closing brace. */
function exprEnd(t, i) {
  let depth = 0;
  for (; i < t.length; i++) {
    const c = t[i];
    if (c === "{") depth++;
    else if (c === "}") {
      if (depth === 0) return i;
      depth--;
    } else if (c === '"' || c === "'") {
      for (i++; t[i] !== c; i++) if (t[i] === "\\") i++;
    } else if (c === "`") {
      i = templateEnd(t, i + 1);
    }
  }
  throw new Error("unclosed ${");
}

/** The index of the backtick closing a template literal whose text starts at `i`. */
function templateEnd(t, i) {
  for (; i < t.length; i++) {
    if (t[i] === "\\") i++;
    else if (t[i] === "`") return i;
    else if (t[i] === "$" && t[i + 1] === "{") i = exprEnd(t, i + 2);
  }
  throw new Error("unclosed template");
}

/** A value read from a variants object: a class string, or a group of them. */
function classesOf(v, where) {
  if (typeof v !== "string") throw new Error(`${where}: a variant's classes are a string`);
  return words(v);
}

/** Every Tiwi declaration of a TSX file, in order, with the source text of each. */
export function tsxStyles(file) {
  const text = styleSection(file);
  const out = [];
  const re = /^(?:export )?const ([A-Z]\w*) = tiwi(?:\.(\w+)|\((\w+)\))`/gm;
  for (let m; (m = re.exec(text)); ) {
    const start = m.index + m[0].length;
    const end = templateEnd(text, start);
    const body = text.slice(start, end);
    let classes = "", variants = {};
    for (let i = 0; i < body.length; i++) {
      if (body[i] === "$" && body[i + 1] === "{") {
        const e = exprEnd(body, i + 2);
        variants = Function(`"use strict"; return (${body.slice(i + 2, e)});`)();
        i = e;
      } else classes += body[i];
    }
    const name = m[1];
    const decl = { name, base: m[2] ?? m[3], classes: words(classes), bools: {}, groups: {}, defaults: {} };
    for (const [k, v] of Object.entries(variants)) {
      if (k === "$defaultVariants") {
        for (const [dk, dv] of Object.entries(v)) decl.defaults[snake(dk)] = typeof dv === "boolean" ? dv : String(dv);
      } else if (typeof v === "string") decl.bools[snake(k)] = classesOf(v, `${name}.${k}`);
      else decl.groups[snake(k)] = Object.fromEntries(Object.entries(v).map(([o, c]) => [o, classesOf(c, `${name}.${k}.${o}`)]));
    }
    // The declaration as written, through its semicolon.
    const semi = text.indexOf(";", end);
    out.push({ ...decl, source: text.slice(m.index, semi + 1).replace(/^export /, "") });
    re.lastIndex = end;
  }
  return out;
}

// ------------------------------------------------------------------ Rust

function rustTokens(t) {
  const toks = [];
  for (let i = 0; i < t.length; ) {
    const c = t[i];
    if (/\s/.test(c)) i++;
    else if (t.startsWith("//", i)) i = t.indexOf("\n", i) < 0 ? t.length : t.indexOf("\n", i);
    else if (c === '"') {
      let j = i + 1, s = "";
      for (; t[j] !== '"'; j++) {
        if (t[j] === "\\") { j++; s += t[j] === "n" ? "\n" : t[j]; } else s += t[j];
      }
      toks.push({ k: "str", v: s });
      i = j + 1;
    } else if (/[A-Za-z_]/.test(c)) {
      const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(t.slice(i));
      toks.push({ k: "id", v: m[0] });
      i += m[0].length;
    } else if (c === "#") {
      // An attribute on an item (#[doc] and the like): skipped.
      let depth = 0, j = i + 1;
      for (; j < t.length; j++) { if (t[j] === "[") depth++; else if (t[j] === "]" && --depth === 0) break; }
      i = j + 1;
    } else { toks.push({ k: "p", v: c }); i++; }
  }
  return toks;
}

/** The `tiwi! { … }` blocks of a Rust file: their source text, braces included. */
export function rustBlocks(file) {
  const text = styleSection(file);
  const out = [];
  const re = /\btiwi!\s*\{/g;
  for (let m; (m = re.exec(text)); ) {
    let depth = 0, i = m.index + m[0].length - 1;
    for (; i < text.length; i++) {
      if (text[i] === '"') { for (i++; text[i] !== '"'; i++) if (text[i] === "\\") i++; }
      else if (text.startsWith("//", i)) i = text.indexOf("\n", i);
      else if (text[i] === "{") depth++;
      else if (text[i] === "}" && --depth === 0) break;
    }
    out.push(text.slice(m.index, i + 1));
    re.lastIndex = i + 1;
  }
  return out;
}

/** Every item of the `tiwi!` blocks of a Rust file, in order. */
export function rustStyles(text) {
  const out = [];
  for (const block of rustBlocks(text)) {
    const toks = rustTokens(block.slice(block.indexOf("{") + 1, -1));
    let i = 0;
    const eat = (k, v) => {
      const t = toks[i];
      if (!t || t.k !== k || (v !== undefined && t.v !== v)) throw new Error(`tiwi!: expected ${v ?? k}, found ${t ? t.v : "the end"}`);
      i++;
      return t.v;
    };
    while (i < toks.length) {
      if (toks[i].v === "pub") i++;
      const name = eat("id");
      eat("p", "=");
      const base = eat("id");
      const decl = { name, base, classes: words(eat("str")), bools: {}, groups: {}, defaults: {} };
      if (toks[i]?.v === "{") {
        i++;
        while (toks[i].v !== "}") {
          const key = eat("id");
          eat("p", ":");
          if (toks[i].k === "str") decl.bools[key] = words(eat("str"));
          else {
            eat("p", "{");
            const group = {};
            while (toks[i].v !== "}") {
              const o = eat("id");
              eat("p", ":");
              group[o] = toks[i].k === "str" ? words(eat("str")) : eat("id");
              if (toks[i].v === ",") i++;
            }
            eat("p", "}");
            if (key === "defaults") {
              for (const [dk, dv] of Object.entries(group)) decl.defaults[dk] = dv === "true" ? true : dv === "false" ? false : dv;
            } else decl.groups[key] = group;
          }
          if (toks[i].v === ",") i++;
        }
        i++;
      }
      out.push(decl);
    }
  }
  return out;
}

/** A declaration without its source text, for comparing a TSX one with a Rust one. */
export function shape(d) {
  return { name: d.name, base: d.base, classes: d.classes, bools: d.bools, groups: d.groups, defaults: d.defaults };
}

// ------------------------------------------------------------------ the equality test's halves

/** The cases of a declaration: its defaults, each boolean on, each option of each group. */
function cases(d) {
  const out = [{ id: "default", ts: "", rust: "" }];
  for (const b of Object.keys(d.bools)) out.push({ id: b, ts: ` $${camel(b)}`, rust: `.${b}(true)` });
  for (const [g, opts] of Object.entries(d.groups)) {
    for (const o of Object.keys(opts)) {
      if (!IDENT.test(o)) continue; // not nameable in Rust (Row's gap "1.5"): not compared
      out.push({ id: `${g}=${o}`, ts: ` $${camel(g)}="${o}"`, rust: `.${g}(${d.name}${pascal(g)}::${pascal(o)})` });
    }
  }
  return out;
}
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

/** Row and Column as tiwi! declares them in the test: their classes and the variants Rust can name. */
function layoutRust(decls) {
  const q = (cs) => JSON.stringify(cs.join(" "));
  const items = decls.map((d) => {
    const entries = [];
    for (const [b, cs] of Object.entries(d.bools)) entries.push(`${b}: ${q(cs)}`);
    for (const [g, opts] of Object.entries(d.groups)) {
      const named = Object.entries(opts).filter(([o]) => IDENT.test(o));
      if (named.length) entries.push(`${g}: { ${named.map(([o, cs]) => `${o}: ${q(cs)}`).join(", ")} }`);
    }
    const defs = Object.entries(d.defaults).filter(([k, v]) => typeof v === "boolean" || IDENT.test(v)).filter(([k]) => d.bools[k] || d.groups[k]);
    if (defs.length) entries.push(`defaults: { ${defs.map(([k, v]) => `${k}: ${v}`).join(", ")} }`);
    return `        pub ${d.name} = ${d.base} ${q(d.classes)}${entries.length ? ` { ${entries.join(", ")} }` : ""}`;
  });
  return `    tiwi! {\n${items.join("\n")}\n    }`;
}

/** The examples whose Style sections are compared: [id, tsx text, rust text]. */
export async function examplePairs() {
  const { EXAMPLES } = await import("./catalog.ts").catch(() => ({ EXAMPLES: null }));
  if (!EXAMPLES) throw new Error("catalog.ts could not be imported (node 22.6 or later strips its types)");
  return EXAMPLES.map((e) => [e.id.replace(/-/g, "_"), readFileSync(resolve(here, "tsx", e.tsx), "utf8"), readFileSync(rustPath(e), "utf8")]);
}

export function rustPath(e) {
  return e.rust === "compiled" ? resolve(kit, "crates/kit-macros/examples", e.rustFile) : resolve(here, "rust-proposed", e.rustFile);
}

/** The two generated files' text: [typescript, rust]. */
export async function generate() {
  const layout = LAYOUT.flatMap((f) => tsxStyles(readFileSync(f, "utf8"))).filter((d) => BASES.includes(d.name));
  const pairs = await examplePairs();
  const ts = [
    "// Generated by apps/canvas/examples/styles.mjs --write from the code examples' Style sections:",
    "// do not edit. Each example's Tiwi declarations, copied as written, and the cases the Rust half",
    "// (crates/kit-macros/tests/generated/examples.rs) builds from its tiwi! blocks.",
    'import type { ReactNode } from "react";',
    'import { tiwi } from "@rouge-kit/style";',
    'import { Column } from "../../packages/components/src/column.tsx";',
    'import { Row } from "../../packages/components/src/row.tsx";',
    "",
    "export const exampleCases: Record<string, ReactNode> = {",
  ];
  for (const d of layout) for (const c of cases(d)) ts.push(`  ${JSON.stringify(`layout.${d.name}.${c.id}`)}: <${d.name}${c.ts} />,`);
  ts.push("};", "");
  const rs = [
    "// Generated by apps/canvas/examples/styles.mjs --write from the code examples' Style sections:",
    "// do not edit. Each example's tiwi! blocks, copied as written (the Rust column's style section),",
    "// and the cases the TypeScript half (tests/style-conformance/examples.tsx) renders. Row and",
    "// Column are declared here as packages/components/src/row.tsx and column.tsx declare them.",
    "#![allow(dead_code, unused_imports)]",
    "use kit_core::style::Style;",
    "",
    "pub mod layout {",
    "    use kit_core::style::Style;",
    "    use kit_macros::tiwi;",
    layoutRust(layout),
    "    pub fn cases() -> Vec<(String, Style)> {",
    "        vec![",
    ...layout.flatMap((d) => cases(d).map((c) => `            (${JSON.stringify(`layout.${d.name}.${c.id}`)}.into(), ${d.name}::new()${c.rust}.style()),`)),
    "        ]",
    "    }",
    "}",
  ];
  const mods = ["layout"];
  for (const [id, tsx, rust] of pairs) {
    const tdecls = tsxStyles(tsx);
    const rdecls = rustStyles(rust);
    if (!tdecls.length && !rdecls.length) continue;
    mods.push(id);
    ts.push(`Object.assign(exampleCases, (() => {`);
    for (const d of tdecls) ts.push(...d.source.split("\n").map((l) => (l ? "  " + l : l)));
    ts.push("  return {");
    for (const d of tdecls) for (const c of cases(d)) ts.push(`    ${JSON.stringify(`${id}.${d.name}.${c.id}`)}: <${d.name}${c.ts} />,`);
    ts.push("  };", "})());", "");
    rs.push("", `pub mod ${id} {`, "    use kit_core::style::Style;", "    use kit_macros::tiwi;", "    use super::layout::{Column, Row};");
    for (const b of rustBlocks(rust)) rs.push(...b.split("\n").map((l, i) => (l ? "    " + (i === 0 ? l : l.replace(/^ {0,4}/, "")) : l)));
    rs.push("    pub fn cases() -> Vec<(String, Style)> {", "        vec![");
    for (const d of rdecls) for (const c of cases(d)) rs.push(`            (${JSON.stringify(`${id}.${d.name}.${c.id}`)}.into(), ${d.name}::new()${c.rust}.style()),`);
    rs.push("        ]", "    }", "}");
  }
  rs.push("", "/** Every case: the layout's and each example's. */", "pub fn cases() -> Vec<(String, Style)> {", `    [${mods.map((m) => `${m}::cases()`).join(", ")}].concat()`, "}", "");
  return [ts.join("\n"), rs.join("\n")];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [ts, rs] = await generate();
  if (process.argv.includes("--write")) {
    mkdirSync(dirname(RUST_OUT), { recursive: true });
    writeFileSync(TS_OUT, ts);
    writeFileSync(RUST_OUT, rs);
    console.log(`wrote ${TS_OUT} and ${RUST_OUT}`);
  } else {
    process.stdout.write(ts + "\n" + rs);
  }
}
