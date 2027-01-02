// Command-comma in a window with commands, in an app that has settings (D578): from the key, through
// the registry that CommandWindow hands the window's own actions, to the native module's call. The
// sources are compiled with esbuild and run against a fake native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export * from "./src/index.ts";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "commands.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

Object.defineProperty(process, "platform", { value: "linux" });
process.env.XDG_CURRENT_DESKTOP = "Rouge";
process.env.KIT_HAS_SETTINGS = "1";
const calls = [];
globalThis.__kitHost = {
  connect() {},
  apply() {},
  request: () => "null",
  dropBytes() {},
  isCommandLogo: () => true,
  OpenRequest: class {},
  openOwnSettings: async (row) => {
    calls.push(row);
    return [{ kind: "delivered" }];
  },
};
const m = await import(pathToFileURL(join(dir, "commands.mjs")).href);

const KEYMAP = m.defineShortcuts([m.Settings], { "app.settings": m.STANDARD_SHORTCUTS["app.settings"] });

test("Command-comma in a window with commands asks the desktop for the app's settings", async () => {
  const registry = new m.CommandRegistry({ keymap: KEYMAP });
  let r;
  await act(async () => void (r = create(h(m.CommandWindow, { registry, isActive: false }))));
  assert.equal(registry.key({ key: ",", cmd: true, ctrl: false, shift: false, alt: false, repeat: false }), true);
  assert.deepEqual(calls, [""]);
  await act(async () => r.unmount());
});
