import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, create } from "react-test-renderer";

// Replace only the launch boundary and the view. Use the real Files startup,
// controller subscriptions, directory reads and SQLite writes.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-launch-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "launch.mjs");
await build({
  stdin: {
    contents: `
      export { startFiles } from "./src/startFiles.tsx";
      export { openFilesDb } from "./src/openFilesDb.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { host } from "test-host";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{
    name: "files-launch",
    setup(b) {
      b.onResolve({ filter: /^(test-host|@rouge-kit\/react|\.\/files\.tsx)$/ }, ({ path, importer }) =>
        path === "test-host" || importer.endsWith("/startFiles.tsx") ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          import { useLayoutEffect } from "react";
          import { useFolder } from "./src/useFolder.ts";
          import { useWindowState } from "./src/useWindowState.ts";
          export const host = {};
          export const onLaunch = fn => { host.launch = fn; return () => {}; };
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const isWindowlessStart = () => false;
          export const render = element => host.render(element);
          export const log = () => {};
          export const Window = ({ children, onClose }) => { host.close = onClose; return children; };
          export function Files() {
            const { state } = useWindowState();
            useFolder(state.path);
            useLayoutEffect(() => { host.onMount?.(); }, []);
            return null;
          }
        `,
      }));
    },
  }],
});
const { host, startFiles, openFilesDb, FilesWindows } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const activate = { kind: "activate" };
for (const [name, launches, expected] of [
  ["outside then activate", ["outside", activate], ""],
  ["missing then activate", ["missing", activate], ""],
  ["activate then outside", [activate, "outside"], ""],
  ["folder then outside", ["Work", "outside"], "Work"],
  ["restore interrupted by close", [activate, "close"], undefined],
  ["restore interrupted by session end", [activate, "ended"], "Work"],
  ["restore interrupted by quit", [activate, "quit"], "Work"],
]) {
  test(name, async () => {
    const home = await mkdtemp(join(dir, "home-"));
    const user = join(home, "user");
    await mkdir(join(user, "Work"), { recursive: true });
    const db = await openFilesDb(home);
    const windows = new FilesWindows(db);
    const key = name.startsWith("restore") ? windows.create("Work") : undefined;
    let renderer;
    let ended = false;
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      await startFiles(user, db, key);
    });
    await act(async () => {
      for (const event of launches) {
        if (event === "close") host.close();
        else if (event === "ended" || event === "quit") {
          host.finish(event);
          ended = true;
        } else if (event === activate) host.launch(event);
        else host.launch({ kind: "open", paths: [event === "outside" ? home : join(user, event)] });
      }
    });
    if (!ended && expected !== undefined) {
      await act(async () => {
        for (let i = 0; !windows.keys().length && i < 100; i++) {
          await new Promise(resolve => setTimeout(resolve, 10));
        }
      });
    }
    await act(() => renderer.unmount());
    if (!ended) host.finish("ended");
    const reopened = await openFilesDb(home);
    try {
      const saved = new FilesWindows(reopened);
      assert.deepEqual(saved.keys().map(id => saved.get(id).path), expected === undefined ? [] : [expected]);
      if (key && ended) assert.deepEqual(saved.keys(), [key]);
    } finally {
      reopened.raw.close();
    }
  });
}

test("session ends after opening a folder but before React subscribes", async () => {
  const home = await mkdtemp(join(dir, "home-"));
  const user = join(home, "user");
  const work = join(user, "Work");
  await mkdir(work, { recursive: true });
  const db = await openFilesDb(home);
  let renderer;
  let key;
  await act(async () => {
    renderer = create(null);
    host.render = element => renderer.update(element);
    host.onMount = () => {
      [key] = new FilesWindows(db).keys();
      host.finish("ended");
    };
    const session = await startFiles(user, db);
    await session.open(undefined, [work]);
  });
  delete host.onMount;
  await act(() => renderer.unmount());
  const reopened = await openFilesDb(home);
  try {
    const saved = new FilesWindows(reopened);
    assert.deepEqual(saved.keys(), [key]);
    assert.equal(saved.get(key).path, "Work");
  } finally {
    reopened.raw.close();
  }
});
