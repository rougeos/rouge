import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { appsService } from "@rouge-kit/system";
import { unreadableImage } from "@rouge-kit/system/testing";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-apps-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "apps.mjs");
await build({
  stdin: {
    contents: `export { useInstalledApps } from "./src/useInstalledApps.ts";
      export { removalJobs } from "./src/removalJobs.ts";
      export { removalSession } from "./src/appRemoval.ts";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { apps, current } from "@rouge-kit/system";`,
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
const { apps, current, useInstalledApps, removalSession, removalJobs, FilesWindows, FilesWindowContext, LiveDb } = await import(pathToFileURL(bundle).href);
const alpha = ["org.example.Alpha", "Maps", 1, 0, "maps.png", "one"];
const beta = ["org.example.Beta", "Maps", 1];
const image = ["org.example.System", "System", 3];
const alias = ["maps-window", "Maps", 0];
const hidden = ["org.example.Hidden", "Hidden", 5];

// Keep Kit's reader, subscriptions, request and result handling. Replace
// the source of the lines and the native host before mounting any reader.
async function browser(t, removal, owner) {
  const source = apps.names;
  let publish, unavailable;
  t.mock.property(apps, "names", {
    family: source.family, name: source.name,
    observe(read, none) {
      publish = (rows, isWhole = true) => read(source.read({ apps: rows, iconFolders: ["/generated"], isWhole }, 0));
      unavailable = none;
      return () => {};
    },
  });
  const calls = [];
  globalThis.__kitHost = {
    OpenRequest: class {
      giveUp() {
        this.aborted = true;
        return [this.onAbort];
      }
    },
    startApp(id, request) {
      const { promise, resolve, reject } = Promise.withResolvers();
      calls.push({ id, request, answer: result => resolve([result]), reject });
      return promise;
    },
  };
  async function mount(binding = removal, window) {
    let current, view;
    function Read() {
      current = useInstalledApps(binding);
      return null;
    }
    const tree = () => createElement(FilesWindowContext.Provider, { value: window }, createElement(Read));
    await act(() => { view = create(tree()); });
    const close = () => act(() => { view?.unmount(); view = undefined; });
    t.after(close);
    return {
      get current() { return current; },
      calls, close, mount,
      reopen: next => act(() => { window = next; view.update(tree()); }),
      list: (...rows) => act(() => publish(rows)),
      partial: (...rows) => act(() => publish(rows, false)),
      publish,
      unavailable: () => act(() => unavailable()),
      replace: next => act(() => { binding = next; view.update(tree()); }),
      start: index => act(() => { void current.start(current.rows.value[index]); }),
    };
  }
  return mount(removal, owner);
}

test("image first, aliases, unlisted entries, namesakes and changed icons use the canonical id", async t => {
  const b = await browser(t);
  assert.equal(b.current.rows.kind, "unknown");
  await b.partial(image);
  assert.equal(current(apps.names).value.isWhole, false);
  assert.equal(b.current.rows.value[0].isSystemApp, true);
  await b.list(alpha, beta, image, alias, hidden);
  assert.equal(current(apps.names).value.isWhole, true);
  const rows = b.current.rows.value;
  assert.equal(b.current.select(rows[0]), undefined);
  assert.deepEqual(rows.map(row => row.id), [alpha[0], beta[0], image[0]]);
  assert.equal(rows[0].name, rows[1].name);
  assert.deepEqual(rows[0].icon, { folder: "/generated", file: "maps.png", stamp: "one" });
  assert.equal(rows[1].icon, undefined);
  await b.list(beta, [alpha[0], "Atlas", 1, 0, "maps.png", "two"]);
  const selected = b.current.rows.value.find(row => row.id === rows[0].id);
  assert.equal(selected.name, "Atlas");
  assert.equal(selected.icon.stamp, "two");
  await b.current.start(rows[0]);
  await b.current.start({ ...selected, id: alias[0] });
  assert.equal(b.calls.length, 0);
  await b.unavailable();
  assert.equal(b.current.rows.kind, "noService");
  await b.list();
  assert.deepEqual(b.current.rows, { kind: "value", value: [] });
});

test("the original press sends once and keeps each Kit answer, including uncertain delivery", async t => {
  const b = await browser(t);
  await b.list(alpha, beta);
  const app = { id: beta[0], name: beta[1] };
  for (const result of [
    { kind: "activated", app }, { kind: "started", app }, { kind: "refused", reason: "byApp", app },
    { kind: "refused", reason: "sandboxed" }, { kind: "appMissing" }, { kind: "startFailed", app }, { kind: "noAnswer", app },
  ]) {
    const before = b.calls.length;
    const { rows, start } = b.current;
    await act(() => {
      void start(rows.value[1]);
      void start(rows.value[1]);
      assert.equal(b.calls.length, before + 1);
      assert.equal(b.calls.at(-1).id, app.id);
    });
    await b.start(1);
    assert.equal(b.current.launch.result.kind, "starting");
    await act(() => b.calls.at(-1).answer(result));
    assert.deepEqual(b.current.launch, { id: app.id, result });
    await start(rows.value[1]);
    assert.equal(b.calls.length, before + 1);
  }
  await b.list([beta[0], "New name", 1]);
  assert.equal(b.current.launch.result.kind, "noAnswer");
  await b.unavailable();
  assert.equal(b.current.launch, undefined);
  await b.list(beta);
  assert.equal(b.calls.length, 7);
});

test("a newer launch retires both the older cancel action and its late reply", async t => {
  const b = await browser(t);
  await b.list(alpha, image);
  await b.start(0);
  const old = b.current.launch.result;
  await b.start(1);
  const [first, second] = b.calls;
  assert.equal(second.id, image[0]);
  old.cancel();
  assert.ok(!first.request.aborted && !second.request.aborted);
  const app = { id: image[0], name: image[1] };
  second.request.onAbort = { kind: "noAnswer", app };
  await act(() => b.current.launch.result.cancel());
  assert.equal(second.request.aborted, true);
  await act(() => {
    first.answer({ kind: "started", app: { id: alpha[0], name: alpha[1] } });
    second.answer({ kind: "activated", app });
  });
  assert.deepEqual(b.current.launch, { id: image[0], result: { kind: "noAnswer", app } });
  assert.equal(b.calls.length, 2);
});

test("cancellation before delivery, failed host and a disappearing app never retry", async t => {
  const b = await browser(t);
  await b.list(alpha);
  await b.start(0);
  b.calls[0].request.onAbort = { kind: "canceled" };
  await act(() => b.current.launch.result.cancel());
  assert.deepEqual(b.current.launch.result, { kind: "canceled" });
  await b.start(0);
  await act(() => b.calls[1].reject(Error("host gone")));
  assert.deepEqual(b.current.launch.result, { kind: "unavailable" });
  const old = b.current;
  await b.start(0);
  await b.list();
  assert.equal(b.current.launch, undefined);
  await b.list(alpha);
  await old.start(old.rows.value[0]);
  await b.current.start(old.rows.value[0]);
  await act(() => b.calls[2].answer({ kind: "appMissing" }));
  assert.equal(b.current.launch, undefined);
  const last = b.current;
  await b.close();
  await last.start(last.rows.value[0]);
  assert.equal(b.calls.length, 3);
});

test("the same id can leave and return before the next render", async t => {
  const b = await browser(t);
  await b.list(alpha);
  const old = b.current;
  await act(() => {
    b.publish([]);
    void old.start(old.rows.value[0]);
    b.publish([alpha]);
  });
  await old.start(old.rows.value[0]);
  assert.equal(b.calls.length, 0);
  await b.start(0);
  await act(() => {
    b.publish([]);
    b.publish([alpha]);
    void old.start(old.rows.value[0]);
  });
  await act(() => b.calls[0].answer({ kind: "appMissing" }));
  assert.equal(b.calls.length, 1);
  assert.equal(b.current.launch, undefined);
});

const record = { ...unreadableImage.List.apps[0], id: alpha[0], installation: "first", others: [] };
const account = (...apps) => ({
  kind: "done", value: appsService.list.read({ apps, sources: [], image_apps: "known", open_mark: "one" }),
});

function inventory(receive = async () => "refused") {
  const reads = [];
  const sends = [];
  const removal = removalSession(
    "keepOrDelete",
    signal => {
      const pending = Promise.withResolvers();
      reads.push({ ...pending, signal });
      return pending.promise;
    },
    (target, choice) => {
      sends.push({ target, choice });
      return receive(target, choice);
    },
  );
  function answer(request, result = account(record)) {
    const pending = request();
    reads.at(-1).resolve(result);
    return pending;
  }
  return { removal, reads, sends, answer };
}

for (const reason of ["closed", "quit", "ended", "delete refused"]) {
  test(`T1345 retained actions before unmount cannot act after finish, ${reason}`, async t => {
    const db = await LiveDb.open(":memory:");
    t.after(() => db.raw.close());
    const windows = new FilesWindows(db);
    const first = windows.open();
    const second = windows.open();
    const { removal, reads, sends, answer } = inventory();
    const a = await browser(t, removal, first);
    const b = await a.mount(removal, second);
    await a.list(alpha, beta);
    const row = a.current.rows.value[0];
    const request = a.current.select(row);
    const question = await answer(request);
    const pending = request();
    const held = reads.at(-1);
    await a.start(0);
    const old = a.current;
    const call = a.calls[0];
    call.request.onAbort = { kind: "canceled" };
    if (reason === "delete refused") {
      db.raw.exec("CREATE TRIGGER keep_row BEFORE DELETE ON open_windows BEGIN SELECT RAISE(ABORT, 'held'); END;");
      assert.throws(() => first.finish("closed"), /held/);
    } else first.finish(reason);
    assert.equal(first.isOpen, false);
    assert.equal(windows.keys().includes(first.key), reason !== "closed");

    // Invoke retained callbacks directly, before React has removed the view.
    assert.equal(question.isOpen, false);
    assert.equal(await question.confirm("keep"), "closed");
    assert.equal(await question.confirm("delete"), "closed");
    assert.ok(held.signal.aborted);
    // The recipient can still deliver an answer despite cancellation.
    held.resolve(account(record));
    assert.equal(await pending, undefined);
    assert.equal(await request(), undefined);
    assert.equal(old.select(row), undefined);
    old.launch.result.cancel();
    await old.start(old.rows.value[1]);
    assert.equal(a.calls.length, 1);
    assert.ok(!call.request.aborted);
    assert.equal(reads.length, 2);
    assert.deepEqual(sends, []);

    const peer = await answer(b.current.select(b.current.rows.value[0]));
    assert.ok(peer.isOpen);
    await b.start(1);
    const next = windows.open(reason === "closed" ? windows.create("", first.key) : first.key);
    await a.reopen(next);
    assert.equal(a.current.launch, undefined);
    const fresh = await answer(a.current.select(a.current.rows.value[0]));
    old.select(undefined);
    assert.ok(fresh.isOpen);
    await a.start(0);
    await act(() => call.answer({ kind: "appMissing" }));
    assert.equal(a.current.launch.result.kind, "starting");
    assert.equal(b.current.launch.result.kind, "starting");
    assert.equal(a.calls.length, 3);
    assert.ok(peer.isOpen);
    next.finish("quit");
    second.finish("quit");
  });
}

test("only a request for the current exact row reads List and launching does not wait on it", async t => {
  const { removal, reads, sends, answer } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha, beta, hidden, image, alias);
  const { rows, select } = b.current;
  const [a, namesake, builtIn] = rows.value;
  assert.equal(select(builtIn), undefined);
  for (const id of [a.id, hidden[0], alias[0]]) assert.equal(select({ ...a, id }), undefined);
  const other = select(namesake);
  assert.equal(reads.length, 0);
  assert.equal(await answer(other), undefined);
  const request = select(a);
  const pending = request();
  assert.equal(await request(), undefined);
  await b.start(1);
  assert.equal(b.calls[0].id, beta[0]);
  assert.equal(reads.length, 2);
  reads[1].resolve(account({ ...record, in_image: true }));
  assert.equal(await pending, undefined);
  await act(() => b.calls[0].answer({ kind: "appMissing" }));
  assert.equal(b.current.launch.result.kind, "appMissing");
  assert.deepEqual(sends, []);
});

test("each selection retires an earlier read, even A to B to A or A to A", async t => {
  const { removal, reads, sends, answer } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha, beta);
  const { rows, select } = b.current;
  const [a, other] = rows.value;
  for (const between of [other, a, undefined]) {
    const old = select(a);
    const late = old();
    const read = reads.at(-1);
    select(between);
    assert(read.signal.aborted);
    const current = select(a);
    const fresh = await answer(current);
    read.resolve(account(record));
    assert.equal(await late, undefined);
    assert.equal(await old(), undefined);
    assert.equal(fresh.isOpen, true);
    select(undefined);
    assert.equal(await fresh.confirm("keep"), "closed");
  }
  assert.equal(reads.length, 6);
  assert.deepEqual(sends, []);
});

test("a partial list retires the missing row's actions even if its id returns before their replies", async t => {
  const { removal, reads, sends, answer } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha, image);
  const row = b.current.rows.value[0];
  const request = b.current.select(row);
  const question = await answer(request);
  const pending = request();
  await b.start(0);

  await b.partial(image);
  assert.equal(b.current.launch, undefined);
  assert.equal(question.isOpen, false);
  assert.ok(reads[1].signal.aborted);
  await b.list(alpha, image);
  assert.equal(b.current.select(row), undefined);
  assert.equal(await question.confirm("keep"), "closed");
  reads[1].resolve(account(record));
  assert.equal(await pending, undefined);
  await act(() => b.calls[0].answer({ kind: "started", app: { id: alpha[0], name: alpha[1] } }));
  assert.equal(b.current.launch, undefined);
  assert.equal(b.calls.length, 1);
  assert.deepEqual(sends, []);
});

test("disappearing, hidden, system and unavailable reports retire questions before a render", async t => {
  const { removal, reads, sends, answer } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha);
  for (const intermediate of [[], [[alpha[0], alpha[1], 5]], [[alpha[0], alpha[1], 3]]]) {
    const old = b.current;
    const row = old.rows.value[0];
    const request = old.select(row);
    const question = await answer(request);
    await act(() => {
      b.publish(intermediate);
      assert.equal(question.isOpen, false);
      b.publish([alpha]);
      assert.equal(old.select(row), undefined);
    });
    assert.equal(await question.confirm("delete"), "closed");
    assert.equal(await request(), undefined);
    assert.equal(b.current.select(row), undefined);
  }
  const request = b.current.select(b.current.rows.value[0]);
  const late = request();
  await b.unavailable();
  assert(reads.at(-1).signal.aborted);
  await b.list(alpha);
  reads.at(-1).resolve(account(record));
  assert.equal(await late, undefined);
  assert.equal(reads.length, 4);
  assert.deepEqual(sends, []);
});

test("a fresh List retires a changed branch or a failed reading, and only the new set can be confirmed", async t => {
  const { removal, sends, answer, reads } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha);
  const request = b.current.select(b.current.rows.value[0]);
  const first = await answer(request);
  const branch = { branch: "beta", source: record.source, installation: "second" };
  const both = account({ ...record, others: [branch] });
  const changed = await answer(request, both);
  assert.equal(await first.confirm("keep"), "closed");
  assert.equal(await answer(request, { kind: "notSent", reason: "noService" }), undefined);
  assert.equal(await changed.confirm("delete"), "closed");
  const held = await answer(request, both);
  const failed = request();
  reads.at(-1).reject(new Error("List unavailable"));
  assert.equal(await failed, undefined);
  assert.equal(await held.confirm("keep"), "closed");
  assert.deepEqual(sends, []);
  for (const choice of ["keep", "delete"]) {
    const question = await answer(request, both);
    assert.equal(question.defaultChoice, "keep");
    assert.equal(await question.confirm(choice), "refused");
    assert.equal(await question.confirm(choice), "closed");
    assert.deepEqual(sends.at(-1), {
      target: { id: alpha[0], source: record.source, place: "account", installations: ["first", "second"] }, choice,
    });
  }
  assert.equal(reads.length, 7);
  assert.equal(sends.length, 2);
});

test("removing the binding or unmounting cancels the visit and its pending read", async t => {
  const { removal, sends, answer, reads } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha);
  const old = b.current;
  const row = old.rows.value[0];
  const question = await answer(old.select(row));
  await b.replace(undefined);
  assert.equal(await question.confirm("keep"), "closed");
  assert.equal(old.select(row), undefined);
  await b.replace(removal);
  const request = b.current.select(row);
  const last = await answer(request);
  const pending = request();
  await b.close();
  assert(reads.at(-1).signal.aborted);
  reads.at(-1).resolve(account(record));
  assert.equal(await pending, undefined);
  assert.equal(await request(), undefined);
  assert.equal(await last.confirm("delete"), "closed");
  assert.deepEqual(sends, []);
});

test("a stale selection before render still retires the previous question and pending List", async t => {
  const { removal, sends, reads, answer } = inventory();
  const b = await browser(t, removal);
  await b.list(alpha, beta);
  const { rows, select } = b.current;
  const request = select(rows.value[0]);
  const question = await answer(request);
  const pending = request();
  await act(() => {
    b.publish([alpha, beta, image]);
    assert.equal(select(rows.value[1]), undefined);
    assert.equal(question.isOpen, false);
    assert(reads.at(-1).signal.aborted);
  });
  reads.at(-1).resolve(account(record));
  assert.equal(await pending, undefined);
  assert.equal(await question.confirm("delete"), "closed");
  assert.equal(await request(), undefined);
  assert.deepEqual(sends, []);
});

for (const action of ["selection", "deselection"]) {
  test(`an old ${action} after render preserves the new question and pending List`, async t => {
    const { removal, sends, reads, answer } = inventory();
    const b = await browser(t, removal);
    await b.list(alpha, beta);
    const old = b.current;
    await b.list(beta);
    const request = b.current.select(b.current.rows.value[0]);
    const installed = account({ ...record, id: beta[0] });
    const question = await answer(request, installed);
    const pending = request();
    const read = reads.at(-1);

    assert.equal(old.select(action === "selection" ? old.rows.value[0] : undefined), undefined);
    assert.equal(question.isOpen, true);
    assert.equal(read.signal.aborted, false);
    read.resolve(installed);
    assert.equal(await pending, undefined);
    assert.equal(question.isOpen, true);

    b.current.select(undefined);
    assert.equal(await question.confirm("keep"), "closed");
    assert.equal(await request(), undefined);
    assert.equal(reads.length, 2);
    assert.deepEqual(sends, []);
  });
}

test("a removal closes other windows' questions and retires reads until reconciliation", async t => {
  const receipt = Promise.withResolvers();
  const done = Promise.withResolvers();
  const { removal, reads, sends, answer } = inventory(async () => {
    await receipt.promise;
    return done.promise;
  });
  const first = await browser(t, removal);
  const second = await first.mount();
  await first.list(alpha);
  const one = first.current.select(first.current.rows.value[0]);
  const two = second.current.select(second.current.rows.value[0]);
  const keep = await answer(one);
  const erase = await answer(two);
  const late = two();
  const held = reads.at(-1);
  const pending = keep.confirm("keep");
  assert.equal(erase.isOpen, false);
  assert.equal(await erase.confirm("delete"), "closed");
  assert(held.signal.aborted);
  receipt.resolve();
  await first.close();
  assert.equal(await two(), undefined);
  assert.equal(reads.length, 3);
  assert.equal(sends.length, 1);
  done.resolve("changed");
  assert.equal(await pending, "changed");
  assert.equal(await erase.confirm("delete"), "closed");
  assert.equal(await answer(two, { kind: "notSent", reason: "noService" }), undefined);
  const replacement = two();
  const freshRead = reads.at(-1);
  held.resolve(account(record));
  assert.equal(await late, undefined);
  assert.equal(await two(), undefined);
  assert.equal(reads.length, 5);
  freshRead.resolve(account({ ...record, installation: "replacement" }));
  const fresh = await replacement;
  assert.equal(fresh.defaultChoice, "keep");
  assert.equal(await fresh.confirm("delete"), "changed");
  assert.deepEqual(sends.map(({ target, choice }) => [target.installations, choice]),
    [[["first"], "keep"], [["replacement"], "delete"]]);
});

test("a lost reply cannot repeat a choice or block an unrelated app with the same name", async t => {
  const lost = Promise.withResolvers();
  const { removal, reads, sends, answer } = inventory(async target =>
    target.id === alpha[0] ? lost.promise : "completed");
  const first = await browser(t, removal);
  const second = await first.mount();
  await first.list(alpha, beta);
  const ask = view => view.current.select(view.current.rows.value[0]);
  const erase = await answer(ask(first));
  const other = ask(second);
  const late = other();
  const held = reads.at(-1);
  const pending = erase.confirm("delete");
  held.resolve(account(record));
  assert.equal(await late, undefined);
  assert.equal(await other(), undefined);
  const again = ask(second);
  assert.equal(await again(), undefined);
  assert.equal(reads.length, 2);
  const independent = first.current.select(first.current.rows.value[1]);
  const question = await answer(independent, account({ ...record, id: beta[0] }));
  assert.equal(await question.confirm("keep"), "completed");
  assert.equal(await again(), undefined);
  lost.reject(new Error("no confirmed result"));
  assert.equal(await pending, "unknown");
  assert.equal(await erase.confirm("keep"), "closed");
  assert.deepEqual(sends.map(({ target, choice }) => [target.id, choice]),
    [[alpha[0], "delete"], [beta[0], "keep"]]);
  assert.equal(reads.length, 3);
  const fresh = await answer(again);
  assert.equal(fresh.isOpen, true);
  assert.equal(sends.length, 2);
});

const branch = { branch: "beta", installation: "second", source: record.source };
const installed = { ...record, others: [branch] };
const replaced = { ...installed, others: [{ ...branch, installation: "new" }] };

test("a newer conflicting List retires an open question across visits", async t => {
  const { removal, sends, reads, answer } = inventory();
  const first = await browser(t, removal);
  const second = await first.mount();
  const other = await first.mount();
  await first.list(alpha, beta);
  const one = first.current.select(first.current.rows.value[0]);
  const two = second.current.select(second.current.rows.value[0]);
  const independent = await answer(other.current.select(other.current.rows.value[1]), account({ ...record, id: beta[0] }));
  const pending = one();
  const earlier = reads.at(-1);
  const later = two();
  earlier.resolve(account(installed));
  const old = await pending;
  assert.equal(old.isOpen, true);
  reads.at(-1).resolve(account(replaced));
  const current = await later;
  assert.equal(old.isOpen, false);
  assert.equal(await old.confirm("delete"), "closed");
  assert.equal(current.isOpen, true);
  assert.deepEqual(sends, []);
  assert.equal(await current.confirm("keep"), "refused");
  assert.deepEqual(sends.map(({ target }) => target.installations), [["first", "new"]]);
  assert.equal(independent.isOpen, true);
});

for (const action of ["open", "cancel", "close", "unavailable"]) {
  test(`a late conflicting List stays retired across visits after ${action}`, async t => {
    const { removal, reads, sends, answer } = inventory();
    const first = await browser(t, removal);
    const second = await first.mount();
    await first.list(alpha);
    const one = first.current.select(first.current.rows.value[0]);
    const two = second.current.select(second.current.rows.value[0]);
    const pending = one();
    const held = reads.at(-1);
    const current = await answer(two, action === "unavailable" ? account() : account(replaced));
    if (action === "cancel") current.cancel();
    if (action === "close") await second.close();
    held.resolve(account(installed));
    assert.equal(await pending, undefined);
    assert.equal(current?.isOpen ?? false, action === "open");
    assert.deepEqual(sends, []);
    const fresh = await answer(one, account(replaced));
    assert.equal(fresh.isOpen, true);
    assert.equal(reads.length, 3);
  });
}

test("equivalent installation sets keep questions across visits even with overlapping reads", async t => {
  const { removal, reads, sends, answer } = inventory();
  const first = await browser(t, removal);
  const second = await first.mount();
  await first.list(alpha);
  const one = first.current.select(first.current.rows.value[0]);
  const two = second.current.select(second.current.rows.value[0]);
  const extra = { ...branch, branch: "edge", installation: "third" };
  const original = account({ ...record, others: [branch, extra] });
  const old = await answer(one, original);
  const pending = one();
  const held = reads.at(-1);
  const current = await answer(two, account({ ...record, commit: "other", others: [extra, branch] }));
  held.resolve(original);
  assert.equal(await pending, undefined);
  assert.equal(current.isOpen, true);
  assert.equal(old.isOpen, true);
  assert.equal(await answer(two, { kind: "unknown", reason: "closed" }), undefined);
  assert.equal(current.isOpen, false);
  assert.equal(old.isOpen, true);
  assert.deepEqual(sends, []);
});

const finished = {
  job: "job", id: record.id, source: record.source, by: "person", kind: "remove",
  step: "done", changed: true, restart: false,
};
const disconnected = { kind: "unknown", reason: "closed" };

// Exercise Kit's method readers without opening a socket. Each stream can
// give further whole snapshots, including ones from a restarted service.
function service() {
  const lifetime = new AbortController();
  const calls = [];
  const sends = [];
  const streams = [];
  const state = {
    inventory: account(installed),
    remove: () => ({ kind: "done", value: appsService.remove.read({ job: finished.job }) }),
    snapshot: [finished],
  };
  const removal = removalJobs(async (method, params) => {
    calls.push(method.method);
    if (method.method === "List") return state.inventory;
    if (method.method === "Watch") return { kind: "done", value: method.read({ jobs: state.snapshot, updates: "on", open_mark: "one" }) };
    assert.equal(method.method, "Remove");
    sends.push(params);
    return state.remove(params);
  }, (method, params, { signal, onProgress }) => {
    calls.push(method.method);
    assert.equal(method.method, "Watch");
    assert.deepEqual(params, {});
    const { resolve, promise } = Promise.withResolvers();
    const publish = (...jobs) => onProgress(method.read({ jobs, updates: "on", open_mark: "one" }));
    streams.push({ signal, publish, resolve });
    signal.addEventListener("abort", () => resolve(disconnected), { once: true });
    publish(...state.snapshot);
    return promise;
  }, lifetime.signal);
  const ask = removal.select(record.id).request;
  return { removal, lifetime, calls, sends, streams, state, ask };
}

test("the sender determines the removal choices, including while the old build is running", async () => {
  const { ask, calls, state, sends } = service();
  const capable = inventory();
  const request = capable.removal.select(record.id).request;
  state.inventory = { kind: "notSent", reason: "noService" };
  assert.equal(await ask(), undefined);
  assert.equal(await capable.answer(request, state.inventory), undefined);
  for (const running of [false, true]) {
    const open = running ? [{ commit: "old", version: "1", date: 1, count: 1 }] : [];
    state.inventory = account({ ...installed, running, open, restart: running });
    const both = await capable.answer(request, state.inventory);
    assert.equal(both.canDeleteData, true);
    both.cancel();
    const question = await ask();
    assert.equal(question.defaultChoice, "keep");
    assert.equal(question.canDeleteData, false);
    assert.equal(await question.confirm(), "choose");
    assert.equal(await question.confirm("delete"), "refused");
  }
  assert.deepEqual(calls, ["List", "List", "List"]);
  assert.deepEqual(sends, []);
});

test("T1345 a confirmed removal follows the job and rereads inventory after Close", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const first = windows.open();
  const { removal, calls, sends, state } = service();
  const b = await browser(t, removal, first);
  await b.list(alpha);
  const question = await b.current.select(b.current.rows.value[0])();
  const before = Promise.withResolvers();
  state.inventory = before.promise;
  const result = question.confirm("keep");
  first.finish("closed");
  assert.deepEqual(calls, ["List", "List"]);
  const next = windows.open();
  await b.reopen(next);
  const ask = b.current.select(b.current.rows.value[0]);
  assert.equal(await ask(), undefined);
  before.resolve(account(installed));
  state.inventory = account();
  assert.equal(await result, "completed");
  assert.deepEqual(calls, ["List", "List", "Remove", "Watch", "List"]);
  assert.equal(sends.length, 1);
  assert.equal(await ask(), undefined);
  assert.equal(calls.length, 6);
  next.finish("quit");
});

test("both windows wait for reconciliation even when the job ended before the receipt", async t => {
  const { removal, calls, sends, streams, state } = service();
  const first = await browser(t, removal);
  const second = await first.mount();
  await first.list(alpha);
  const one = first.current.select(first.current.rows.value[0]);
  const two = second.current.select(second.current.rows.value[0]);
  assert.deepEqual(calls, []);
  const keep = await one();
  const old = await two();
  const receipt = Promise.withResolvers();
  const refreshed = Promise.withResolvers();
  state.remove = () => receipt.promise;
  const result = keep.confirm("keep");
  await first.close();
  assert.equal(await old.confirm("delete"), "closed");
  assert.deepEqual(sends, [{ id: record.id, installations: ["first", "second"] }]);
  state.inventory = refreshed.promise;
  receipt.resolve({ kind: "done", value: { job: finished.job } });
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(calls, ["List", "List", "List", "Remove", "Watch", "List"]);
  assert(streams[0].signal.aborted);
  assert.equal(await two(), undefined);
  refreshed.resolve(account());
  assert.equal(await result, "completed");
  state.inventory = account(replaced);
  const fresh = await two();
  assert.equal(await fresh.confirm("delete"), "refused");
  assert.equal(sends.length, 1);
  assert.equal(calls.length, 7);
});

test("remove only a complete unchanged account installation set, never erase data", async () => {
  for (const next of [
    account(), account(replaced), account({ ...installed, source: "different" }),
    account({ ...installed, in_image: true }), account({ ...installed, others: undefined }),
    account(installed, replaced), { kind: "notSent", reason: "noService" },
  ]) {
    const { ask, sends, streams, state } = service();
    const question = await ask();
    state.inventory = next;
    assert.equal(await question.confirm("keep"), next.kind === "done" ? "changed" : "refused");
    assert.deepEqual(sends, []);
    assert.deepEqual(streams, []);
  }
});

test("only a matching removal and a fresh inventory can confirm the outcome", async () => {
  for (const [snapshot, expected, after = account()] of [
    [[{ ...finished, source: undefined, changed: false }], "alreadyAbsent"],
    [[finished], "changed", account(replaced)],
    [[finished], "unknown", account(installed)],
    [[finished], "unknown", account({ ...installed, others: undefined })],
    [[finished], "unknown", { kind: "done", value: appsService.list.read({ ...unreadableImage.List, apps: [] }) }],
    [[finished], "unknown", disconnected],
    [[{ ...finished, step: "failed", error: "Changed" }], "changed"],
    ...[account(), account(installed), disconnected].map(after =>
      [[{ ...finished, step: "failed", error: "Interrupted" }], "unknown", after]),
    [[{ ...finished, step: "cancelled" }], "refused"],
    [[], "unknown"], [[finished, finished], "unknown"],
    ...[{ job: "old" }, { id: beta[0] }, { kind: "install" }, { by: "itself" },
      { source: "other" }, { source: undefined }].map(fields => [[{ ...finished, ...fields }], "unknown"]),
  ]) {
    const { ask, state, calls, streams, sends } = service();
    state.remove = () => {
      state.snapshot = snapshot;
      state.inventory = after;
      return { kind: "done", value: { job: finished.job } };
    };
    assert.equal(await (await ask()).confirm("keep"), expected);
    assert.equal(sends.length, 1);
    assert.equal(calls.at(-1), "List");
    assert(streams.length <= 2 && streams.every(stream => stream.signal.aborted));
  }
});

test("a lost receipt blocks another removal while busy without claiming a matching app's result", async () => {
  const { ask, state, streams, sends } = service();
  state.remove = () => disconnected;
  state.snapshot = [{ ...finished, step: "later-step" }];
  const result = (await ask()).confirm("keep");
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(await ask(), undefined);
  state.inventory = account(replaced);
  streams[0].publish(finished);
  assert.equal(await result, "unknown");
  assert(streams[0].signal.aborted);
  assert.equal(sends.length, 1);
  assert((await ask()).isOpen);
});

test("an interrupted Watch restarts only the read and keeps different apps independent", async () => {
  const { ask, state, removal, streams, sends, lifetime } = service();
  const other = removal.select(beta[0]).request;
  state.inventory = account(installed, { ...installed, id: beta[0] });
  state.snapshot = [{ ...finished, step: "removing" }];
  state.remove = ({ id }) => ({ kind: "done", value: { job: id === record.id ? finished.job : "other" } });
  const one = (await ask()).confirm("keep");
  const two = (await other()).confirm("keep");
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(streams.length, 1);
  const busy = { ...finished, id: beta[0], job: "other", step: "waiting" };
  state.snapshot = [busy, { ...finished, step: "failed", error: "Interrupted" }];
  streams[0].resolve(disconnected);
  assert.equal(await one, "unknown");
  assert.equal(streams.length, 2);
  assert.equal(await other(), undefined);
  assert.equal(sends.length, 2);
  lifetime.abort();
  assert.equal(await two, "unknown");
  assert(streams.every(stream => stream.signal.aborted));
});

test("a refusal or changed installation has no job, and a failed delivery never retries", async () => {
  for (const [error, expected] of [
    ["Changed", "changed"], ["Busy", "refused"], ["NotInstalled", "refused"], ["Interrupted", "unknown"],
  ]) {
    const { ask, calls, state } = service();
    state.remove = () => ({ kind: "failed", error: `com.rougeos.Apps.${error}`, parameters: {} });
    assert.equal(await (await ask()).confirm("keep"), expected);
    assert.deepEqual(calls, ["List", "List", "Remove", "List"]);
  }
});

test("after two disconnects a new choice must still wait for the app to be idle", async () => {
  const { ask, state, streams, sends } = service();
  state.remove = () => disconnected;
  state.snapshot = [{ ...finished, step: "removing" }];
  const pending = (await ask()).confirm("keep");
  await new Promise(resolve => setImmediate(resolve));
  streams[0].resolve(disconnected);
  await new Promise(resolve => setImmediate(resolve));
  streams[1].resolve(disconnected);
  assert.equal(await pending, "unknown");
  assert.equal(await (await ask()).confirm("keep"), "unknown");
  assert.equal(sends.length, 1);
  state.snapshot = [finished];
  state.inventory = account(replaced);
  assert.equal(await (await ask()).confirm("keep"), "unknown");
  assert.equal(sends.length, 2);
  assert.deepEqual(sends[1].installations, ["first", "new"]);
});

test("a snapshot in flight before another app lost its receipt cannot release it", async () => {
  const { ask, state, removal, streams, calls, sends } = service();
  const other = removal.select(beta[0]).request;
  state.inventory = account(installed, { ...installed, id: beta[0] });
  const running = { ...finished, step: "removing" };
  state.snapshot = [running];
  const first = (await ask()).confirm("keep");
  await new Promise(resolve => setImmediate(resolve));
  state.remove = () => disconnected;
  const second = (await other()).confirm("keep");
  await new Promise(resolve => setImmediate(resolve));
  const busy = { ...running, id: beta[0], job: "other" };
  state.snapshot = [running, busy];
  streams[0].publish(running);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(calls.at(-1), "Watch");
  assert.equal(await other(), undefined);
  streams[0].publish(finished, busy);
  state.inventory = account({ ...installed, id: beta[0] });
  assert.equal(await first, "completed");
  assert.equal(await other(), undefined);
  state.snapshot = [finished, { ...finished, id: beta[0], job: "other" }];
  streams[0].publish(...state.snapshot);
  assert.equal(await second, "unknown");
  assert(streams[0].signal.aborted);
  assert.equal(sends.length, 2);
});
