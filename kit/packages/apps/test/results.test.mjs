// What the package makes of the native module's answers, over a stand-in for it: every result's
// shape, a path's bytes, and giving a request up. Runs anywhere. The rules themselves are
// checked in Rust (crates/core/src/apps.rs), and with real apps in openFile.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { appsForFile, openFile, openFileWith } from "../src/index.ts";

const viewer = { id: "org.example.Viewer", name: "Viewer" };
const calls = [];
let answer;
let givenUp;
globalThis.__kitHost = {
  OpenRequest: class {
    giveUp() {
      return givenUp;
    }
  },
  openFile: (path, appId) => (calls.push([Buffer.from(path).toString("latin1"), appId]), Promise.resolve(answer)),
  appsForFile: (path) => (calls.push([Buffer.from(path).toString("latin1")]), Promise.resolve(answer)),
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

test("a request is given up at once, before and after its file went", async () => {
  answer = { kind: "delivered", app: viewer };
  calls.length = 0;
  assert.deepEqual(await openFile("/a", { signal: AbortSignal.abort() }), { kind: "canceled" });
  assert.deepEqual(calls, []);
  const never = new Promise(() => {});
  const { openFile: native } = globalThis.__kitHost;
  globalThis.__kitHost.openFile = () => never;
  for (const [app, result] of [[null, { kind: "canceled" }], [viewer, { kind: "noAnswer", app: viewer }]]) {
    givenUp = app;
    const stop = new AbortController();
    const asked = openFile("/a", { signal: stop.signal });
    stop.abort();
    assert.deepEqual(await asked, result);
  }
  globalThis.__kitHost.openFile = native;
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
  globalThis.__kitHost = host;
});
