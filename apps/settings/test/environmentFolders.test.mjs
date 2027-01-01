// Run the two controllers with Kit's standard folder reader and chooser.
// Only the native dialog is replaced so a late reply is under test control.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-folders-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "folders.mjs");
await build({
  stdin: {
    contents: `export { useProjectsFolder } from "./useProjectsFolder.ts";
      export { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() {
    return "null";
  },
  dropBytes() {},
  FolderRequest: class {
    isCanceled = false;
    giveUp() {
      this.isCanceled = true;
    }
  },
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useProjectsFolder, useEnvironmentFolders, render } = await import(
  pathToFileURL(bundle).href
);

async function fixture(t, hasProjects = true) {
  const home = await mkdtemp(join(dir, "account-"));
  const user = join(home, "files");
  // Kit still looks for the person's folder as `user` (T2984). This generated link, and nothing
  // an account has, lets the test read it until Kit does not.
  await mkdir(user);
  await symlink("files", join(home, "user"));
  const projects = join(user, "Work", "Projects");
  const downloads = join(user, "Downloads");
  await mkdir(projects, { recursive: true });
  await mkdir(downloads);
  await symlink("Work/Projects", join(user, "Projects"));
  await writeFile(
    join(home, "user-dirs.dirs"),
    [
      'XDG_DOWNLOAD_DIR="$HOME/files/Downloads"',
      hasProjects ? 'XDG_PROJECTS_DIR="$HOME/files/Projects"' : "",
    ].join("\n"),
  );
  const oldHome = process.env.HOME;
  const oldConfig = process.env.XDG_CONFIG_HOME;
  process.env.HOME = home;
  process.env.XDG_CONFIG_HOME = home;

  const state = { projects, downloads, calls: [], changes: [] };
  globalThis.__kitHost.followFolderChooser = (tell) => {
    state.available = (value) => act(async () => tell(value));
    return { stop() {} };
  };
  globalThis.__kitHost.chooseFolder = (title, start, request) => {
    const reply = Promise.withResolvers();
    state.calls.push({ title, request, ...reply });
    return reply.promise;
  };

  function Read({ paths, isDisabled }) {
    state.default = useProjectsFolder();
    state.control = useEnvironmentFolders(paths, isDisabled, (next) => state.changes.push(next));
    return null;
  }
  state.open = (paths = [projects], isDisabled = false) =>
    act(async () => render(createElement(Read, { paths, isDisabled })));
  state.close = () => act(async () => render(null));
  state.choose = () =>
    act(async () => {
      state.control.choose("Add a Folder");
    });
  state.reply = (result, call = state.calls.at(-1)) => act(async () => call.resolve(result));
  t.after(async () => {
    await state.close();
    if (oldHome === undefined) delete process.env.HOME;
    else process.env.HOME = oldHome;
    if (oldConfig === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = oldConfig;
  });
  await state.open();
  const deadline = performance.now() + 5000;
  while (state.default.isPending) {
    assert.ok(performance.now() < deadline, "the standard folders were never read");
    await act(async () => sleep(5));
  }
  return state;
}

test("the default and icon use the resolved Projects location, not a similar name", async (t) => {
  const state = await fixture(t);
  assert.equal(state.default.path, state.projects);
  assert.deepEqual(state.control.places, [
    { kind: "documents", path: undefined },
    { kind: "downloads", path: state.downloads },
    { kind: "projects", path: state.projects },
  ]);
});

test("without a Projects setting, a folder of that name is never shared by default", async (t) => {
  const state = await fixture(t, false);
  assert.equal(state.default.path, undefined);
});

test("the picker must be available and a second press never replaces an open request", async (t) => {
  const state = await fixture(t);
  assert.equal(state.control.canChoose, false);
  await state.choose();
  await state.available(false);
  await state.choose();
  assert.equal(state.calls.length, 0);
  await state.available(true);
  assert.equal(state.control.canChoose, true);
  await act(async () => {
    state.control.choose("Add a Folder");
    state.control.choose("Second press");
  });
  assert.equal(state.calls.length, 1);
  assert.equal(state.calls[0].title, "Add a Folder");
  assert.equal(state.control.canChoose, false);
  await state.open([state.projects]);
  assert.equal(state.calls[0].request.isCanceled, false);
  await state.reply({ folder: Buffer.from(state.downloads) });
  assert.deepEqual(state.changes, [[state.projects, state.downloads]]);
  assert.equal(state.control.canChoose, true);
});

test("cancel, unavailable, busy, duplicates and non-text names leave the draft intact", async (t) => {
  const state = await fixture(t);
  await state.available(true);
  for (const kind of ["canceled", "unavailable", "busy", "sandboxed"]) {
    await state.choose();
    await state.reply({ kind });
    assert.equal(state.control.problem, undefined);
    assert.equal(state.control.canChoose, true);
  }
  await state.choose();
  await state.reply({ folder: Buffer.from(state.projects) });
  await state.choose();
  await state.reply({ folder: Buffer.from([47, 255]) });
  assert.equal(state.control.problem, "bytes");
  assert.deepEqual(state.changes, []);
  await state.choose();
  await act(async () => state.calls.at(-1).reject(new Error("dialog did not start")));
  assert.equal(state.control.problem, "failed");
  assert.deepEqual(state.changes, []);
  await state.choose();
  const other = join(state.downloads, "Projects");
  await state.reply({ folder: Buffer.from(other) });
  assert.deepEqual(state.changes, [[state.projects, other]]);
  assert.equal(state.control.problem, undefined);
});

test("a stale choice never replaces changed paths, a newer request or another draft", async (t) => {
  const state = await fixture(t);
  await state.available(true);
  await state.choose();
  const first = state.calls[0];
  await state.open([state.downloads]);
  assert.equal(first.request.isCanceled, true);
  await state.choose();
  await state.reply({ folder: Buffer.from(state.downloads) }, first);
  assert.equal(state.control.isChoosing, true);
  await state.available(false);
  assert.equal(state.calls.at(-1).request.isCanceled, true);
  await state.reply({ folder: Buffer.from(state.projects) });
  await state.available(true);
  await state.choose();
  await state.open([state.downloads], true);
  assert.equal(state.calls.at(-1).request.isCanceled, true);
  await state.reply({ folder: Buffer.from(state.projects) });
  await state.open();
  await state.choose();
  await state.close();
  assert.equal(state.calls.at(-1).request.isCanceled, true);
  await state.open();
  await state.reply({ folder: Buffer.from(state.downloads) });
  assert.deepEqual(state.changes, []);
});
