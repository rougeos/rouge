// Preview's window menus and keys (T3165), under both choices of shortcut key: Command, and Control
// (`other`). window.py presses the real keys.
import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";

const app = fileURLToPath(new URL("../", import.meta.url));
const dir = await mkdtemp(join(app, ".preview-commands-"));
await build({
  stdin: {
    contents: `
      export { CommandRegistry, ActualSize, NextPage, PreviousPage, ZoomIn, ZoomOut, ZoomToFit } from "@rouge-kit/commands";
      export { PREVIEW_KEYS, PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS } from "./src/commands.ts";`,
    resolveDir: app,
  },
  outfile: join(dir, "bundle.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic",
  jsxImportSource: "@rouge-kit/react", external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const { CommandRegistry, ActualSize, NextPage, PreviousPage, ZoomIn, ZoomOut, ZoomToFit, PREVIEW_KEYS, PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS }
  = await import(pathToFileURL(join(dir, "bundle.mjs")).href);
await rm(dir, { recursive: true });

const COMMANDS = [ZoomIn, ZoomOut, ActualSize, ZoomToFit, PreviousPage, NextPage];

for (const platform of ["mac", "other"]) {
  test(`${platform}: Actual Size is Mod+0, Zoom to Fit is Mod+9, and Go turns the page`, () => {
    const registry = new CommandRegistry({ keymap: PREVIEW_WINDOW_KEYMAP, menus: PREVIEW_WINDOW_MENUS, platform });
    const ran = [];
    for (const c of COMMANDS) registry.register(registry.root, c, () => ran.push(c.id), { isEnabled: true });
    const press = (key, cmd = true) => registry.key({ key, cmd, ctrl: cmd && platform === "other", alt: false, shift: false, repeat: false });
    for (const [key, id, cmd] of [["0", "view.actualSize"], ["9", "view.zoomToFit"], ["PageUp", "go.previousPage", false], ["PageDown", "go.nextPage", false]]) {
      assert.equal(press(key, cmd ?? true), true, key);
      assert.equal(ran.at(-1), id);
    }
    assert.equal(press("1"), false, "Mod+1 is no longer a key of Preview's");
    assert.deepEqual(registry.resolveMenuBar().map(m => [String(m.title), m.items.filter(i => i.kind !== "separator").map(i => `${i.title} ${i.shortcut ?? ""}`)]), [
      ["File", ["Close Window Mod+W"]],
      ["View", ["Zoom In Mod++", "Zoom Out Mod+-", "Actual Size Mod+0", "Zoom to Fit Mod+9"]],
      ["Go", ["Previous Page PageUp", "Next Page PageDown"]],
    ]);
  });
}

test("a picture has one page: Previous Page and Next Page are off", () => {
  const registry = new CommandRegistry({ keymap: PREVIEW_WINDOW_KEYMAP, menus: PREVIEW_WINDOW_MENUS, platform: "mac" });
  for (const c of [PreviousPage, NextPage]) registry.register(registry.root, c, () => {}, { isEnabled: false });
  assert.deepEqual(registry.resolveMenuBar()[2].items.map(i => i.isEnabled), [false, false]);
});

test("the focused document claims the same keys", () => {
  for (const key of ["Mod+0", "Mod+9", "Mod+-", "Mod++", "Mod+=", "PageUp", "PageDown"]) assert.ok(PREVIEW_KEYS.includes(key), key);
});
