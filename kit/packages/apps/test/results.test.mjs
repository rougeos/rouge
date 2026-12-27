// What the package makes of the native module's answers, over a stand-in for it: every result's
// shape, a path's bytes, and giving a request up. Runs anywhere. The rules themselves are
// checked in Rust (crates/core/src/apps.rs), and with real apps in openFile.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { MAX_FILES, appsForFile, appsForFiles, appsForKind, openableKinds, openFile, openFileWith, openFiles, openFilesWith, saveDefaultApp, startApp } from "../src/index.ts";

const viewer = { id: "org.example.Viewer", name: "Viewer" };
const calls = [];
/** What is answered for each file: one answer for all of them, or a list. */
let answer;
let givenUp;
const answers = (paths) => Promise.resolve(Array.isArray(answer) ? answer : paths.map(() => answer));
const names = (paths) => paths.map((path) => Buffer.from(path).toString("latin1"));
globalThis.__kitHost = {
  OpenRequest: class {
    constructor(files) {
      this.files = files;
    }
    giveUp() {
      return givenUp;
    }
  },
  openFiles: (paths, appId, request) => {
    assert.equal(request.files, paths.length);
    calls.push([...names(paths), appId]);
    return answers(paths);
  },
  appsForFiles: (paths) => (calls.push(names(paths)), answers(paths)),
  appsForKinds: async (kind) => (calls.push(kind), answer),
  saveDefaultApp: async (kind, appId) => (calls.push([kind, appId]), answer),
  startApp: (appId, request) => {
    assert.equal(request.files, 1);
    calls.push([appId]);
    return answers([appId]);
  },
};

test("each answer has its own fields and no other", async () => {
  const app = viewer;
  const fileKind = "image/png";
  for (const [native, result] of [
    [{ kind: "delivered", app }, { kind: "delivered", app }],
    [{ kind: "canceled" }, { kind: "canceled" }],
    [{ kind: "needsChoice", fileKind, apps: [app], reason: "noDefault" }, { kind: "needsChoice", fileKind, apps: [app], reason: "noDefault" }],
    [{ kind: "noApp", fileKind, reason: "savedAppUnavailable" }, { kind: "noApp", fileKind, reason: "savedAppUnavailable" }],
    [{ kind: "fileMissing" }, { kind: "fileMissing" }],
    [{ kind: "fileUnreadable", errno: 13, isTimedOut: false }, { kind: "fileUnreadable", code: "EACCES" }],
    [{ kind: "fileUnreadable", isTimedOut: true }, { kind: "fileUnreadable", code: "ETIMEDOUT" }],
    [{ kind: "fileUnreadable", isTimedOut: false }, { kind: "fileUnreadable", code: undefined }],
    [{ kind: "appMissing" }, { kind: "appMissing" }],
    [{ kind: "kindNotOpened", app, fileKind }, { kind: "kindNotOpened", app, fileKind }],
    [{ kind: "nameNotCarried", app }, { kind: "nameNotCarried", app }],
    [{ kind: "refused", app, reason: "byApp" }, { kind: "refused", app, reason: "byApp" }],
    [{ kind: "refused", app, reason: "notInHome" }, { kind: "refused", app, reason: "notInHome" }],
    [{ kind: "refused", reason: "sandboxed" }, { kind: "refused", reason: "sandboxed" }],
    [{ kind: "refused", reason: "temporaryFolder" }, { kind: "refused", reason: "temporaryFolder" }],
    [{ kind: "refused", reason: "tooMany" }, { kind: "refused", reason: "tooMany" }],
    [{ kind: "noAnswer", app }, { kind: "noAnswer", app }],
    [{ kind: "startFailed", app }, { kind: "startFailed", app }],
  ]) {
    answer = native;
    assert.deepEqual(await openFile("/a"), result);
  }
  answer = { kind: "apps", fileKind, apps: [app], reason: "choicesUnreadable" };
  assert.deepEqual(await appsForFile("/a"), { kind: "apps", fileKind, apps: [app], defaultId: undefined, defaultFrom: undefined, reason: "choicesUnreadable" });
  answer = { kind: "apps", fileKind, apps: [app], defaultId: app.id, defaultFrom: "onlyApp" };
  assert.deepEqual(await appsForFile("/a"), { kind: "apps", fileKind, apps: [app], defaultId: app.id, defaultFrom: "onlyApp", reason: undefined });
});

test("an app that was to be started has its own answers", async () => {
  const app = viewer;
  for (const result of [
    { kind: "activated", app },
    { kind: "started", app },
    { kind: "canceled" },
    { kind: "appMissing" },
    { kind: "refused", reason: "sandboxed" },
    { kind: "refused", reason: "byApp", app },
    { kind: "noAnswer", app },
    { kind: "startFailed", app },
  ]) {
    answer = result;
    assert.deepEqual(await startApp(app.id), result);
  }
  calls.length = 0;
  assert.deepEqual(await startApp(app.id, { signal: AbortSignal.abort() }), { kind: "canceled" });
  await assert.rejects(startApp(undefined), TypeError);
  assert.deepEqual(calls, []);
  const { startApp: native } = globalThis.__kitHost;
  delete globalThis.__kitHost.startApp;
  await assert.rejects(startApp(app.id), /older/);
  globalThis.__kitHost.startApp = native;
});

test("a path goes as its bytes, and one no file can have is a mistake in the code", async () => {
  answer = { kind: "fileMissing" };
  calls.length = 0;
  await openFile("/é");
  await openFileWith(new Uint8Array([0x2f, 0xff]), viewer.id);
  await appsForFile(Buffer.from("/b"));
  assert.deepEqual(calls, [["/Ã©", undefined], ["/\xff", viewer.id], ["/b"]]);
  calls.length = 0;
  for (const bad of ["a.png", "", "/a\0", "/\ud800", new Uint8Array(), undefined, 3, new URL("file:///a")]) {
    await assert.rejects(openFile(bad), TypeError);
    await assert.rejects(appsForFile(bad), TypeError);
  }
  await assert.rejects(openFileWith("/a", undefined), TypeError);
  assert.deepEqual(calls, []);
});

test("several files go in one call, and each has its answer", async () => {
  calls.length = 0;
  answer = [{ kind: "delivered", app: viewer }, { kind: "fileMissing" }];
  assert.deepEqual(await openFiles(["/b", "/a"]), answer);
  assert.deepEqual(await openFilesWith(["/b", "/a"], viewer.id), answer);
  assert.deepEqual(calls, [["/b", "/a", undefined], ["/b", "/a", viewer.id]]);
  answer = [];
  assert.deepEqual(await openFiles([]), []);
  calls.length = 0;
  await assert.rejects(openFiles(["/a", "b"]), TypeError);
  await assert.rejects(appsForFiles(["/a", "b"]), TypeError);
  await assert.rejects(openFilesWith(["/a"], undefined), TypeError);
  assert.deepEqual(calls, []);
});

test("the apps for a selection are those that every file has", async () => {
  const other = { id: "org.example.Other", name: "Other" };
  const third = { id: "org.example.Third", name: "Third" };
  const file = (...apps) => ({ kind: "apps", fileKind: "image/png", apps, reason: "noDefault" });
  const common = async (...files) => {
    answer = files;
    const result = await appsForFiles(files.map((_, i) => `/${i}`));
    assert.deepEqual([result.kind, result.files.map((f) => f.kind)], ["files", files.map((f) => f.kind)]);
    return result.common;
  };
  assert.deepEqual(await common(file(other, third, viewer), file(viewer, other), file(other, viewer)), [other, viewer]);
  assert.deepEqual(await common(file(other, viewer)), [other, viewer]);
  assert.deepEqual(await common(file(viewer), file(other)), [], "none in common");
  assert.deepEqual(await common(file(viewer), file()), []);
  assert.equal(await common(file(viewer), { kind: "fileMissing" }), undefined, "one that has no list");
  assert.deepEqual(await common(), []);
  calls.length = 0;
  assert.deepEqual(await appsForFiles(Array(MAX_FILES + 1).fill("/a")), { kind: "tooMany" });
  assert.deepEqual(calls, []);
});

test("a request is given up at once, before and after its file went", async () => {
  answer = { kind: "delivered", app: viewer };
  calls.length = 0;
  assert.deepEqual(await openFile("/a", { signal: AbortSignal.abort() }), { kind: "canceled" });
  assert.deepEqual(calls, []);
  const never = new Promise(() => {});
  const { openFiles: native } = globalThis.__kitHost;
  globalThis.__kitHost.openFiles = () => never;
  for (const result of [{ kind: "canceled" }, { kind: "noAnswer", app: viewer }]) {
    givenUp = [result];
    const stop = new AbortController();
    const asked = openFile("/a", { signal: stop.signal });
    stop.abort();
    assert.deepEqual(await asked, result);
  }
  // Of several, each has its own.
  givenUp = [{ kind: "delivered", app: viewer }, { kind: "noAnswer", app: viewer }, { kind: "canceled" }];
  const several = new AbortController();
  const asked = openFiles(["/a", "/b", "/c"], { signal: several.signal });
  several.abort();
  assert.deepEqual(await asked, givenUp);
  assert.deepEqual(await openFiles(["/a", "/b"], { signal: AbortSignal.abort() }), [{ kind: "canceled" }, { kind: "canceled" }]);
  globalThis.__kitHost.openFiles = native;
  // An abort after the answer changes nothing.
  const stop = new AbortController();
  assert.equal((await openFile("/a", { signal: stop.signal })).kind, "delivered");
  stop.abort();
});

test("a native module older than the package is said", async () => {
  const host = globalThis.__kitHost;
  globalThis.__kitHost = {};
  await assert.rejects(openFile("/a"), /older than @rouge-kit\/apps/);
  await assert.rejects(appsForFile("/a"), /older than @rouge-kit\/apps/);
  await assert.rejects(saveDefaultApp("a/b", "a.b"), /older than @rouge-kit\/apps/);
  globalThis.__kitHost = host;
});

test("a kind is answered as a file is, with what to show of it", async () => {
  const found = { kind: "apps", fileKind: "image/png", apps: [viewer], defaultId: viewer.id, defaultFrom: "person" };
  const row = { fileKind: "image/png", apps: [viewer], defaultId: viewer.id, defaultFrom: "person", reason: undefined, group: "file", name: undefined, extensions: ["png"] };
  answer = { kinds: [{ group: "file", extensions: ["png"], found }] };
  assert.deepEqual(await openableKinds(), { kind: "kinds", kinds: [row] });
  assert.deepEqual(await appsForKind("image/x-png"), { kind: "apps", ...row });
  answer = { kinds: [{ group: "file", name: "Imagem", nameLanguage: "pt-BR", extensions: ["png"], found }] };
  assert.deepEqual(await appsForKind("image/png"), { kind: "apps", ...row, name: "Imagem", nameLanguage: "pt-BR" });
  answer = { kinds: [] };
  assert.deepEqual(await appsForKind("a/b"), { kind: "unknownKind" });
  answer = { unavailable: "timedOut", kinds: [] };
  for (const ask of [openableKinds, () => appsForKind("a/b")]) {
    assert.deepEqual(await ask(), { kind: "unavailable", reason: "timedOut" });
  }
  assert.deepEqual(calls.splice(-6), [null, "image/x-png", "image/png", "a/b", null, "a/b"]);
});

test("a choice that is saved says what became of it", async () => {
  const results = [
    { kind: "saved", didOthersChange: false }, { kind: "failed", didOthersChange: true },
    { kind: "unknownKind" }, { kind: "appUnavailable" }, { kind: "choicesUnreadable" },
  ];
  for (const result of results) {
    answer = result;
    assert.deepEqual(await saveDefaultApp("a/b", viewer.id), result);
  }
  for (const reason of ["sandboxed", "timedOut"]) {
    answer = { kind: reason };
    assert.deepEqual(await saveDefaultApp("a/b", viewer.id), { kind: "unavailable", reason });
  }
  assert.deepEqual(calls.splice(-7), Array(7).fill(["a/b", viewer.id]));
  await assert.rejects(saveDefaultApp("a/b"), TypeError);
});
