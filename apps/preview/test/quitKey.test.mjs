// Command-Q in an ordinary app window on our desktop is taken by Quit (T3061): with the tables and
// menus of the apps that export theirs. Preview gives the bar no Quit of its own.
import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";

const app = fileURLToPath(new URL("..", import.meta.url));
const dir = await mkdtemp(join(app, "../../build/quit-key-"));
await build({
  stdin: {
    contents: `export { CommandRegistry } from "@rouge-kit/commands";
      export { STORE_KEYMAP, STORE_MENUS } from "../app-store/src/commands.ts";
      export { NOTES_KEYMAP, NOTES_MENUS } from "../notes/src/commands.ts";
      export { PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS } from "./src/commands.ts";`,
    resolveDir: app,
  },
  outfile: join(dir, "bundle.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic",
  jsxImportSource: "@rouge-kit/react", external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const { CommandRegistry, STORE_KEYMAP, STORE_MENUS, NOTES_KEYMAP, NOTES_MENUS, PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS }
  = await import(pathToFileURL(join(dir, "bundle.mjs")).href);
await rm(dir, { recursive: true });

for (const [name, keymap, menus] of [
  ["Preview", PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS],
  ["Notes", NOTES_KEYMAP, NOTES_MENUS],
  ["Software", STORE_KEYMAP, STORE_MENUS],
]) {
  test(`Control-Q in ${name}'s window quits it`, () => {
    let quits = 0;
    const registry = new CommandRegistry({ keymap, menus, platform: "other", onError: error => assert.fail(error.message) });
    registry.setWindowActions({ quit: () => { quits++; }, close: () => {}, isQuitByClose: false, isQuitByKey: true });
    assert.equal(registry.key({ key: "q", cmd: true, ctrl: true, shift: false, alt: false, repeat: false }), true);
    assert.equal(quits, 1);
  });
}
