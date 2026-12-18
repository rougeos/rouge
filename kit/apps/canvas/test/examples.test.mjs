// The code examples (apps/canvas/examples) cannot drift from the truth: each TSX example is shown
// from the same file its live result is rendered from, each compiled Rust example is a file
// cargo builds, and nothing proposed is presented as compiled. Run by `npm test` (the unit job).
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { EXAMPLES, PAGES } from "../examples/catalog.ts";
import { END, START, shown } from "../examples/region.ts";

const kit = new URL("../../../", import.meta.url).pathname;
const dir = join(kit, "apps/canvas/examples");
const page = readFileSync(join(dir, "examples.canvas.tsx"), "utf8");
const pageHelpers = readFileSync(join(dir, "page.tsx"), "utf8");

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
  // The unit job runs `cargo test -p kit-core -p kit-style-resolve -p kit-macros` (docs/ci.md).
  const ci = readFileSync(join(kit, "docs/ci.md"), "utf8");
  assert.match(ci, /cargo test -p kit-core -p kit-style-resolve -p kit-macros/);
  // And the styling example's styles are compared with the TypeScript's (tests/style-conformance).
  const eq = readFileSync(join(kit, "crates/kit-macros/tests/ts_equality.rs"), "utf8");
  assert.match(eq, /include!\("\.\.\/examples\/styling\.rs"\)/);
  const ts = readFileSync(join(kit, "tests/style-conformance/components.tsx"), "utf8");
  assert.match(ts, /apps\/canvas\/examples\/tsx\/styling\.tsx/);
});
