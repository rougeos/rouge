// The TypeScript side of the shared resolver conformance test: resolves each line of a class
// list with packages/style's resolver (Tailwind's own engine plus our mapping) and prints
// {line: {style, rejected}} as JSON.
//
//   node ts.mjs lines <classes.txt> <out-lines.txt>   writes the full list: the file's lines, then
//                                                     one line per design token class
//   node ts.mjs wide <out-lines.txt>                  every class Tailwind's engine lists, one per line
//   node ts.mjs resolve <lines.txt> > ts.json
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createResolver, THEME_FILE } from "../../packages/style/src/resolve.mjs";

const [mode, a, b] = process.argv.slice(2);
const r = await createResolver();

if (mode === "lines") {
  const lines = readFileSync(a, "utf8").split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("#"));
  // Every class the design language defines a token for (kit/design/theme.css).
  const theme = readFileSync(THEME_FILE, "utf8");
  const names = (prefix) => [...theme.matchAll(new RegExp(`^\\s*--${prefix}-([a-z0-9-]+):`, "gm"))].map((m) => m[1]).filter((n) => !n.includes("--"));
  const design = [];
  for (const c of names("color")) design.push(`bg-${c}`, `text-${c}`, `border-${c}`, `dark:bg-${c}`, `ring-2 ring-${c}`, `shadow-md shadow-${c}`);
  for (const c of names("text-color")) design.push(`text-${c}`);
  for (const c of names("background-color")) design.push(`bg-${c}`);
  for (const c of names("border-color")) design.push(`border border-${c}`);
  for (const t of names("text").filter((t) => !t.startsWith("color-"))) design.push(`text-${t}`);
  for (const t of names("radius")) design.push(`rounded-${t}`, `corner-continuous rounded-${t}`);
  for (const t of names("corner-smoothing")) design.push(`corner-smoothing-${t}`, `corner-continuous rounded-full corner-smoothing-${t}`);
  for (const t of names("shadow")) design.push(`shadow-${t}`);
  for (const t of names("font-weight")) design.push(`font-${t}`);
  for (const t of names("font")) design.push(`font-${t}`);
  for (const t of names("spring")) design.push(`spring-${t}`);
  // Every class the demo writes: words of its string and template literals that Tailwind knows.
  const known = new Set(r.designSystem.getClassList().map(([n]) => n));
  const demo = [];
  const dir = new URL("../../apps/demo/src/", import.meta.url);
  for (const f of readdirSync(dir).filter((f) => /\.tsx?$/.test(f))) {
    const src = readFileSync(new URL(f, dir), "utf8");
    for (const m of src.matchAll(/`([^`$]*)`|"([^"\n]*)"/g)) {
      for (const w of (m[1] ?? m[2]).split(/\s+/)) {
        const util = w.split(":").pop().replace(/^-/, "");
        if (w && (known.has(util) || known.has(w.split(":").pop()))) demo.push(w);
      }
    }
  }
  writeFileSync(b, [...new Set([...lines, ...demo, ...design])].join("\n") + "\n");
} else if (mode === "wide") {
  const out = [];
  for (const [name] of r.designSystem.getClassList()) out.push(name);
  writeFileSync(a, out.join("\n") + "\n");
} else if (mode === "resolve") {
  const out = {};
  for (const raw of readFileSync(a, "utf8").split("\n")) {
    const line = raw.trim();
    if (!line) continue;
    const { style, issues } = r.resolveClasses(line.split(/\s+/));
    out[line] = { style, rejected: issues.map((i) => `${i.cls}: ${i.message}`) };
  }
  process.stdout.write(JSON.stringify(out) + "\n");
} else {
  console.error("usage: ts.mjs lines|wide|resolve ...");
  process.exit(2);
}
