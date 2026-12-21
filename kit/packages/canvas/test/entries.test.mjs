// The canvas's list of entries (apps/canvas/src/entries.ts). Hidden entries (the `hidden`
// setting): fixtures that checks open; the sidebar's list and its filter leave them out unless
// "Show hidden" is on, while the control API and `snapshot` read every entry, hidden or not
// (tests/conformance/canvas-control.mjs opens one). And a file deleted under a running canvas:
// its entries leave the list, with no failure reported.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { entry } from "./src/entry.ts"; export { loadEntries, listedItems, filterItems, TOP_GROUPS } from "../../apps/canvas/src/entries.ts";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "entries.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  packages: "bundle",
  external: ["react", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { entry, loadEntries, listedItems, filterItems, TOP_GROUPS } = await import(pathToFileURL(join(dir, "entries.mjs")).href);
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const loaded = await loadEntries([{
  file: "/x/Button.canvas.tsx", rel: "Button.canvas.tsx", group: "Button",
  load: async () => ({
    Plain: entry("Button", () => null, { group: "Components/Button" }),
    Fixture: entry("Button outlines", () => null, { group: "Components/Button", hidden: true }),
  }),
}]);

test("every entry is loaded, a hidden one with its setting", () => {
  assert.deepEqual(loaded.items.map((i) => [i.title, i.entry.hidden ?? false]), [["Button", false], ["Button outlines", true]]);
});

test("the sidebar lists a hidden entry only when Show hidden is on", () => {
  assert.deepEqual(listedItems(loaded.items, false).map((i) => i.title), ["Button"]);
  assert.deepEqual(listedItems(loaded.items, true).map((i) => i.title), ["Button", "Button outlines"]);
});

test("the filter does not find a hidden entry unless Show hidden is on", () => {
  assert.deepEqual(filterItems(loaded.items, "outlines").map((i) => i.title), []);
  assert.deepEqual(filterItems(loaded.items, "outlines", true).map((i) => i.title), ["Button outlines"]);
  assert.deepEqual(filterItems(loaded.items, "").map((i) => i.title), ["Button"]);
});

test("the filter finds an entry by one of its keywords, in any case (T337)", async () => {
  const l = await loadEntries([{
    file: "/x/menu.canvas.tsx", rel: "menu.canvas.tsx", group: "Menu",
    load: async () => ({
      M: entry("Menu", () => null, { group: "Components/Menu", keywords: ["dropdown"] }),
      T: entry("Tooltip", () => null, { group: "Components/Tooltip" }),
    }),
  }]);
  assert.deepEqual(filterItems(l.items, "Dropdown").map((i) => i.title), ["Menu"]);
  assert.deepEqual(filterItems(l.items, "tool").map((i) => i.title), ["Tooltip"]);
});

test("a file deleted since the list was read leaves no entries and no failure", async () => {
  const kept = join(dir, "kept.canvas.tsx"), gone = join(dir, "gone.canvas.tsx"), broken = join(dir, "broken.canvas.tsx");
  writeFileSync(kept, ""); writeFileSync(broken, "");
  const fail = (file) => async () => { throw new Error(`Failed to load url ${file}. Does the file exist?`); };
  const l = await loadEntries([
    { file: kept, rel: "kept.canvas.tsx", group: "Kept", load: async () => ({ A: entry("Kept", () => null) }) },
    // Deleted: it was in the list, and its import fails because the file is no longer there.
    { file: gone, rel: "gone.canvas.tsx", group: "Gone", load: fail(gone) },
    // Still there and failing: reported as before.
    { file: broken, rel: "broken.canvas.tsx", group: "Broken", load: fail(broken) },
  ]);
  assert.deepEqual(l.items.map((i) => i.title), ["Kept"]);
  assert.deepEqual(l.errors.map((e) => e.rel), ["broken.canvas.tsx"]);
});

test("top-level groups, and Foundations' groups, come in the sidebar's order, whatever the files' order", async () => {
  const file = (rel, exports) => ({ file: "/x/" + rel, rel, group: rel, load: async () => exports });
  const l = await loadEntries([
    file("a.canvas.tsx", { A: entry("Scroll bar", () => null, { group: "Lab/Scrolling" }), M: entry("Springs", () => null, { group: "Foundations/Motion" }), B: entry("Colors", () => null, { group: "Foundations/Color" }) }),
    file("b.canvas.tsx", { C: entry("Other", () => null, { group: "Elsewhere" }), D: entry("Button", () => null, { group: "Components/Button" }) }),
    file("c.canvas.tsx", { E: entry("Type", () => null, { group: "Foundations/Type" }), F: entry("Files", () => null, { group: "Prototypes/Files" }) }),
  ]);
  assert.deepEqual(l.items.map((i) => i.group), ["Foundations/Type", "Foundations/Color", "Foundations/Motion", "Components/Button", "Prototypes/Files", "Lab/Scrolling", "Elsewhere"]);
  assert.deepEqual(TOP_GROUPS, ["Foundations", "Components", "Code examples", "Patterns", "Prototypes", "Lab"]);
});
