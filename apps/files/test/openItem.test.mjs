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
  stdin: {
    contents: `export { useOpenItem } from "./useOpenItem.ts";
      export { useOpenSelection } from "./useOpenSelection.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./windowState.ts";
      export { FilesWindowContext, useWindowState } from "./useWindowState.ts";
      export { useNavigation } from "./useNavigation.ts";
      export { FolderCacheContext, useFolder } from "./useFolder.ts";
      export { folderRows } from "./folderRows.ts";
      export { useOpenRow } from "./useOpenRow.ts";
      export * as kitApps from "@rouge-kit/apps";`,
    resolveDir: join(app, "src"),
  },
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
const {
  useOpenItem, useOpenSelection, kitApps, LiveDb, FilesWindows, FilesWindowContext,
  useWindowState, useNavigation, FolderCacheContext, useFolder, folderRows, useOpenRow,
} = await import(pathToFileURL(bundle).href);
const { MAX_FILES } = kitApps;

const imageApp = Object.freeze({ id: "sample.view", name: "View" });
const image = Object.freeze({ kind: "file", name: "sample.png" });
const imageApps = Object.freeze({ kind: "apps", apps: [imageApp], defaultId: imageApp.id, fileKind: "image/png" });

async function openController(t, apps = kitApps, selection = image, path = "") {
  const result = {};
  const useOpen = Array.isArray(selection) ? (home, path, entries) => {
    const visit = { path, selected: entries.map(row => row.name), direction: "ascending" };
    return useOpenSelection(home, visit, { entries }, entries);
  } : useOpenItem;
  const Read = ({ folder, entry }) => {
    result.current = useOpen(dir + "/", folder, entry, apps);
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
  assert.equal(apps.openFile.mock.calls[0].arguments[1].signal.aborted, false);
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
    saveDefaultApp: t.mock.fn(async () => ({ kind: "saved", didOthersChange: false })),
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
  await act(() => browser.current.setDefaultAndOpen(imageApp.id));
  assert.deepEqual(browser.current.state, choice);
  await act(() => browser.current.openWith(imageApp.id));
  assert.equal(browser.current.state.kind, "delivered");
  assert.equal(host.saveDefaultApp.mock.callCount(), 0);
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

const photos = count => Array.from({ length: count }, (_, i) => ({ kind: "file", name: (count - i) + ".png" }));
const delivered = { kind: "delivered", app: imageApp };
const canceled = { kind: "canceled" };

function chooserHost(t, onCancel = canceled) {
  const launch = Promise.withResolvers();
  const save = Promise.withResolvers();
  const calls = [];
  const host = {
    OpenRequest: class {
      giveUp() {
        calls.push(["cancel"]);
        return [onCancel];
      }
    },
    appsForFiles: async () => [{ ...imageApps, defaultFrom: "onlyApp" }],
    async openFiles(paths, id) {
      if (!id) return [{ kind: "needsChoice", fileKind: imageApps.fileKind, apps: [imageApp], reason: "savedAppUnavailable" }];
      calls.push(["open", paths, id]);
      return [await launch.promise];
    },
    saveDefaultApp(kind, id) {
      calls.push(["save", kind, id]);
      return save.promise;
    },
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  return { host, calls, launch, save };
}

for (const first of ["launch", "save"]) {
  for (const [opening, saved, expected = saved] of [
    [{ kind: "startFailed", app: imageApp }, { kind: "saved", didOthersChange: false }],
    [delivered, { kind: "saved", didOthersChange: true }],
    [delivered, { kind: "failed", didOthersChange: false }],
    [delivered, { kind: "failed", didOthersChange: true }],
    [delivered, { kind: "choicesUnreadable" }],
    [{ kind: "noAnswer", app: imageApp }, { kind: "timedOut" }, { kind: "unavailable", reason: "timedOut" }],
  ]) {
    const changed = saved.didOthersChange ? " with other choices changed" : "";
    test("Set Default and Open keeps " + opening.kind + " and " + saved.kind + changed + ", " + first + " first", async t => {
      const { calls, launch, save, host } = chooserHost(t);
      const raw = { kind: "file", name: "\0fe", label: "\\xFE" };
      const browser = await openController(t, undefined, raw, "Pictures/\0ff");
      if (first === "launch") await act(() => browser.current.listApps());
      else await act(() => browser.current.open());
      const chooser = browser.current;
      await act(() => chooser.setDefaultAndOpen("absent"));
      assert.deepEqual(calls, []);
      const bytes = Buffer.concat([Buffer.from(dir + "/Pictures/"), Buffer.of(255, 47, 254)]);
      const sent = [["open", [bytes], imageApp.id], ["save", imageApps.fileKind, imageApp.id]];
      let result;
      await act(() => {
        result = chooser.setDefaultAndOpen(imageApp.id);
        assert.deepEqual(calls, sent);
        void chooser.setDefaultAndOpen(imageApp.id);
        void chooser.openWith(imageApp.id);
      });
      const waiting = browser.current;
      await act(() => {
        if (first === "launch") launch.resolve(opening);
        else save.resolve(saved);
      });
      assert.deepEqual(browser.current.state, first === "launch" ? opening : { kind: "opening" });
      assert.deepEqual(browser.current.saveState.result, first === "save" ? expected : { kind: "saving" });
      assert.equal(browser.current.canOpen, false);
      await act(() => browser.current.open());
      await act(async () => {
        if (first === "launch") save.resolve(saved);
        else launch.resolve(opening);
        await result;
      });
      await act(() => waiting.cancel());
      assert.deepEqual(browser.current.state, opening);
      assert.deepEqual(browser.current.saveState, { fileKind: imageApps.fileKind, appId: imageApp.id, result: expected });
      if (opening.kind === "noAnswer") {
        assert.equal(browser.current.canOpen, false);
        await act(() => browser.current.open());
        assert.deepEqual(browser.current.state, opening);
        await act(() => browser.current.cancel());
      }
      // A new lookup may disagree with the last write, even after success.
      host.appsForFiles = async () => [{ ...imageApps, defaultFrom: "system" }];
      await act(() => browser.current.listApps());
      assert.equal(browser.current.state.defaultFrom, "system");
      assert.equal(browser.current.saveState, undefined);
      await act(() => chooser.setDefaultAndOpen(imageApp.id));
      assert.deepEqual(calls, sent);
    });
  }
}

test("Cancel keeps the independent write and Kit's answer about delivery", async t => {
  const saved = { kind: "saved", didOthersChange: true };
  for (const reply of [canceled, delivered, { kind: "noAnswer", app: imageApp }]) {
    const { calls, launch, save } = chooserHost(t, reply);
    const browser = await openController(t);
    await act(() => browser.current.listApps());
    let result;
    await act(() => { result = browser.current.setDefaultAndOpen(imageApp.id); });
    const waiting = browser.current;
    if (reply === canceled) await act(() => { save.resolve(saved); });
    await act(() => waiting.cancel());
    assert.deepEqual(browser.current.state, reply);
    await act(async () => {
      if (reply !== canceled) {
        browser.current.cancel();
        save.resolve(saved);
      }
      launch.resolve({ kind: "startFailed", app: imageApp });
      await result;
    });
    assert.deepEqual(browser.current.state, reply);
    assert.deepEqual(browser.current.saveState.result, saved);
    assert.deepEqual(calls.map(call => call[0]), ["open", "save", "cancel"]);
  }
});

test("a new selection retires either late answer without giving up the original handoff", async t => {
  const failed = { kind: "failed", didOthersChange: true };
  for (const first of ["launch", "save"]) {
    const { calls, launch, save } = chooserHost(t);
    const browser = await openController(t);
    await act(() => browser.current.listApps());
    const chooser = browser.current;
    let result;
    await act(() => {
      result = chooser.setDefaultAndOpen(imageApp.id);
      if (first === "launch") launch.resolve(delivered);
      else save.resolve(failed);
    });
    const old = browser.current;
    await browser.select({ ...image, name: "new.png" });
    assert.equal(browser.current.saveState, undefined);
    await act(() => browser.current.listApps());
    const current = browser.current.state;
    await act(async () => {
      old.cancel();
      await chooser.setDefaultAndOpen(imageApp.id);
      if (first === "launch") save.resolve(failed);
      else launch.resolve(delivered);
      await result;
    });
    assert.equal(browser.current.state, current);
    assert.equal(browser.current.saveState, undefined);
    assert.deepEqual(calls, [["open", [Buffer.from(join(dir, image.name))], imageApp.id], ["save", imageApps.fileKind, imageApp.id]]);
  }
});

test("a synchronous throw or a rejected promise leaves the other answer intact", async t => {
  for (const late of [false, true]) {
    for (const operation of ["openFileWith", "saveDefaultApp"]) {
      const error = new Error("interrupted");
      const pending = Promise.withResolvers();
      const apps = {
        appsForFile: async () => imageApps,
        openFileWith: async () => delivered,
        saveDefaultApp: async () => ({ kind: "saved", didOthersChange: false }),
        [operation]: () => {
          if (late) return pending.promise;
          throw error;
        },
      };
      const browser = await openController(t, apps);
      await act(() => browser.current.listApps());
      let result;
      await act(async () => { result = browser.current.setDefaultAndOpen(imageApp.id); });
      await act(async () => {
        if (late) pending.reject(error);
        await result;
      });
      assert.deepEqual(browser.current.state, operation === "openFileWith" ? { kind: "unavailable" } : delivered);
      assert.equal(browser.current.saveState.result.kind, operation === "saveDefaultApp" ? "unknown" : "saved");
    }
  }
});

function selectionHost(t, send, giveUp) {
  const host = {
    OpenRequest: class {
      constructor(count) { this.count = count; }
      giveUp() {
        this.gaveUp = true;
        return giveUp(this.count);
      }
    },
    openFiles: t.mock.fn(send),
  };
  globalThis.__kitHost = host;
  t.after(() => { globalThis.__kitHost = {}; });
  return host.openFiles.mock;
}

test("one press delivers sixteen distinct photos in selection order, preserving nested byte names", async t => {
  const raw = { kind: "file", name: "\0fe", label: "\\xFE" };
  const literal = { kind: "file", name: raw.label };
  const items = [raw, literal, ...photos(14)];
  const sent = selectionHost(t, async paths => paths.map(() => delivered));
  const selected = Object.freeze([...items.slice(0, 4), { ...raw }, ...items.slice(4)]);
  const browser = await openController(t, undefined, selected, "Pictures/\0ff");
  const press = browser.current;
  await act(async () => {
    const first = press.open();
    assert.equal(sent.callCount(), 1);
    await Promise.all([first, press.open()]);
  });
  const [paths, appId, request] = sent.calls[0].arguments;
  assert.equal(appId, undefined);
  assert.equal(request.count, 16);
  const prefix = Buffer.concat([Buffer.from(dir + "/Pictures/"), Buffer.of(255, 47)]);
  assert.deepEqual(paths, items.map(item => Buffer.concat([prefix, item === raw ? Buffer.of(254) : Buffer.from(item.name)])));
  const { answers } = browser.current.state;
  assert.equal(answers.length, items.length);
  answers.forEach(({ item, result }, i) => {
    assert.equal(item, items[i]);
    assert.deepEqual(result, delivered);
  });
  await act(() => press.open());
  assert.equal(sent.callCount(), 1);
});

test("the document limit applies before sending, without splitting or opening a folder", async t => {
  const sent = selectionHost(t, async paths => paths.map(() => delivered));
  const items = photos(MAX_FILES);
  const browser = await openController(t, undefined, [...items, items[0]]);
  await act(() => browser.current.open());
  assert.equal(sent.calls[0].arguments[0].length, MAX_FILES);
  await browser.select([...items, image]);
  assert.equal(browser.current.state.kind, "tooMany");
  assert.equal(browser.current.canOpen, false);
  await act(() => browser.current.open());
  for (const rows of [[], [image], [image, image], [...items, { kind: "directory", name: "Work" }]]) {
    await browser.select(rows);
    assert.equal(browser.current.canOpen, false);
    await act(() => browser.current.open());
  }
  await assert.rejects(openController(t, undefined, [image, { kind: "file", name: "\0ff2f" }]), TypeError);
  await assert.rejects(openController(t, undefined, items, "A/../B"), TypeError);
  assert.equal(sent.callCount(), 1);
});

test("a per-app start limit leaves other apps' answers and a missing default on the right rows", async t => {
  const items = photos(19);
  const choice = { kind: "needsChoice", fileKind: "image/png", apps: [imageApp], reason: "savedAppUnavailable" };
  const refused = { kind: "refused", reason: "tooMany" };
  const replies = [refused, delivered, choice, ...Array(16).fill(refused)];
  const sent = selectionHost(t, async () => replies);
  const browser = await openController(t, undefined, items);
  await act(() => browser.current.open());
  await browser.select([...items]);
  assert.deepEqual(browser.current.state.answers, items.map((item, i) => ({ item, result: replies[i] })));
  assert.equal(sent.callCount(), 1);
});

test("cancel preserves known answers, never resends an uncertain delivery and ignores stale cancel", async t => {
  const late = Promise.withResolvers();
  const items = photos(3);
  let replies = items.map(() => canceled);
  const sent = selectionHost(t, () => late.promise, () => replies);
  const browser = await openController(t, undefined, items);
  const press = browser.current;
  await act(async () => {
    const opening = press.open();
    press.cancel();
    await opening;
  });
  assert.deepEqual(browser.current.state.answers.map(answer => answer.result), replies);
  let opening;
  await act(() => { opening = browser.current.open(); });
  await browser.select([...items]);
  await act(() => press.cancel());
  assert.equal(browser.current.state.kind, "opening");
  replies = [delivered, { kind: "noAnswer", app: imageApp }, canceled];
  await act(async () => {
    browser.current.cancel();
    await opening;
    late.resolve(items.map(() => delivered));
  });
  assert.deepEqual(browser.current.state.answers.map(answer => answer.result), replies);
  assert.equal(browser.current.canOpen, false);
  await act(() => browser.current.open());
  assert.equal(sent.callCount(), 2);
});

for (const action of ["Open", "Open With", "Open selection"]) {
  const file = { kind: "file", name: "\0fe", label: "\\xFE" };
  const literal = { kind: "file", name: file.label };
  const group = action === "Open selection";
  const rows = group ? [file, literal] : file;
  const folder = "Pictures/\0ff";
  for (const [change, next, path] of [
    ["another selection", group ? [literal, file] : literal, folder],
    ["navigation", rows, "Work"],
    ["row replacement", group ? [{ ...file }, literal] : { ...file }, folder],
    ["a fresh listing", group ? [{ ...file }, { ...literal }] : { ...file }, folder],
  ]) {
    test(action + " reaches a slow viewer despite " + change, async t => {
      const first = Promise.withResolvers();
      const second = Promise.withResolvers();
      const starts = [first, second];
      const received = [];
      const sent = selectionHost(t, async (paths, appId, request) => {
        await starts.shift().promise;
        if (request.gaveUp) return paths.map(() => canceled);
        received.push({ paths, appId });
        return paths.map(() => delivered);
      }, count => Array(count).fill(canceled));
      globalThis.__kitHost.appsForFiles = async () => [imageApps];
      const browser = await openController(t, undefined, rows, folder);
      if (action === "Open With") await act(() => browser.current.listApps());
      const press = browser.current;
      let opening;
      await act(() => { opening = action === "Open With" ? press.openWith(imageApp.id) : press.open(); });
      const waiting = browser.current;
      if (change === "a fresh listing") await browser.select(group ? [] : undefined, folder);
      await browser.select(next, path);
      assert.equal(browser.current.state, undefined);
      await browser.select(rows, folder);
      await act(() => press.open());
      if (action === "Open With") await act(() => press.openWith(imageApp.id));
      assert.equal(browser.current.state, undefined);
      assert.equal(sent.callCount(), 1);

      // A new press after returning is independent of the viewer still starting.
      let newer;
      await act(() => { newer = browser.current.open(); });
      await act(() => { waiting.cancel(); press.cancel(); });
      assert.equal(browser.current.state.kind, "opening");
      await act(async () => {
        first.resolve();
        await opening;
      });
      assert.equal(browser.current.state.kind, "opening");
      assert.equal(received.length, 1);
      await act(async () => {
        second.resolve();
        await newer;
      });
      const prefix = Buffer.concat([Buffer.from(dir + "/Pictures/"), Buffer.of(255, 47)]);
      const paths = [Buffer.concat([prefix, Buffer.of(254)])];
      if (group) paths.push(Buffer.concat([prefix, Buffer.from(literal.name)]));
      assert.deepEqual(received, [
        { paths, appId: action === "Open With" ? imageApp.id : undefined },
        { paths, appId: undefined },
      ]);
      assert.equal(sent.callCount(), 2);
      assert.equal(browser.current.state.kind, group ? "answers" : "delivered");
    });
  }
}

test("a broken or incomplete reply cannot be attached to the wrong document or retried", async t => {
  const sent = selectionHost(t, async () => [delivered]);
  sent.mockImplementationOnce(async () => { throw new Error("interrupted"); });
  const browser = await openController(t, undefined, photos(2));
  for (const folder of ["", "Work"]) {
    await browser.select(photos(2), folder);
    await act(() => browser.current.open());
    assert.equal(browser.current.state.kind, "unavailable");
    await act(() => browser.current.open());
  }
  assert.equal(sent.callCount(), 2);
});

const bytes = { kind: "file", name: "\0fe", label: "\\xFE" };
const literal = { kind: "file", name: "\\xFE" };
const child = { kind: "directory", name: "\0fd", label: "Folder" };
const folder = "Pictures/\0ff";
const bytePath = Buffer.concat([Buffer.from("/sample/Pictures/"), Buffer.from([255, 47, 254])]);
const literalPath = Buffer.concat([Buffer.from("/sample/Pictures/"), Buffer.from([255, 47]), Buffer.from(literal.name)]);

async function rowBrowser(t) {
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  view.update({ path: folder, selected: [literal.name] });
  let snapshot = { entries: [literal, bytes, child, image] };
  const listeners = new Set();
  const cache = {
    get: (path, held) => path === folder && (held || !browser.refreshing) ? snapshot : undefined,
    subscribe(path, notify) {
      listeners.add(notify);
      return () => listeners.delete(notify);
    },
  };
  const sent = [];
  const writes = [];
  const taken = [];
  const lookups = [];
  globalThis.__kitHost = {
    async appsForFiles(paths) {
      lookups.push(paths);
      return [{ ...imageApps, defaultFrom: "onlyApp" }];
    },
    takePress() {
      taken.push(browser.press);
      return browser.press;
    },
    OpenRequest: class {
      press(value) {
        assert.equal(this.kept, undefined);
        this.kept = value;
      }
      giveUp() {
        this.gaveUp = true;
        return [canceled];
      }
    },
    openFiles(paths, id, request) {
      const answer = Promise.withResolvers();
      sent.push({ paths, id, request, answer, atCall: browser.press });
      return answer.promise;
    },
    saveDefaultApp(kind, id) {
      const answer = Promise.withResolvers();
      writes.push({ kind, id, answer });
      return answer.promise;
    },
  };
  let tree;
  const browser = {
    press: {}, taken, sent,
    writes, lookups,
    view, db,
    replace(next) {
      snapshot = next;
      for (const notify of listeners) notify();
    },
    close() { tree?.unmount(); tree = undefined; },
    render(window) {
      const child = createElement(FilesWindowContext.Provider, { value: window },
        createElement(FolderCacheContext.Provider, { value: cache }, createElement(Read)));
      if (tree) tree.update(child);
      else tree = create(child);
    },
  };
  function Read() {
    const window = useWindowState();
    const { path, direction, selected } = window.state;
    const { go, search } = useNavigation(window);
    const { snapshot } = useFolder(path);
    const { byName } = folderRows(snapshot, direction, search);
    browser.current = useOpenRow("/sample", window, snapshot, byName, go, kitApps);
    const items = selected.map(name => byName.get(name)).filter(Boolean);
    browser.group = useOpenSelection("/sample", window.state, snapshot, items);
    return undefined;
  }
  t.after(async () => {
    await act(browser.close);
    view.finish("quit");
    db.raw.close();
    globalThis.__kitHost = {};
  });
  await act(() => browser.render(view));
  return browser;
}

test("closing retires document callbacks before the browser unmounts or reads its deleted row", async t => {
  const b = await rowBrowser(t);
  const { invoke, opening } = b.current;
  b.view.finish("closed");
  invoke([literal.name]);
  await opening.listApps();
  await opening.open();
  assert.deepEqual([b.taken, b.lookups, b.sent], [[], [], []]);
});

test("a failed window deletion cannot leave a live viewer choice", async t => {
  const b = await rowBrowser(t);
  await act(() => b.current.opening.listApps());
  const choice = b.current.opening;
  assert.equal(choice.state.kind, "apps");
  b.db.raw.exec("CREATE TRIGGER refuse BEFORE DELETE ON open_windows BEGIN SELECT RAISE(ABORT, 'refused'); END");
  assert.throws(() => b.view.finish("closed"), /refused/);
  void choice.setDefaultAndOpen(imageApp.id);
  void choice.openWith(imageApp.id);
  assert.deepEqual(b.lookups, [[literalPath]]);
  assert.deepEqual([b.sent, b.writes], [[], []]);
});

test("a closed browser cannot submit an already selected group", async t => {
  const b = await rowBrowser(t);
  await act(() => b.view.update({ selected: [bytes.name, literal.name] }));
  assert.equal(b.group.canOpen, true);
  b.view.finish("closed");
  void b.group.open();
  assert.deepEqual(b.sent, []);
});

for (const group of [false, true]) {
  test(`closing retires Cancel and late replies for ${group ? "a group" : "one file"} at the same paths`, async t => {
    const b = await rowBrowser(t);
    const selected = group ? [bytes.name, literal.name] : [literal.name];
    if (group) await act(() => b.view.update({ selected }));
    const current = () => group ? b.group : b.current.opening;
    const paths = group ? [bytePath, literalPath] : [literalPath];
    await act(() => { void current().open(); });
    const old = current();
    b.view.finish("closed");
    old.cancel();
    assert.equal(b.sent[0].request.gaveUp, undefined);
    const next = new FilesWindows(b.db).open();
    next.update({ path: folder, selected });
    await act(() => b.render(next));
    assert.equal(current().state, undefined);
    await act(() => { void current().open(); });
    await act(() => {
      old.cancel();
      b.sent[0].answer.resolve(paths.map(() => delivered));
    });
    assert.equal(current().state.kind, "opening");
    assert.deepEqual(b.sent.map(job => job.paths), [paths, paths]);
    assert.equal(b.sent[1].request.gaveUp, undefined);
    await act(() => b.sent[1].answer.resolve(paths.map(() => delivered)));
    assert.equal(current().state.kind, group ? "answers" : "delivered");
    next.finish("quit");
  });
}

test("Open selects and invokes an exact byte name in one turn and does not repeat a slow handoff", async t => {
  const b = await rowBrowser(t);
  const old = b.current;
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    old.invoke([bytes.name]);
    old.invoke([bytes.name]);
  });
  await act(() => b.current.invoke([bytes.name]));
  assert.deepEqual(b.sent.map(job => job.paths), [[bytePath]]);
  assert.equal(b.current.opening.state.kind, "opening");
  await act(() => b.view.update({ path: "Elsewhere" }));
  await act(() => b.sent[0].answer.resolve([{ kind: "fileMissing" }]));
  assert.equal(b.current.opening.state, undefined);
  assert.equal(b.sent.length, 1);
  assert.deepEqual(b.writes, []);
});

for (const first of ["launch", "save"]) {
  test("a new row opens once during Set Default and Open, " + first + " first", async t => {
    const b = await rowBrowser(t);
    await act(() => b.current.invoke([literal.name]));
    const choice = { kind: "needsChoice", fileKind: "image/png", reason: "noDefault", apps: [imageApp] };
    await act(() => b.sent[0].answer.resolve([choice]));
    const chooser = b.current.opening;
    let result;
    await act(() => {
      result = chooser.setDefaultAndOpen(imageApp.id);
      void chooser.setDefaultAndOpen(imageApp.id);
    });
    const launch = () => b.sent[1].answer.resolve([{ kind: "noAnswer", app: imageApp }]);
    const saved = { kind: "saved", didOthersChange: true };
    const save = () => b.writes[0].answer.resolve(saved);
    await act(first === "launch" ? launch : save);
    const old = b.current.opening;
    assert.equal(old.state.kind, first === "launch" ? "noAnswer" : "opening");
    assert.deepEqual(old.saveState.result, first === "save" ? saved : { kind: "saving" });
    await act(() => {
      b.view.update({ selected: [bytes.name] });
      b.current.invoke([bytes.name]);
    });
    assert.equal(b.sent.length, 3);
    assert.equal(b.current.opening.state.kind, "opening");
    assert.equal(b.current.opening.saveState, undefined);
    await act(async () => {
      old.cancel();
      void chooser.setDefaultAndOpen(imageApp.id);
      b.current.invoke([bytes.name]);
      if (first === "launch") save();
      else launch();
      await result;
    });
    assert.equal(b.current.opening.state.kind, "opening");
    assert.equal(b.current.opening.saveState, undefined);
    await act(() => b.current.opening.cancel());
    await act(() => b.sent[2].answer.resolve([delivered]));
    assert.deepEqual(b.current.opening.state, canceled);
    assert.equal(b.current.opening.saveState, undefined);
    assert.deepEqual(b.sent.map(job => [job.paths, job.id, !!job.request.gaveUp]), [
      [[literalPath], undefined, false],
      [[literalPath], imageApp.id, false],
      [[bytePath], undefined, true],
    ]);
    assert.deepEqual(b.writes.map(write => [write.kind, write.id]), [[choice.fileKind, imageApp.id]]);
  });
}

test("the previous file's answer cannot block the newly invoked row", async t => {
  const b = await rowBrowser(t);
  await act(() => b.current.invoke([literal.name]));
  await act(() => b.sent[0].answer.resolve([{ kind: "fileMissing" }]));
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    b.current.invoke([bytes.name]);
  });
  assert.deepEqual(b.sent.map(job => job.paths), [[literalPath], [bytePath]]);
});

test("an obsolete view cannot resurrect a selected row", async t => {
  const b = await rowBrowser(t);
  const old = b.current;
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    old.invoke([bytes.name]);
    b.replace({ entries: [literal, { ...bytes }] });
  });
  await act(() => old.invoke([bytes.name]));
  assert.equal(b.sent.length, 0);
});

for (const [reason, retire] of [
  ["navigation", b => b.view.update({ path: "Elsewhere" })],
  ["deselection", b => b.view.update({ selected: [] })],
  ["change and return", b => { b.view.update({ selected: [] }); b.view.update({ selected: [bytes.name] }); }],
  ["unmount", b => b.close()],
  ["Quit before unmount", b => b.view.finish("quit")],
]) {
  test(`Open before a commit drops its request on ${reason}`, async t => {
    const b = await rowBrowser(t);
    await act(() => {
      b.view.update({ selected: [bytes.name] });
      b.current.invoke([bytes.name]);
      retire(b);
    });
    assert.equal(b.sent.length, 0);
  });
}

test("only the latest invoked row survives rapid changes, and a folder goes through navigation", async t => {
  const b = await rowBrowser(t);
  await act(() => {
    for (const item of [image, literal, bytes]) {
      b.view.update({ selected: [item.name] });
      b.current.invoke([item.name]);
    }
  });
  assert.deepEqual(b.sent.map(job => job.paths), [[bytePath]]);
  await act(() => {
    b.view.update({ selected: [child.name] });
    b.current.invoke([child.name]);
  });
  assert.equal(b.view.get().path, folder + "/" + child.name);
  assert.equal(b.sent.length, 1);
  assert.equal(b.taken.length, 3);
});

test("only the explicit group command submits a multiple selection in T921 order", async t => {
  const b = await rowBrowser(t);
  const selected = [literal.name, bytes.name];
  await act(() => {
    b.view.update({ selected });
    b.current.invoke(selected);
    b.current.invoke([bytes.name]);
  });
  assert.equal(b.sent.length, 0);
  await act(() => { void b.group.open(); void b.group.open(); });
  assert.deepEqual(b.sent.map(job => job.paths), [[literalPath, bytePath]]);
  assert.deepEqual(b.taken, []);
  assert.equal(b.sent[0].request.kept, undefined);
});

test("group Open uses the refreshed listing and keeps a pending reply across an unrelated change", async t => {
  const b = await rowBrowser(t);
  await act(() => b.view.update({ selected: [bytes.name, literal.name] }));
  const old = b.group;
  b.refreshing = true;
  await act(() => { void old.open(); });
  assert.equal(b.sent.length, 0);
  b.refreshing = false;
  await act(() => b.replace({ entries: [literal, bytes] }));
  await act(() => { void old.open(); });
  assert.equal(b.sent.length, 0);
  await act(() => { void b.group.open(); void b.group.open(); });
  await act(() => b.replace({ entries: [literal, bytes, image] }));
  assert.equal(b.group.state.kind, "opening");
  await act(() => b.sent[0].answer.resolve([delivered, { kind: "noAnswer", app: imageApp }]));
  assert.equal(b.group.state.kind, "answers");
  assert.equal(b.group.canOpen, false);
  await act(() => { void b.group.open(); });
  assert.deepEqual(b.sent.map(job => job.paths), [[bytePath, literalPath]]);
  assert.equal(b.sent[0].request.gaveUp, undefined);
});

test("group Open retires late answers after replacement without withdrawing the request", async t => {
  const b = await rowBrowser(t);
  await act(() => b.view.update({ selected: [literal.name, bytes.name] }));
  await act(() => { void b.group.open(); });
  await act(() => b.replace({ entries: [{ ...literal }, { ...bytes }] }));
  await act(() => b.sent[0].answer.resolve([delivered, delivered]));
  assert.equal(b.group.state, undefined);
  assert.equal(b.sent[0].request.gaveUp, undefined);
  await act(() => { void b.group.open(); });
  assert.deepEqual(b.sent.map(job => job.paths), [[literalPath, bytePath], [literalPath, bytePath]]);
});

test("a fresh listing can reuse the same row object for a different file with the same name", async t => {
  const b = await rowBrowser(t);
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    b.current.invoke([bytes.name]);
    b.replace({ entries: [literal, bytes, child, image] });
  });
  assert.equal(b.sent.length, 0);
});

test("an earlier delayed reply cannot launch or replace a newer chooser", async t => {
  const b = await rowBrowser(t);
  await act(() => b.current.invoke([literal.name]));
  const old = b.current;
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    b.current.invoke([bytes.name]);
  });
  const answer = { kind: "needsChoice", fileKind: "image/png", reason: "noDefault", apps: [imageApp] };
  assert.equal(b.sent.length, 2);
  await act(() => b.sent[1].answer.resolve([answer]));
  await act(() => b.sent[0].answer.resolve([{ kind: "fileMissing" }]));
  await act(() => old.invoke([literal.name]));
  await act(() => b.current.invoke([bytes.name]));
  assert.equal(b.current.opening.state.kind, "needsChoice");
  assert.deepEqual(b.sent.map(job => job.paths), [[literalPath], [bytePath]]);
  await act(() => { void b.current.opening.openWith(imageApp.id); void b.current.opening.openWith(imageApp.id); });
  assert.deepEqual(b.sent.slice(2).map(job => [job.paths, job.id]), [[[bytePath], imageApp.id]]);
});

test("a refresh can invalidate a held listing before its replacement renders", async t => {
  const b = await rowBrowser(t);
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    b.current.invoke([bytes.name]);
    b.refreshing = true;
  });
  assert.equal(b.sent.length, 0);
});

test("an invocation while busy cannot repeat the handoff if the reply reaches the same commit", async t => {
  const b = await rowBrowser(t);
  await act(() => b.current.invoke([literal.name]));
  await act(async () => {
    b.current.invoke([literal.name]);
    b.sent[0].answer.resolve([{ kind: "delivered", app: imageApp }]);
    await new Promise(resolve => setImmediate(resolve));
  });
  assert.deepEqual(b.sent.map(job => job.paths), [[literalPath]]);
});

test("Open keeps the file press across layout, then the viewer choice uses its own press", async t => {
  const b = await rowBrowser(t);
  const first = b.press;
  await act(() => {
    b.view.update({ selected: [bytes.name] });
    b.current.invoke([bytes.name]);
    assert.equal(b.sent.length, 0);
    b.press = {};
    b.current.invoke([bytes.name]);
  });
  assert.equal(b.taken.length, 1);
  assert.equal(b.sent.length, 1);
  assert.equal(b.sent[0].request.kept, first);
  assert.equal(b.sent[0].atCall, b.press);
  assert.deepEqual(b.sent[0].paths, [bytePath]);
  const choice = { kind: "needsChoice", fileKind: "image/png", reason: "noDefault", apps: [imageApp] };
  await act(() => b.sent[0].answer.resolve([choice]));
  b.press = {};
  await act(() => {
    void b.current.opening.openWith(imageApp.id);
    assert.equal(b.sent.length, 2);
    assert.equal(b.sent[1].id, imageApp.id);
    assert.equal(b.sent[1].atCall, b.press);
    assert.equal(b.sent[1].request.kept, undefined);
  });
  assert.equal(b.taken.length, 1);
});

for (const [change, invalidate] of [
  ["selection", b => b.view.update({ selected: [bytes.name] })],
  ["listing with the very same rows", b => b.replace({ entries: [literal, bytes, child, image] })],
  ["held refresh", b => { b.refreshing = true; }],
]) {
  test("group Open refuses a changed " + change + " before render", async t => {
    const b = await rowBrowser(t);
    await act(() => b.view.update({ selected: [literal.name, bytes.name] }));
    const old = b.group;
    assert.equal(old.canOpen, true);
    await act(() => {
      invalidate(b);
      void old.open();
    });
    assert.deepEqual(b.sent, []);
    assert.equal(b.group.state, undefined);
  });

  test("an old viewer choice cannot launch or write before render after a changed " + change, async t => {
    const b = await rowBrowser(t);
    await act(() => {
      void b.current.opening.open();
      assert.equal(b.sent.length, 1);
      assert.equal(b.sent[0].request.kept, undefined);
    });
    const choice = { kind: "needsChoice", fileKind: "image/png", reason: "noDefault", apps: [imageApp] };
    await act(() => b.sent[0].answer.resolve([choice]));
    const old = b.current.opening;
    await act(() => {
      invalidate(b);
      void old.setDefaultAndOpen(imageApp.id);
      void old.openWith(imageApp.id);
    });
    await act(() => { void b.current.opening.openWith(imageApp.id); });
    assert.equal(b.sent.length, 1);
    assert.deepEqual(b.writes, []);
    assert.deepEqual(b.taken, []);
  });
}
