// The code examples (apps/canvas/examples) cannot drift from the truth: each TSX example is shown
// from the same file its live result is rendered from, each compiled Rust example is a file
// cargo builds, and nothing proposed is presented as compiled. Run by `npm test` (the unit job).
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { EXAMPLES, PAGES } from "../examples/catalog.ts";
import { END, START, shown } from "../examples/region.ts";
import { BASES, RUST_OUT, TS_OUT, generate, rustPath, rustStyles, shape, tsxStyles } from "../examples/styles.mjs";

const kit = new URL("../../../", import.meta.url).pathname;
const dir = join(kit, "apps/canvas/examples");
const page = readFileSync(join(dir, "examples.canvas.tsx"), "utf8");
const pageHelpers = readFileSync(join(dir, "example.tsx"), "utf8");

/** The page's imports: module path -> the names bound. */
const imports = [...page.matchAll(/^import\s+(.+?)\s+from\s+"([^"]+)";$/gm)].map((m) => ({ what: m[1], from: m[2] }));
const rawOf = (path) => imports.find((i) => i.from === `${path}?raw`);
const liveOf = (path) => imports.find((i) => i.from === path && i.what.startsWith("{"));

test("every page's examples are in the catalog once, with an id the page has sources for", () => {
  const ids = EXAMPLES.map((e) => e.id);
  assert.equal(new Set(ids).size, ids.length, "duplicate example ids");
  for (const id of ids) assert.match(page, new RegExp(`"${id}": \\{ live: `), `no sources for ${id} in examples.canvas.tsx`);
  for (const p of PAGES) assert.match(page, new RegExp(`(<Page id="${p.id}" />)`), `no entry for the page ${p.id}`);
});

test("each TSX example is shown from the file its live result comes from", () => {
  for (const e of EXAMPLES) {
    const path = `./tsx/${e.tsx}`;
    assert.ok(existsSync(join(dir, "tsx", e.tsx)), `${path} is missing`);
    const live = liveOf(path), raw = rawOf(path);
    assert.ok(live, `${e.id}: the live result is not imported from ${path}`);
    assert.ok(raw, `${e.id}: the code shown is not imported from ${path}?raw`);
    // The sources entry pairs this file's component with this file's text.
    const component = /\{\s*(?:NOTES_FIXTURE,\s*)?(\w+)/.exec(live.what)[1];
    const entry = new RegExp(`"${e.id}": \\{ live: \\(\\) => <${component} />, tsx: ${raw.what}(, rust: (\\w+))? \\}`).exec(page);
    assert.ok(entry, `${e.id}: its sources do not pair <${component} /> with ${raw.what}`);
  }
});

test("the shown region is the file between its markers, or the whole file", () => {
  assert.equal(shown("a\n// example:start\nb\nc\n// example:end\nd\n"), "b\nc");
  assert.equal(shown("a\nb\n"), "a\nb");
  for (const e of EXAMPLES) {
    const text = readFileSync(join(dir, "tsx", e.tsx), "utf8");
    const region = shown(text);
    assert.ok(region.length > 0, `${e.tsx}: nothing shown`);
    assert.ok(!region.includes(START) && !region.includes(END), `${e.tsx}: a marker is shown`);
    // A developer needs the imports: every file that has any shows them.
    if (/^import /m.test(text)) assert.match(region, /^import /m, `${e.tsx}: its imports are not shown`);
  }
});

test("compiled Rust is a file cargo builds; proposed Rust is never presented as compiled", () => {
  const cargo = readFileSync(join(kit, "crates/kit-macros/Cargo.toml"), "utf8");
  // Every file in examples/ is an example cargo builds (`cargo test` builds examples) unless the
  // manifest turns that off.
  assert.ok(!/autoexamples\s*=\s*false/.test(cargo) && !/\[\[example\]\]/.test(cargo), "kit-macros lists its examples by hand");
  for (const e of EXAMPLES) {
    if (e.rust === "none") { assert.ok(e.missing, `${e.id}: not designed, but says nothing about what is missing`); continue; }
    assert.ok(e.rustFile, `${e.id}: no Rust file`);
    if (e.rust === "compiled") {
      assert.match(e.rustFile, /^[a-z_]+\.rs$/, `${e.id}: ${e.rustFile} is not a Rust example's name`);
      assert.ok(existsSync(join(kit, "crates/kit-macros/examples", e.rustFile)), `${e.id}: crates/kit-macros/examples/${e.rustFile} is missing`);
      assert.ok(rawOf(`../../../crates/kit-macros/examples/${e.rustFile}`), `${e.id}: the code shown is not that file`);
    } else {
      assert.match(e.rustFile, /\.rs\.txt$/, `${e.id}: a proposed file must not end in .rs (it would look compilable)`);
      assert.ok(existsSync(join(dir, "rust-proposed", e.rustFile)), `${e.id}: rust-proposed/${e.rustFile} is missing`);
      assert.ok(rawOf(`./rust-proposed/${e.rustFile}`), `${e.id}: the code shown is not rust-proposed/${e.rustFile}`);
    }
  }
  // Nothing under rust-proposed is a Rust file, and nothing there is shown as compiled.
  for (const f of readdirSync(join(dir, "rust-proposed"))) assert.match(f, /\.rs\.txt$/, `rust-proposed/${f}`);
  assert.ok(!/rust-proposed[^\n]*RUST_LABEL\.compiled/.test(pageHelpers));
  // The page labels each state as the catalog says: compiled code under the compiled label with
  // no badge, proposed code under the proposed label with the badge and the note.
  assert.match(pageHelpers, /info\.rust === "compiled" \? \(\s*<CodeView[\s\S]*?title=\{RUST_LABEL\.compiled\}[\s\S]*?\/>\s*\) : \(\s*<CodeView[\s\S]*?title=\{RUST_LABEL\.proposed\}\s*badge="Proposed"\s*note=\{PROPOSED_NOTE\}/);
});

test("every Rust example is in a crate the workflow tests", () => {
  // The unit-rust job runs `cargo test -p kit-core -p kit-style-resolve -p kit-macros` (docs/ci.md),
  // and tests/style-conformance/run.sh compares the styles with the TypeScript's.
  const ci = readFileSync(join(kit, "docs/ci.md"), "utf8");
  assert.match(ci, /cargo test -p kit-core -p kit-style-resolve -p kit-macros/);
  const eq = readFileSync(join(kit, "crates/kit-macros/tests/ts_equality.rs"), "utf8");
  assert.match(eq, /#\[path = "generated\/examples\.rs"\]\s*mod examples;/);
  assert.match(eq, /examples::cases\(\)/);
  const ts = readFileSync(join(kit, "tests/style-conformance/components.tsx"), "utf8");
  assert.match(ts, /import \{ exampleCases \} from "\.\/examples\.tsx";/);
  assert.match(ts, /\.\.\.exampleCases/);
});

// ------------------------------------------------------------------ the structure (T162)

const sourceOf = (e) => readFileSync(join(dir, "tsx", e.tsx), "utf8");
const rustOf = (e) => readFileSync(rustPath(e), "utf8");

test("each TSX example is written to the structure: sections in order, looks as named Tiwi components", () => {
  for (const e of EXAMPLES) {
    const text = sourceOf(e);
    const seps = [...text.matchAll(/^\/\/\n\/\/ (\w+)\.\n\/\/$/gm)].map((m) => m[1]);
    const order = ["Types", "Constants", "Props", "Style", "Component"];
    assert.ok(seps.includes("Component"), `${e.tsx}: no Component section`);
    assert.deepEqual(seps, order.filter((s) => seps.includes(s)), `${e.tsx}: sections out of order: ${seps}`);
    // No class strings on host elements, and no look passed as a variant prop of a library
    // component (a look is a named Tiwi component of the file).
    assert.doesNotMatch(text, /<(view|text|scroll|input)\b[^>]*className=/, `${e.tsx}: a class string in JSX`);
    assert.doesNotMatch(text, /\$(gap|align|tone|weight)=/, `${e.tsx}: a layout or text variant prop`);
    assert.doesNotMatch(text, /<Text\b/, `${e.tsx}: the library's Text with variants, not a text element of the file's own`);
    // Every multi-class className on a component is gone: one class at most, written plainly.
    for (const m of text.matchAll(/className="([^"]*)"/g)) assert.ok(!/\s/.test(m[1].trim()), `${e.tsx}: className="${m[1]}"`);
    // The component is a typed const.
    assert.match(text, /^export const [A-Z]\w*: FC(<\w+>)? = /m, `${e.tsx}: the component is not \`export const Name: FC = …\``);
    // One utility a line in every template.
    for (const d of tsxStyles(text)) {
      for (const line of d.source.split("\n").slice(1)) {
        const bare = line.replace(/\$\{\{|\}\}|`;?|^\s*\w+:\s*`?|`,?$/g, "").trim();
        assert.ok(!bare || bare.startsWith("//") || bare.startsWith("$defaultVariants") || /^[{},]*$/.test(bare) || !/\s/.test(bare), `${e.tsx}: ${d.name}: several classes on a line: ${line.trim()}`);
      }
    }
    // The shown region holds the Style section when there is one.
    if (/^\/\/ Style\.$/m.test(text)) assert.match(shown(text), /^\/\/ Style\.$/m, `${e.tsx}: the Style section is not shown`);
  }
});

test("each Rust example declares the same Tiwi components as its TSX twin, in tiwi!, in the same three parts", () => {
  for (const e of EXAMPLES) {
    if (e.rust === "none") continue;
    const t = tsxStyles(sourceOf(e)).map(shape), r = rustStyles(rustOf(e)).map(shape);
    assert.deepEqual(r, t, `${e.id}: the tiwi! declarations of ${e.rustFile} differ from ${e.tsx}'s Tiwi components`);
    for (const d of r) assert.ok(d.base === "view" || d.base === "text" || d.base === "scroll" || d.base === "input" || d.base === "icon" || BASES.includes(d.base) || r.some((o) => o.name === d.base), `${e.id}: ${d.name} extends ${d.base}`);
    const rust = rustOf(e);
    const seps = [...rust.matchAll(/^\/\/\n\/\/ ([\w ]+)\.\n\/\/$/gm)].map((m) => m[1]);
    if (t.length) assert.ok(seps.includes("Style"), `${e.rustFile}: no Style section`);
  }
});

test("the style equality test's two halves are the examples' Style sections as they are", async () => {
  const [ts, rs] = await generate();
  assert.equal(readFileSync(TS_OUT, "utf8"), ts, "tests/style-conformance/examples.tsx is out of date: run `node apps/canvas/examples/styles.mjs --write`");
  assert.equal(readFileSync(RUST_OUT, "utf8"), rs, "crates/kit-macros/tests/generated/examples.rs is out of date: run `node apps/canvas/examples/styles.mjs --write`");
});
