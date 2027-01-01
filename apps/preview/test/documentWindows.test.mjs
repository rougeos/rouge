import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

// The app's launches, answered with a stand-in for the framework's delivery.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "preview-windows-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "windows.mjs");
await build({
  entryPoints: [join(app, "src/useDocumentWindows.ts")],
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react"],
  plugins: [{
    name: "launches",
    setup(bundle) {
      bundle.onResolve({ filter: /^@rouge-kit\/react$/ }, ({ path }) => ({ path, namespace: "launches" }));
      bundle.onLoad({ filter: /.*/, namespace: "launches" }, () => ({
        contents: `
          export const controller = use => use;
          export const onLaunch = handler => {
            globalThis.__launch = handler;
            return () => { globalThis.__launch = undefined; };
          };
        `,
      }));
    },
  }],
});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useDocumentWindows } = await import(pathToFileURL(bundle));

async function started() {
  let state;
  const Probe = () => {
    state = useDocumentWindows();
    return null;
  };
  await act(async () => { create(createElement(Probe)); });
  return {
    get state() { return state; },
    async launch(request) {
      let answer;
      await act(async () => { answer = globalThis.__launch(request); });
      return answer;
    },
    async close(id) {
      await act(async () => state.onCloseDocument(id));
    },
  };
}

test("each opened file has its own window, and closing one keeps the others", async () => {
  const app = await started();
  const first = await app.launch({ kind: "open", paths: ["/a.jpg", "/b.pdf"] });
  assert.deepEqual(app.state.documents.map(d => d.path), ["/a.jpg", "/b.pdf"]);
  assert.equal(first, app.state.documents[1].id);
  const again = await app.launch({ kind: "open", paths: ["/a.jpg"] });
  assert.equal(app.state.documents.length, 3);
  assert.equal(new Set(app.state.documents.map(d => d.id)).size, 3);

  await app.close(app.state.documents[0].id);
  assert.deepEqual(app.state.documents.map(d => d.path), ["/b.pdf", "/a.jpg"]);
  assert.equal(app.state.documents[1].id, again);
  assert.equal(app.state.isEmptyShown, false);
});

test("a start with no document says so, until a document opens", async () => {
  const app = await started();
  assert.equal(app.state.isEmptyShown, false);
  await app.launch({ kind: "activate", isByPress: true });
  assert.equal(app.state.isEmptyShown, true);
  await app.launch({ kind: "open", paths: ["/a.png"] });
  assert.equal(app.state.isEmptyShown, false);
  await app.launch({ kind: "activate", isByPress: true });
  assert.equal(app.state.isEmptyShown, false);
});

test("any other launch is refused", async () => {
  const app = await started();
  assert.equal(await app.launch({ kind: "action", name: "x" }), false);
  assert.deepEqual(app.state.documents, []);
});
