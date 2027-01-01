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
const linked = (name, ids) => ({ id: name, name, linked: ids, isRunning: false });

async function asked(t, removal) {
  let tree;
  await act(() => {
    tree = create(createElement(EnvironmentRemoveDialog, {
      name: "Website", removal, testID: "remove", onConfirm() {}, onCancel() {},
    }));
  });
  t.after(() => act(() => tree.unmount()));
  const { title, description } = tree.root.findByType(Dialog).props;
  const plain = (text) => String(text).replaceAll(/[\u2066-\u2069]/g, "");
  return [plain(title), ...plain(description).split("\n\n")];
}
const GOES = "Software and files saved only inside Website will be deleted.";

test("every app linked to it is unlinked, and no other", () => {
  const removal = whatRemoves(environment(["/u/Projects", "/u/Downloads"]), "ready", [
    linked("First", ["a", "b"]),
    linked("Second", ["b", "a"]),
    linked("Elsewhere", ["b"]),
  ]);
  assert.deepEqual(removal.folders, ["Projects", "Downloads"]);
  assert.deepEqual(removal.apps, ["First", "Second"]);
});

test("two folders of one name are said by their paths, and unread links are not none", () => {
  const paths = ["/u/a/Assets", "/u/b/Assets"];
  assert.deepEqual(whatRemoves(environment(paths), "ready", []).folders, paths);
  assert.equal(whatRemoves(environment(paths), "failed", []).apps, undefined);
  assert.deepEqual(whatRemoves(environment(paths), "unsupported", []).apps, []);
});

test("an idle environment's question is one paragraph", async (t) => {
  const removal = whatRemoves(environment(["/u/Projects"]), "ready", []);
  assert.deepEqual(await asked(t, removal), [
    "Remove Environment?",
    `${GOES} Your Projects folder will stay.`,
  ]);
});

test("one in use has a second paragraph: what ends and who is unlinked", async (t) => {
  const removal = whatRemoves(
    environment(["/u/Projects", "/u/Downloads"], 1, "running"),
    "ready",
    [linked("Zed", ["a", "b"]), linked("Code", ["a"])],
  );
  assert.deepEqual(await asked(t, removal), [
    "Remove Environment?",
    `${GOES} Your folders Projects and Downloads will stay.`,
    "1 shell will end. Zed and Code will be unlinked.",
  ]);
});

test("programs with no shell are said to stop, and many folders are not listed", async (t) => {
  const removal = whatRemoves(environment(["/u/A", "/u/B", "/u/C", "/u/D"], 0, "running"), "ready", []);
  assert.deepEqual(await asked(t, removal), [
    "Remove Environment?",
    `${GOES} Your folders will stay.`,
    "What runs in it will stop.",
  ]);
});
