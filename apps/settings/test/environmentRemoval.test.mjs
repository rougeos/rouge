// What removing an environment takes, and what its question says (T3041), with Kit's real views.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { whatRemoves } from "../src/environmentRemoval.ts";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-removal-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "removal.mjs");
await build({
  stdin: {
    contents: `
      export { EnvironmentRemoveDialog } from "./environmentRemoveDialog.tsx";
      export { Dialog } from "@rouge-kit/components";`,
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
const { EnvironmentRemoveDialog, Dialog } = await import(pathToFileURL(bundle).href);

const environment = (folders, sessions = 0, state = "stopped") => ({
  id: "a", folders, state, sessions: Array.from({ length: sessions }, () => ({})),
});
const linked = (name, ids, isRunning) => ({ id: name, name, linked: ids, isRunning });
const others = [{ id: "b", name: "Tools" }];

async function asked(t, removal) {
  let tree;
  await act(() => {
    tree = create(createElement(EnvironmentRemoveDialog, {
      name: "Website", removal, testID: "remove", onConfirm() {}, onCancel() {},
    }));
  });
  t.after(() => act(() => tree.unmount()));
  return String(tree.root.findByType(Dialog).props.description).replaceAll(/[\u2066-\u2069]/g, "").split("\n").slice(2);
}

test("every app linked to it loses it, and one whose commands ran there has the next named", () => {
  const removal = whatRemoves(environment(["/u/Projects", "/u/Downloads"]), "ready", [
    linked("First", ["a", "b"], false),
    linked("Second", ["b", "a"], false),
    linked("Only", ["a"], false),
    linked("Elsewhere", ["b"], true),
  ], others);
  assert.deepEqual(removal.folders, ["Projects", "Downloads"]);
  assert.deepEqual(removal.apps, [
    { name: "First", next: "Tools" },
    { name: "Second", next: undefined },
    { name: "Only", next: undefined },
  ]);
  assert.equal(removal.hasOpenApp, false);
});

test("two folders of one name are said by their paths, and unread links are not none", () => {
  const paths = ["/u/a/Assets", "/u/b/Assets"];
  assert.deepEqual(whatRemoves(environment(paths), "ready", [], []).folders, paths);
  assert.equal(whatRemoves(environment(paths), "failed", [], []).apps, undefined);
  assert.deepEqual(whatRemoves(environment(paths), "unsupported", [], []).apps, []);
});

test("an idle environment's question names its folder and nothing that runs", async (t) => {
  const removal = whatRemoves(environment(["/u/Projects"]), "ready", [], []);
  assert.deepEqual(await asked(t, removal), ["Your Projects folder and everything in it will stay."]);
});

test("the question says what runs and which apps lose it only when there are any", async (t) => {
  const removal = whatRemoves(
    environment(["/u/Projects", "/u/Downloads"], 1, "running"),
    "ready",
    [linked("Zed", ["a", "b"], true)],
    others,
  );
  assert.deepEqual(await asked(t, removal), [
    "Your folders Projects and Downloads and everything in them will stay.",
    "1 shell will end, with what runs in it.",
    "Programs that still run there will stop.",
    "Zed will be unlinked from it, and its commands will run in Tools.",
    "Open apps can use the folders until they quit.",
  ]);
});
