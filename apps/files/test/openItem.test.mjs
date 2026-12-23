import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-open-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "open.mjs");
await build({
  entryPoints: [join(app, "src/useOpenItem.ts")],
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
// A missing test double can never reach the installed applications.
globalThis.__kitHost = {};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
const { useOpenItem } = await import(pathToFileURL(bundle).href);

const imageApp = Object.freeze({ id: "sample.view", name: "View" });
const image = Object.freeze({ kind: "file", name: "sample.png" });
const imageApps = Object.freeze({ kind: "apps", apps: [imageApp], defaultId: imageApp.id, fileKind: "image/png" });

async function openController(t, apps, selection = image, path = "") {
  const result = {};
  const Read = ({ folder, entry }) => {
    result.current = useOpenItem(dir + "/", folder, entry, apps);
    return undefined;
  };
  let root;
  t.after(() => act(() => root.unmount()));
  await act(() => { root = create(createElement(Read, { entry: selection, folder: path })); });
  result.select = (entry, folder = "") => act(() => { root.update(createElement(Read, { entry, folder })); });
  return result;
}

test("file open uses the exact byte keys and asks even when only one replacement remains", async t => {
  const choice = { kind: "needsChoice", reason: "savedAppUnavailable", fileKind: "image/png", apps: [imageApp] };
  const apps = {
    openFile: t.mock.fn(async () => choice),
    openFileWith: t.mock.fn(async () => ({ kind: "appMissing" })),
  };
  const selected = Object.freeze({ kind: "file", name: "\0fe", label: "\\xFE" });
  const browser = await openController(t, apps, selected, "Pictures/\0ff");
  const expected = Buffer.concat([Buffer.from(join(dir, "Pictures") + "/"), Buffer.from([255, 47, 254])]);
  await act(() => browser.current.open());
  assert.deepEqual(apps.openFile.mock.calls[0].arguments[0], expected);
  assert.deepEqual(browser.current.state, choice);
  await act(() => browser.current.open());
  await act(() => browser.current.openWith("absent"));
  assert.equal(apps.openFileWith.mock.callCount(), 0);
  await act(() => browser.current.openWith(imageApp.id));
  assert.deepEqual(apps.openFileWith.mock.calls[0].arguments.slice(0, 2), [expected, imageApp.id]);
  assert.deepEqual(browser.current.state, { kind: "appMissing" });
  assert.equal(apps.openFile.mock.callCount(), 1);
  assert.equal(apps.openFileWith.mock.callCount(), 1);
});

test("file open lists without launching and opens once in the chosen app", async t => {
  const apps = {
    appsForFile: t.mock.fn(async () => imageApps),
    openFile: t.mock.fn(),
    openFileWith: t.mock.fn(async () => ({ kind: "delivered", app: imageApp })),
  };
  const browser = await openController(t, apps, { kind: "file", name: "\\xFE" });
  await act(() => browser.current.listApps());
  assert.equal(browser.current.state.defaultId, imageApp.id);
  assert.equal(apps.openFileWith.mock.callCount(), 0);
  await act(() => browser.current.cancel());
  assert.equal(browser.current.state, undefined);
  await act(() => browser.current.openWith(imageApp.id));
  assert.equal(apps.openFileWith.mock.callCount(), 0);
  await act(() => browser.current.listApps());
  await act(async () => {
    await Promise.all([browser.current.openWith(imageApp.id), browser.current.openWith(imageApp.id)]);
  });
  const literal = Buffer.from(join(dir, "\\xFE"));
  assert.deepEqual(apps.appsForFile.mock.calls[0].arguments, [literal]);
  assert.deepEqual(apps.openFileWith.mock.calls[0].arguments.slice(0, 2), [literal, imageApp.id]);
  assert.equal(apps.openFileWith.mock.callCount(), 1);
  assert.equal(apps.openFile.mock.callCount(), 0);
  assert.equal(browser.current.state.kind, "delivered");
});

test("file open keeps Kit’s cancellation outcome and never retries an uncertain delivery", async t => {
  let outcome = { kind: "canceled" };
  const apps = {
    openFile: t.mock.fn((_, { signal }) => new Promise(resolve => {
      signal.addEventListener("abort", () => resolve(outcome), { once: true });
    })),
  };
  const browser = await openController(t, apps);
  for (const reply of [{ kind: "canceled" }, { kind: "noAnswer", app: imageApp }]) {
    outcome = reply;
    let delivery;
    await act(() => {
      delivery = browser.current.open();
      void browser.current.open();
    });
    assert.equal(browser.current.state.kind, "opening");
    assert.equal(browser.current.canOpen, false);
    await act(async () => {
      browser.current.cancel();
      await delivery;
    });
    assert.deepEqual(browser.current.state, reply);
  }
  await act(() => { void browser.current.open(); });
  assert.equal(browser.current.canOpen, false);
  assert.equal(apps.openFile.mock.callCount(), 2);
});

test("file open leaves directories to Files and discards late choices after cancellation or navigation", async t => {
  const first = Promise.withResolvers();
  const second = Promise.withResolvers();
  const apps = {
    openFile: t.mock.fn(),
    appsForFile: t.mock.fn(() => second.promise),
  };
  apps.appsForFile.mock.mockImplementationOnce(() => first.promise);
  const browser = await openController(t, apps);
  const old = browser.current;
  await act(() => { void browser.current.listApps(); });
  await act(() => browser.current.cancel());
  await act(() => { void browser.current.listApps(); });
  await act(() => { first.resolve(imageApps); });
  assert.equal(browser.current.state.kind, "listing");
  await browser.select({ kind: "directory", name: "Pictures" });
  await act(() => { second.resolve(imageApps); });
  assert.equal(browser.current.state, undefined);
  assert.equal(browser.current.canOpen, false);
  await act(() => browser.current.open());
  await act(() => old.open());
  assert.equal(apps.openFile.mock.callCount(), 0);
});

test("file open keeps missing handlers, denied access and an app refusal distinct", async t => {
  let outcome;
  const apps = { openFile: t.mock.fn(async () => outcome) };
  const browser = await openController(t, apps);
  for (const reply of [
    { kind: "noApp", fileKind: "image/png", reason: "savedAppUnavailable" },
    { kind: "fileUnreadable", code: "EACCES" },
    { kind: "refused", reason: "byApp", app: imageApp },
  ]) {
    outcome = reply;
    await act(() => browser.current.open());
    assert.deepEqual(browser.current.state, reply);
  }
  assert.equal(apps.openFile.mock.callCount(), 3);
});

test("a same-name replacement discards the choices and callbacks for the old file", async t => {
  const apps = {
    appsForFile: t.mock.fn(async () => imageApps),
    openFileWith: t.mock.fn(async () => ({ kind: "delivered", app: imageApp })),
  };
  const browser = await openController(t, apps);
  await act(() => browser.current.listApps());
  const old = browser.current;
  const replacement = { ...image };
  await browser.select(replacement);
  assert.equal(browser.current.state, undefined);
  await act(() => browser.current.listApps());
  await act(() => old.openWith(imageApp.id));
  assert.equal(apps.openFileWith.mock.callCount(), 0);
  assert.equal(browser.current.state.kind, "apps");
  await act(() => browser.current.openWith(imageApp.id));
  assert.equal(apps.openFileWith.mock.callCount(), 1);
});

test("an open that settles after going away and returning cannot change the new result", async t => {
  const old = Promise.withResolvers();
  const apps = { openFile: t.mock.fn(async () => ({ kind: "fileMissing" })) };
  apps.openFile.mock.mockImplementationOnce(() => old.promise);
  const browser = await openController(t, apps);
  const first = browser.current;
  await act(() => { void first.open(); });
  await browser.select({ kind: "file", name: "renamed.png" });
  assert.equal(apps.openFile.mock.calls[0].arguments[1].signal.aborted, true);
  await browser.select(image);
  await act(() => first.open());
  assert.equal(apps.openFile.mock.callCount(), 1);
  await act(() => browser.current.open());
  await act(() => { old.resolve({ kind: "delivered", app: imageApp }); });
  assert.deepEqual(browser.current.state, { kind: "fileMissing" });
});

test("Kit lists exact paths, keeps the source of a default and permits opening once with unreadable preferences", async t => {
  const apps = { ...imageApps, defaultFrom: "onlyApp" };
  const choice = { kind: "needsChoice", apps: [imageApp], reason: "choicesUnreadable", fileKind: "image/png" };
  const host = {
    OpenRequest: class {},
    appsForFiles: t.mock.fn(async () => [apps]),
    openFiles: t.mock.fn(async (_, id) => [id ? { kind: "delivered", app: imageApp } : choice]),
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  const raw = { kind: "file", name: "\0fe", label: "\\xFE" };
  const browser = await openController(t, undefined, raw, "Pictures/\0ff/\\xFF");
  const bytes = Buffer.concat([Buffer.from(dir + "/Pictures/"), Buffer.of(255), Buffer.from("/\\xFF/"), Buffer.of(254)]);
  for (const source of ["onlyApp", "person", "system"]) {
    apps.defaultFrom = source;
    await act(() => browser.current.listApps());
    assert.equal(browser.current.state.defaultFrom, source);
    assert.deepEqual(host.appsForFiles.mock.calls.at(-1).arguments[0], [bytes]);
    await act(() => browser.current.cancel());
  }
  assert.equal(host.openFiles.mock.callCount(), 0);
  await act(() => browser.current.open());
  assert.deepEqual(browser.current.state, choice);
  await act(() => browser.current.openWith(imageApp.id));
  assert.equal(browser.current.state.kind, "delivered");
  assert.deepEqual(host.openFiles.mock.calls.map(call => call.arguments.slice(0, 2)), [
    [[bytes], undefined], [[bytes], imageApp.id],
  ]);
  await browser.select({ kind: "file", name: raw.label }, "Pictures/\\xFF/\\xFF");
  await act(() => browser.current.listApps());
  const literal = Buffer.from(join(dir, "Pictures", "\\xFF", "\\xFF", raw.label));
  assert.deepEqual(host.appsForFiles.mock.calls.at(-1).arguments[0], [literal]);
});

test("file open rejects malformed parent and leaf keys before handing a path to Kit", async t => {
  const apps = { openFile: t.mock.fn(), appsForFile: t.mock.fn(), openFileWith: t.mock.fn() };
  for (const name of ["", ".", "..", "bad\ud800", "\udfff", "a\0b", "\0ff2f", "\0ff00", "\0FF", "\0ff1", "\x0061"]) {
    await assert.rejects(openController(t, apps, image, "Pictures/" + name + "/Drafts"), TypeError);
    await assert.rejects(openController(t, apps, { kind: "file", name }, "Pictures"), TypeError);
  }
  await assert.rejects(openController(t, apps, { kind: "file", name: "a/b" }), TypeError);
  for (const request of Object.values(apps)) {
    assert.equal(request.mock.callCount(), 0);
  }
});

test("Kit reports a failed start once and the next selection clears it", async t => {
  const failed = { kind: "startFailed", app: imageApp };
  const host = { OpenRequest: class {}, openFiles: t.mock.fn(async () => [failed]) };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  const browser = await openController(t);
  await act(() => browser.current.open());
  assert.deepEqual(browser.current.state, failed);
  await browser.select({ ...image, name: "another.png" });
  assert.equal(browser.current.state, undefined);
  assert.equal(host.openFiles.mock.callCount(), 1);
});

test("Kit distinguishes an aborted request before handoff from one that may have been delivered", async t => {
  let delivered;
  const late = Promise.withResolvers();
  const host = {
    OpenRequest: class {
      giveUp() { return [delivered ? { kind: "noAnswer", app: delivered } : { kind: "canceled" }]; }
    },
    openFiles: t.mock.fn(() => late.promise),
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  const browser = await openController(t);
  for (delivered of [undefined, imageApp]) {
    await act(async () => {
      const opening = browser.current.open();
      browser.current.cancel();
      await opening;
    });
    assert.equal(browser.current.state.kind, delivered ? "noAnswer" : "canceled");
  }
  await act(() => { late.resolve([{ kind: "delivered", app: imageApp }]); });
  assert.equal(browser.current.state.kind, "noAnswer");
  await act(() => browser.current.open());
  assert.equal(host.openFiles.mock.callCount(), 2);
});

test("a dismissed chooser cannot accept or cancel a later choice for the same row", async t => {
  const apps = {
    appsForFile: t.mock.fn(async () => imageApps),
    openFileWith: t.mock.fn(async () => ({ kind: "noAnswer", app: imageApp })),
  };
  const browser = await openController(t, apps);
  await act(() => browser.current.listApps());
  const old = browser.current;
  await act(() => old.cancel());
  await act(() => browser.current.listApps());
  await act(() => old.openWith(imageApp.id));
  assert.equal(apps.openFileWith.mock.callCount(), 0);
  await act(() => browser.current.openWith(imageApp.id));
  await act(() => old.cancel());
  assert.equal(browser.current.state.kind, "noAnswer");
  assert.equal(browser.current.canOpen, false);
  assert.equal(apps.openFileWith.mock.callCount(), 1);
});

test("a temporary folder refusal keeps the row and offers no apps, copy or automatic retry", async t => {
  const refused = { kind: "refused", reason: "temporaryFolder" };
  const host = {
    OpenRequest: class {},
    appsForFiles: t.mock.fn(async () => [refused]),
    openFiles: t.mock.fn(async () => [refused]),
    copyWithoutReplacing: t.mock.fn(),
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  const browser = await openController(t, undefined, image, "Pictures");
  const expected = Buffer.from(join(dir, "Pictures", image.name));
  await act(() => browser.current.open());
  assert.deepEqual(browser.current.state, refused);
  await act(() => browser.current.listApps());
  assert.deepEqual(browser.current.state, refused);
  await act(() => browser.current.openWith(imageApp.id));
  await browser.select(image, "Pictures");
  assert.deepEqual(browser.current.state, refused);
  assert.equal(browser.current.canOpen, true);
  assert.deepEqual(host.openFiles.mock.calls.map(call => call.arguments.slice(0, 2)), [[[expected], undefined]]);
  assert.deepEqual(host.appsForFiles.mock.calls.map(call => call.arguments), [[[expected]]]);
  assert.equal(host.copyWithoutReplacing.mock.callCount(), 0);
  await browser.select({ ...image, name: "other.png" }, "Pictures");
  assert.equal(browser.current.state, undefined);
});

test("a single noDefault option still needs a choice, and a later temporary refusal names no app", async t => {
  const choice = { kind: "needsChoice", apps: [imageApp], fileKind: "image/png", reason: "noDefault" };
  const refused = { kind: "refused", reason: "temporaryFolder" };
  const host = {
    OpenRequest: class {},
    openFiles: t.mock.fn(async (_, id) => [id ? refused : choice]),
    copyWithoutReplacing: t.mock.fn(),
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  const browser = await openController(t);
  await act(() => browser.current.open());
  assert.deepEqual(browser.current.state, choice);
  assert.equal(browser.current.canOpen, false);
  await act(() => browser.current.open());
  assert.equal(host.openFiles.mock.callCount(), 1);
  const chooser = browser.current;
  await act(() => chooser.openWith(imageApp.id));
  await act(() => chooser.openWith(imageApp.id));
  await browser.select(image);
  assert.deepEqual(browser.current.state, refused);
  const expected = Buffer.from(join(dir, image.name));
  assert.deepEqual(host.openFiles.mock.calls.map(call => call.arguments.slice(0, 2)), [
    [[expected], undefined], [[expected], imageApp.id],
  ]);
  assert.equal(host.copyWithoutReplacing.mock.callCount(), 0);
});
