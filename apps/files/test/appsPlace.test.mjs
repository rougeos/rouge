// The Apps place's controller (src/useAppsPlace.ts, T771) over a stand-in apps service and a
// stand-in of the session's list of apps. No native module: the start is the host's.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { appsService } from "@rouge-kit/system";
import { startFakeService } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-apps-place-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "place.mjs");
await build({
  stdin: {
    contents: `export { useAppsPlace } from "./src/useAppsPlace.ts";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { apps } from "@rouge-kit/system";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
globalThis.__kitHost = {};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { apps, useAppsPlace, FilesWindowContext } = await import(pathToFileURL(bundle).href);

const NOTES = ["com.rougeos.Notes", "Notizen", 3, 0, "notes.png", "one"];
const MAPS = ["org.gnome.Maps", "Maps", 1];
const TWIN = ["org.example.Maps", "Maps", 1];
const HIDDEN = ["org.example.Hidden", "Hidden", 5];

const installed = (id, more) => ({
  id, name: id, version: "1", source: "flathub", commit: "c", disk: 1, place: "account", in_image: false, running: false,
  installation: "i-1", has_data: "yes", ...more,
});
const kept = (id, more) => ({
  id, name: "Music", removed: 7, running: false, has_data: "yes",
  branches: [{ branch: "stable", source: "flathub", installation: "k-1" }], ...more,
});
const answer = (list, removed = [], more) => ({
  apps: list, kept: removed, kept_apps: "known", kept_left_out: 0, image_apps: "known", sources: [], open_mark: "o", ...more,
});

async function until(is) {
  const end = performance.now() + 5000;
  while (!is()) {
    assert.ok(performance.now() < end, "waited too long");
    await act(() => delay(5));
  }
}

/** The controller in a window, with both stand-ins answering as the test says. */
async function place(t) {
  const service = { list: answer([installed(MAPS[0])]), isFailing: false, watch: undefined, job: 0 };
  const fake = await startFakeService(appsService.list.service, call => {
    if (call.method === "Watch") {
      service.watch = call;
      call.progress({ jobs: [], updates: "on" });
    } else if (call.method === "List" && !service.isFailing) {
      call.answer(service.list);
    } else {
      call.fail("Failed");
    }
  });
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;

  const source = apps.names;
  let publish, unavailable;
  t.mock.property(apps, "names", {
    family: source.family, name: source.name,
    observe(read, none) {
      publish = (rows, isWhole = true) => read(source.read({ apps: rows, iconFolders: ["/icons"], isWhole }, 0));
      unavailable = none;
      return () => {};
    },
  });
  const starts = [];
  globalThis.__kitHost = {
    OpenRequest: class {
      giveUp() {
        return [this.onAbort];
      }
    },
    startApp(id) {
      const { promise, resolve, reject } = Promise.withResolvers();
      starts.push({ id, answer: result => resolve([result]), reject });
      return promise;
    },
  };

  let current, view, isShown = true;
  const closed = new AbortController();
  const window = { closed: closed.signal };
  function Read() {
    current = useAppsPlace(isShown);
    return null;
  }
  const tree = () => createElement(FilesWindowContext.Provider, { value: window }, createElement(Read));
  await act(() => { view = create(tree()); });
  t.after(async () => {
    await act(() => view.unmount());
    process.env.XDG_RUNTIME_DIR = before;
    await fake.stop();
  });
  const show = next => act(() => { isShown = next; view.update(tree()); });
  return {
    get current() { return current; },
    service, fake, starts, closed, show,
    names: (...rows) => act(() => publish(rows)),
    partial: (...rows) => act(() => publish(rows, false)),
    noNames: () => act(() => unavailable()),
    entry: id => current.entries.find(item => item.id === id),
    // A change that the service tells: a job at an app is done.
    async tell(list) {
      service.list = list;
      const name = `job-${++service.job}`;
      service.watch.progress({
        jobs: [{ job: name, kind: "remove", id: MAPS[0], source: "flathub", by: "person", step: "done", changed: true, restart: false }],
        updates: "on",
      });
    },
    async act(run) {
      await act(() => run(current));
    },
  };
}

test("installed apps by the session's names, then the removed ones that kept data", async t => {
  const p = await place(t);
  assert.equal(p.current.status, "loading");
  assert.equal(p.current.removed !== "unknown", true);
  p.service.list = answer([installed(MAPS[0]), installed(TWIN[0], { has_data: "no" })], [
    kept("org.example.Music", { icon: "/home/a/apps/org.example.Music/icon.png" }),
    kept("org.example.Nameless", { name: undefined, name_missing: "not-given", icon: "../x/icon.png", has_data: "not-known" }),
    kept("org.example.Empty", { has_data: "no" }),
  ], { kept_left_out: 3 });
  await p.names(NOTES, MAPS, TWIN, HIDDEN);
  await until(() => p.current.removed === "known" && p.current.entries.length === 5);
  assert.deepEqual(p.current.entries.map(item => [item.id, item.name, item.isInstalled, item.hasData]), [
    [NOTES[0], "Notizen", true, undefined],
    [MAPS[0], "Maps", true, true],
    [TWIN[0], "Maps", true, false],
    ["org.example.Music", "Music", false, true],
    ["org.example.Nameless", "org.example.Nameless", false, undefined],
  ]);
  assert.equal(p.entry(NOTES[0]).isSystemApp, true);
  assert.deepEqual(p.entry(NOTES[0]).icon, { folder: "/icons", file: "notes.png", stamp: "one" });
  assert.deepEqual(p.entry("org.example.Music").icon, { folder: "/home/a/apps/org.example.Music", file: "icon.png", stamp: "7" });
  assert.equal(p.entry("org.example.Nameless").icon, undefined);
  assert.equal(p.current.status, "ready");
  assert.equal(p.current.leftOut, 3);
  assert.deepEqual([p.current.isRemovalOffered, p.current.isReinstallOffered], [false, false]);
});

test("what is not read is not said to be empty, and nothing is said of data that is not read", async t => {
  const p = await place(t);
  p.service.isFailing = true;
  await p.partial();
  assert.equal(p.current.status, "loading");
  await p.partial(MAPS);
  assert.deepEqual([p.current.status, p.current.isIncomplete], ["ready", true]);
  await until(() => p.current.removed === "unknown");
  assert.equal(p.entry(MAPS[0]).hasData, undefined);
  await p.noNames();
  assert.deepEqual([p.current.status, p.current.entries.length], ["unavailable", 0]);

  // A later reading succeeds. The one after it fails: the removed apps stay as read.
  p.service.isFailing = false;
  p.service.list = answer([installed(MAPS[0])], [kept("org.example.Music")]);
  await p.names(MAPS);
  await until(() => p.current.removed === "known" && !!p.entry("org.example.Music"));
  p.service.isFailing = true;
  await p.tell(p.service.list);
  await until(() => p.current.removed === "unknown");
  assert.equal(p.entry("org.example.Music").hasData, undefined);
  assert.equal(p.entry(MAPS[0]).hasData, undefined);
});

test("an index that cannot be read is not an empty one", async t => {
  const p = await place(t);
  p.service.list = answer([installed(MAPS[0])], [], { kept_apps: "not-known" });
  await p.names(MAPS);
  await until(() => p.current.removed === "unknown");
  assert.equal(p.entry(MAPS[0]).hasData, true);
});

test("a question stays through a change of its app and closes when the record is replaced", async t => {
  const p = await place(t);
  await p.names(MAPS, NOTES);
  await until(() => p.entry(MAPS[0])?.hasData === true);
  await p.act(c => c.ask(p.entry(MAPS[0]), "showData"));
  const { revision } = p.entry(MAPS[0]);
  await p.tell(answer([installed(MAPS[0], { has_data: "not-known" })]));
  await until(() => p.entry(MAPS[0]).hasData === undefined);
  assert.equal(p.current.prompt.app, p.entry(MAPS[0]));
  assert.equal(p.entry(MAPS[0]).revision, revision);
  // Removed with its data kept: another record, also under the same id.
  await p.names(NOTES);
  await p.tell(answer([], [kept(MAPS[0])]));
  await until(() => p.entry(MAPS[0])?.isInstalled === false);
  assert.equal(p.current.prompt, undefined);
  assert.notEqual(p.entry(MAPS[0]).revision, revision);

  // A reinstall of the same build, which only the installation tells.
  await p.names(MAPS, NOTES);
  await p.tell(answer([installed(MAPS[0], { installation: "i-2" })]));
  await until(() => p.entry(MAPS[0]).hasData === true);
  await p.act(c => c.ask(p.entry(MAPS[0]), "showData"));
  await p.tell(answer([installed(MAPS[0], { installation: "i-3" })]));
  await until(() => !p.current.prompt);
});

test("a start goes with the press, and a failure is said", async t => {
  const p = await place(t);
  await p.names(MAPS, NOTES);
  const press = () => p.current.act(p.entry(MAPS[0]), "open");
  // Asked in the press's own turn, before anything is awaited.
  press();
  assert.deepEqual(p.starts.map(start => start.id), [MAPS[0]]);
  press();
  assert.equal(p.starts.length, 1);
  await act(async () => p.starts[0].answer({ kind: "started", app: {} }));
  assert.equal(p.current.prompt, undefined);

  for (const [result, question] of [["startFailed", "startFailed"], ["noAnswer", "noAnswer"], ["appMissing", "startFailed"]]) {
    await act(() => press());
    await act(async () => p.starts.at(-1).answer({ kind: result, app: {} }));
    assert.equal(p.current.prompt.question, question);
    await p.act(c => c.cancel());
    assert.equal(p.current.prompt, undefined);
  }
  await act(() => press());
  await act(async () => p.starts.at(-1).reject(new Error("no module")));
  assert.equal(p.current.prompt.question, "startFailed");
  await p.act(c => c.cancel());

  // It went away meanwhile: still said, by the name it was started under.
  await act(() => press());
  await p.names(NOTES);
  await act(async () => p.starts.at(-1).answer({ kind: "appMissing" }));
  assert.equal(p.current.prompt.app.name, "Maps");
  await p.act(c => c.cancel());
});

test("an answer after the place was left says nothing; a removed app is never started", async t => {
  const p = await place(t);
  p.service.list = answer([installed(MAPS[0])], [kept("org.example.Music")]);
  await p.names(MAPS);
  await until(() => !!p.entry("org.example.Music"));
  await p.act(c => c.act(p.entry("org.example.Music"), "open"));
  assert.equal(p.starts.length, 0);
  await p.act(c => c.ask(p.entry("org.example.Music"), "uninstalled"));
  assert.equal(p.current.prompt.app.id, "org.example.Music");
  for (const action of ["reinstall", "keep", "reset", "delete"]) {
    await p.act(c => c.act(p.entry(MAPS[0]), action));
  }
  await act(() => p.current.act(p.entry(MAPS[0]), "open"));
  await p.show(false);
  assert.equal(p.current, undefined);
  await act(async () => p.starts[0].answer({ kind: "startFailed", app: {} }));
  await p.show(true);
  assert.equal(p.current.prompt, undefined);
  // Nothing that changes an app was asked of the service.
  assert.deepEqual([...new Set(p.fake.calls)].sort(), ["List", "Watch"]);
});
