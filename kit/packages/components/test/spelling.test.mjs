// American spelling in everything a developer writes against (owner, 2026-12-15): the names a
// package exports, the props and fields of its exported types, the string values of its unions,
// and the public names of the Rust interface. Prose in comments and docs is not checked.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const kit = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

// British spellings, as word stems inside identifiers (case-insensitive).
const BRITISH = [
  "colour", "centre", "behaviour", "favourite", "honour", "neighbour", "flavour", "grey", "licence",
  "minimis", "maximis", "optimis", "normalis", "initialis", "organis", "recognis", "customis",
  "serialis", "summaris", "visualis", "finalis", "synchronis", "prioritis", "authoris", "capitalis",
  "cancelled", "cancelling", "labelled", "labelling", "travelled", "modelled", "catalogue", "dialogue",
];
const bad = (name) => BRITISH.find((w) => name.toLowerCase().includes(w));

function walk(dir, exts, out = []) {
  for (const e of readdirSync(dir)) {
    const p = join(dir, e);
    if (e === "node_modules" || e === "dist" || e === "target") continue;
    if (statSync(p).isDirectory()) walk(p, exts, out);
    else if (exts.some((x) => p.endsWith(x)) && !/\.(canvas|test)\.[a-z]+$/.test(p)) out.push(p);
  }
  return out;
}

/** Names a developer writes: exports, members of exported interfaces and types, union strings. */
function tsNames(src) {
  const names = [];
  // Strip comments first.
  const code = src.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:])\/\/.*$/gm, "$1");
  for (const m of code.matchAll(/export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|function|class|type|interface|enum)\s+(\w+)/g)) names.push(m[1]);
  for (const m of code.matchAll(/export\s*\{([^}]*)\}/g)) for (const n of m[1].split(",")) names.push(n.trim().split(/\s+as\s+/).pop().replace(/^type\s+/, ""));
  // Members and union strings inside exported interfaces and types; a type ends at the `;` before a
  // line that is not indented, for its members have some of their own.
  for (const m of code.matchAll(/export\s+(?:interface\s+\w+[^{]*\{([\s\S]*?)\n\}|type\s+\w+[^=\n]*=\s*([\s\S]*?);[ \t]*(?:\n(?![ \t])|$))/g)) {
    const body = m[1] ?? m[2] ?? "";
    for (const k of body.matchAll(/^\s*["']?([\w-]+)["']?\??\s*:/gm)) names.push(k[1]);
    for (const k of body.matchAll(/"([\w-]+)"/g)) names.push(k[1]);
  }
  return names.filter(Boolean);
}

/** Public Rust names: pub items, pub fields and the variants of pub enums. */
function rustNames(src) {
  const names = [];
  const code = src.replace(/\/\/.*$/gm, "");
  for (const m of code.matchAll(/\bpub(?:\([^)]*\))?\s+(?:fn|struct|enum|trait|type|const|static|mod)\s+(\w+)/g)) names.push(m[1]);
  for (const m of code.matchAll(/\bpub\s+(\w+)\s*:/g)) names.push(m[1]);
  for (const m of code.matchAll(/\bpub\s+enum\s+\w+[^{]*\{([\s\S]*?)\n\}/g)) for (const v of m[1].matchAll(/^\s*(\w+)/gm)) names.push(v[1]);
  return names;
}

test("American spelling in the names developers write", () => {
  const found = [];
  for (const pkg of ["react", "components", "style", "canvas", "icons", "apps"]) {
    const dir = join(kit, "packages", pkg, "src");
    for (const f of walk(dir, [".ts", ".tsx", ".mjs"])) for (const n of tsNames(readFileSync(f, "utf8"))) if (bad(n)) found.push(`${relative(kit, f)}: ${n}`);
  }
  for (const f of walk(join(kit, "crates", "core", "src"), [".rs"])) for (const n of rustNames(readFileSync(f, "utf8"))) if (bad(n)) found.push(`${relative(kit, f)}: ${n}`);
  assert.deepEqual([...new Set(found)], [], `British spellings in developer-facing names:\n${[...new Set(found)].join("\n")}`);
});
