// An app's folders in Settings (T2891): the controller over Kit's stand-in for the answers service,
// and the page over the rows that it gives.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeAnswers } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";
import { create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const scratch = join(app, "../../build");
await mkdir(scratch, { recursive: true });
const dir = await mkdtemp(join(scratch, "file-permissions-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "page.mjs");
await build({
  stdin: {
    contents: `export { useAppPermissions } from "./src/useAppPermissions.ts";
      export { PermissionsPage } from "./src/permissionsPage.tsx";
      export { fake, Fakes } from "@rouge-kit/react";
      export { Select } from "@rouge-kit/components";
      export { appsService } from "@rouge-kit/system";`,
    resolveDir: app,
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useAppPermissions, PermissionsPage, fake, Fakes, Select, appsService } = await import(pathToFileURL(bundle).href);

// The services' words for folders. They are written here and nowhere else.
const DOWNLOADS = { name: "xdg-download", level: "write" };
const DOCUMENTS = { name: "xdg-documents", level: "read" };
const VIDEOS = { name: "xdg-videos", level: "write" };
const EVERY_READ = { name: "files", level: "read" };
const word = ({ name, level }) => `folder:${level === "write" ? "rw" : "ro"}:${name}`;

const id = "app.example.One";
const value = value => ({ kind: "value", value });
const done = value => ({ kind: "done", value });
const copy = { id, place: "account", commit: "build", installation: value("first"), source: "example", name: value("One") };

/** `access` is what the apps service answers, read by Kit. `said` is what the person said, as the
 *  stand-in keeps it; `onCall` takes another end of a call. */
async function fixture(t, { access = {}, said = {}, onCall, answers, asked = ["files"] } = {}) {
  const saves = [];
  const socket = await startFakeAnswers({}, (call, serve) => {
    if (call.method === "Save") saves.push(call.parameters);
    (onCall ?? ((_, usual) => usual()))(call, serve);
  }, { [id]: said });
  t.after(() => socket.stop());
  const installed = appsService.access.read({
    id, place: "account", source: "example", branch: "stable", commit: "build", first_start: false, asks: asked,
    access: { gets: [], refused: [] }, ...access,
  });
  const source = {
    answers: answers ?? socket.answers,
    read: socket.service.read,
    async list() { return done({ apps: [copy], imageApps: "known" }); },
    async access() { return done(installed); },
    follow(signal, update) {
      const { promise, resolve } = Promise.withResolvers();
      signal.addEventListener("abort", () => resolve(done({ jobs: [] })), { once: true });
      update({ jobs: [] });
      return promise;
    },
  };
  const state = {};
  function Page() {
    state.page = useAppPermissions(socket.service, source);
    return null;
  }
  let tree;
  await act(async () => { tree = create(createElement(Page)); });
  t.after(() => act(() => tree.unmount()));
  const ready = async () => {
    const end = performance.now() + 5000;
    do {
      assert.ok(performance.now() < end, "no reading");
      await act(() => new Promise(resolve => setTimeout(resolve, 20)));
    } while (state.page.status === "loading" || state.page.saving);
    return state.page;
  };
  await ready();
  const row = () => state.page.files.apps[0];
  const choose = async choice => {
    await act(async () => state.page.files.set(id, choice));
    return ready();
  };
  return { state, socket, saves, ready, row, choose };
}

const states = row => [row().state, row().allowed];

test("an older yes to all folders shows beside a narrow request and is narrowed in one Save", async t => {
  const { row, choose, saves, socket } = await fixture(t, { access: { folders: [DOWNLOADS] }, said: { files: true } });
  assert.deepEqual(states(row), ["previous", undefined]);
  assert.deepEqual(row().requested, [DOWNLOADS]);
  const before = await socket.service.read(id);
  await choose("requested");
  assert.deepEqual(saves, [{
    app: id, origin: "settings", revision: before.revision,
    answers: [{ word: "files", yes: false }, { word: word(DOWNLOADS), yes: true }],
  }]);
  assert.deepEqual(states(row), ["requested", undefined]);
});

test("no access names every requested folder, and all folders is not offered back", async t => {
  const { row, choose, saves, state } = await fixture(t, { access: { folders: [DOWNLOADS, DOCUMENTS] }, said: { files: true } });
  await choose("none");
  assert.deepEqual(saves[0].answers, [
    { word: "files", yes: false }, { word: word(DOWNLOADS), yes: false }, { word: word(DOCUMENTS), yes: false },
  ]);
  assert.equal(row().state, "none");
  assert.equal(state.page.problem, undefined);
});

test("a build that asks for all folders, or for reading them all", async t => {
  const all = await fixture(t, { said: { files: true } });
  assert.deepEqual([all.row().state, all.row().requested, all.row().isScopeKnown], ["requested", undefined, true]);
  await all.choose("none");
  await all.choose("requested");
  assert.deepEqual(all.saves[1].answers, [{ word: "files", yes: true }]);
  const read = await fixture(t, { access: { folders: [EVERY_READ] }, said: { files: true } });
  assert.equal(read.row().state, "previous");
});

test("folders the system can’t name mean all folders, and nothing to narrow to", async t => {
  const { row, choose, saves } = await fixture(t, {
    access: { folders: [{ name: DOWNLOADS.name, level: "append" }] }, said: { files: true },
  });
  assert.deepEqual([row().state, row().requested, row().isScopeKnown], ["previous", undefined, false]);
  await choose("requested");
  assert.equal(saves.length, 0);
  await choose("none");
  assert.deepEqual(saves[0].answers, [{ word: "files", yes: false }]);
});

test("a saved choice that can’t be told is neither narrowed nor called no access", async t => {
  const answers = {
    list: {
      family: "unknown-folders", name: "answers.list",
      observe(onValue) {
        onValue({ apps: [{ id, words: [], folderAnswers: [{ word: "files", state: "not-known" }] }], revision: 41 });
        return () => {};
      },
    },
    async refresh() { return { isCurrent: true }; },
  };
  const { row, choose, saves, state } = await fixture(t, { access: { folders: [DOWNLOADS] }, answers });
  assert.equal(row().state, "unavailable");
  assert.equal(state.page.isIncomplete, true);
  await choose("none");
  assert.equal(saves.length, 0);
});

test("a folder is missing only where the service says so", async t => {
  const { row } = await fixture(t, { access: { folders: [DOWNLOADS, { ...VIDEOS, missing: true }] }, said: { files: true } });
  assert.deepEqual(row().missing.map(folder => folder.name), [VIDEOS.name]);
});

test("an app that asks for no folder question has no row, whatever was said before", async t => {
  const { state } = await fixture(t, { asked: [], said: { files: true } });
  assert.deepEqual(state.page.files.apps, []);
});

test("part of a request is shown as partly allowed, and can be completed", async t => {
  const { row, choose } = await fixture(t, {
    access: { folders: [DOWNLOADS, DOCUMENTS] }, said: { files: false, [word(DOCUMENTS)]: true },
  });
  assert.equal(row().state, "partial");
  assert.deepEqual(row().allowed, [DOCUMENTS]);
  await choose("requested");
  assert.equal(row().state, "requested");
});

test("an update that now asks only to read gets only reading from an older yes to write", async t => {
  const reading = { ...DOWNLOADS, level: "read" };
  const { row } = await fixture(t, { access: { folders: [reading] }, said: { files: false, [word(DOWNLOADS)]: true } });
  assert.equal(row().state, "requested");
});

test("before the first start there is a request and no switch", async t => {
  const { row, choose, saves } = await fixture(t, { access: { first_start: true, folders: [DOWNLOADS] } });
  assert.equal(row().state, "pending");
  await choose("none");
  assert.equal(saves.length, 0);
});

test("after a Save the page shows what is kept, not what was sent", async t => {
  const { row, choose } = await fixture(t, {
    access: { folders: [DOWNLOADS] }, said: { files: true },
    onCall(call, serve) {
      // The service keeps something else than what was asked.
      if (call.method === "Save") call.parameters.answers = [{ word: "files", yes: false }];
      serve();
    },
  });
  await choose("requested");
  assert.equal(row().state, "none");
});

for (const [what, isKept, expected] of [["kept", true, "requested"], ["dropped", false, "previous"]]) {
  test(`a lost reply after a ${what} Save is not known, and is read again`, async t => {
    const { row, choose, state, saves } = await fixture(t, {
      access: { folders: [DOWNLOADS] }, said: { files: true },
      onCall(call, serve) {
        if (call.method !== "Save") return serve();
        // Kept and then no answer, or no answer and nothing kept.
        if (!isKept) return call.close();
        call.answer = () => call.close();
        serve();
      },
    });
    await choose("requested");
    assert.equal(saves.length, 1);
    assert.equal(state.page.problem, "unknown");
    assert.equal(state.page.status, "ready");
    assert.equal(row().state, expected);
  });
}

test("a Save that lost a race is read again, and the person chooses again", async t => {
  let isFirst = true;
  const { row, choose, state, saves } = await fixture(t, {
    access: { folders: [DOWNLOADS] }, said: { files: true },
    onCall(call, serve) {
      if (call.method === "Save" && isFirst) {
        isFirst = false;
        return call.fail("Changed");
      }
      serve();
    },
  });
  await choose("none");
  assert.equal(state.page.problem, "changed");
  assert.equal(row().state, "previous");
  assert.equal(saves.length, 1);
  await choose("none");
  assert.equal(row().state, "none");
});

test("an older folder that the build no longer asks for is given a no in the same Save", async t => {
  const { row, choose, saves } = await fixture(t, {
    access: { folders: [DOWNLOADS] }, said: { files: false, [word(VIDEOS)]: true, [word(DOWNLOADS)]: true },
  });
  assert.equal(row().state, "requested");
  await choose("none");
  assert.deepEqual(saves[0].answers,
    [{ word: "files", yes: false }, { word: word(DOWNLOADS), yes: false }, { word: word(VIDEOS), yes: false }]);
});

test("a yes to one folder is part of a build that now asks for all", async t => {
  const { row } = await fixture(t, { said: { files: false, [word(DOWNLOADS)]: true } });
  assert.deepEqual(states(row), ["partial", [DOWNLOADS]]);
});

// A name from a package: long, with a character that turns the direction of writing.
const ODD = { name: "~/files/" + "Long ".repeat(9) + "\u202eeman: odd", level: "write" };

test("a long or odd folder name is saved as it is and drawn clean", async t => {
  const { row, choose, saves } = await fixture(t, { access: { folders: [ODD] }, said: { files: true } });
  await choose("requested");
  assert.equal(saves[0].answers[1].word, word(ODD));
  assert.equal(row().state, "requested");
  const page = await draw(t, { state: "requested", requested: [ODD] });
  assert.match(page.text, /Long Long/);
  assert.doesNotMatch(page.text, /\u202e/);
});

/** The page over one row, as the controller gives it. */
async function draw(t, row) {
  const sets = [];
  const permissions = fake(useAppPermissions, () => ({
    status: "ready", identity: [], microphone: [], isIncomplete: false, saving: undefined, problem: undefined,
    refresh: () => {}, set: () => {},
    files: {
      apps: [{ id, name: "One", isScopeKnown: true, missing: [], allowed: undefined, requested: [DOWNLOADS], ...row }],
      set: (...args) => sets.push(args),
    },
  }));
  let tree;
  await act(async () => {
    tree = create(createElement(Fakes, { fakes: [permissions] }, createElement(PermissionsPage, { answersService: {} })));
  });
  t.after(() => act(() => tree.unmount()));
  const select = tree.root.findAllByType(Select)[0];
  return {
    sets, select,
    options: select?.props.options.map(option => option.label.toString()),
    text: tree.root.findAllByType("text").map(node => node.children.join("")).join("\n"),
  };
}

test("the page offers what each state allows, in Kit’s words", async t => {
  const previous = await draw(t, { state: "previous" });
  assert.deepEqual(previous.options, ["All Folders", "Requested Folders Only", "No Access"]);
  assert.match(previous.text, /Requested\nSee and change files in Downloads\nAllowed\nSee and change files in your folders/);
  previous.select.props.onChange("requested");
  previous.select.props.onChange("previous");
  assert.deepEqual(previous.sets, [[id, "requested"]]);

  const requested = await draw(t, { state: "requested" });
  assert.deepEqual(requested.options, ["Requested Folders Only", "No Access"]);
  assert.match(requested.text, /Requested and Allowed\nSee and change files in Downloads/);
  assert.match(requested.text, /Changes take effect the next time you open the app\./);

  const unknownScope = await draw(t, { state: "previous", isScopeKnown: false, requested: undefined });
  assert.deepEqual(unknownScope.options, ["All Folders", "No Access"]);
  assert.match(unknownScope.text, /Requested\nSee and change files in your folders/);

  const partial = await draw(t, { state: "partial", requested: [DOWNLOADS, DOCUMENTS], allowed: [DOCUMENTS] });
  assert.deepEqual(partial.options, ["Partially Allowed", "Requested Folders Only", "No Access"]);
  assert.match(partial.text, /Allowed\nSee files in Documents/);

  const reading = await draw(t, { state: "none", requested: [EVERY_READ] });
  assert.deepEqual(reading.options, ["As Requested", "No Access"]);

  const missing = await draw(t, { state: "requested", requested: [VIDEOS], missing: [VIDEOS] });
  assert.match(missing.text, /Not found on this computer\nSee and change files in Videos/);

  for (const [state, value] of [["pending", "Ask on Next Open"], ["unavailable", "Unavailable"]]) {
    const other = await draw(t, { state });
    assert.equal(other.select, undefined);
    assert.ok(other.text.includes(value));
    assert.doesNotMatch(other.text, /No Access|\nAllowed/);
  }
});
