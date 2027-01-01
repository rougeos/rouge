// What the question before stopping an environment counts and says, and when it comes (T3016), with
// Kit's real views.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { whatStops } from "../src/environmentStop.ts";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-stop-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "stop.mjs");
await build({
  stdin: {
    contents: `
      export { EnvironmentStopDialog } from "./environmentStopDialog.tsx";
      export { EnvironmentStopRow } from "./environmentStopRow.tsx";
      export { Button, Dialog } from "@rouge-kit/components";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";
const { EnvironmentStopDialog, EnvironmentStopRow, Button, Dialog } = await import(pathToFileURL(bundle).href);

const environment = (sessions) => ({ id: "a", sessions: Array.from({ length: sessions }, () => ({})) });
const linked = (name, ids, isRunning) => ({ id: name, name, linked: ids, isRunning });

async function render(t, element) {
  let tree;
  await act(() => { tree = create(element); });
  t.after(() => act(() => tree.unmount()));
  return tree;
}

async function asked(t, ending) {
  const tree = await render(t, createElement(EnvironmentStopDialog, {
    name: "Website", ending, testID: "stop", onConfirm() {}, onCancel() {},
  }));
  return String(tree.root.findByType(Dialog).props.description).replaceAll(/[\u2066-\u2069]/g, "").split("\n").slice(1, -1);
}

test("open shells and the open apps whose commands run there are counted", () => {
  assert.deepEqual(
    whatStops(environment(2), "ready", [
      linked("Open", ["a", "b"], true),
      linked("Unknown", ["a"], undefined),
      linked("Closed", ["a"], false),
      linked("Elsewhere", ["b", "a"], true),
    ]),
    { shells: 2, apps: ["Open", "Unknown"] },
  );
});

test("the button always asks first, also when nothing can be named", async (t) => {
  for (const [state, label] of [[undefined, "Stop…"], ["failed", "Try Again…"]]) {
    const tree = await render(t, createElement(EnvironmentStopRow, {
      name: "Website", state, isDisabled: false, testID: "stop", onStop() {},
    }));
    assert.equal(String(tree.root.findByType(Button).props.children), label);
  }
});

test("the question names what it can, and says programs will stop where it can name none", async (t) => {
  for (const apps of [[], undefined]) {
    assert.deepEqual(await asked(t, { shells: 0, apps }), ["Programs that still run there will stop."]);
  }
  assert.deepEqual(await asked(t, { shells: 1, apps: ["Zed"] }), [
    "1 shell will end, with what runs in it.",
    "Commands that Zed runs there will stop.",
  ]);
});
