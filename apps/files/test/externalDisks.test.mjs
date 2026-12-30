import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { startFakeDisks } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-disks-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "disks.mjs");
await build({
  stdin: {
    contents: `export { useExternalDisks } from "./src/useExternalDisks.ts";
      export { SurfaceContext } from "@rouge-kit/react";
      export { FilesWindowContext } from "./src/useWindowState.ts";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [{
    name: "window-signals",
    setup(builder) {
      builder.onResolve({ filter: /^@rouge-kit\/react$/ }, ({ importer }) =>
        importer.endsWith("useExternalDisks.ts") ? { path: "signals", namespace: "window" } : undefined);
      builder.onLoad({ filter: /.*/, namespace: "window" }, () => ({
        resolveDir: app,
        contents: `export { SurfaceContext, controller } from "@rouge-kit/react";
          export function addWindowSignalListener(hear, surface) {
            surface.hear = hear;
            return () => { delete surface.hear; };
          }`,
      }));
    },
  }],
});
globalThis.__kitHost = {};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useExternalDisks, FilesWindowContext, SurfaceContext } = await import(pathToFileURL(bundle).href);

async function mount(t, source, surface, initialVolume) {
  let page, view;
  const window = new AbortController();
  function Read({ isVisible }) {
    page = useExternalDisks(isVisible, source, initialVolume);
    return null;
  }
  const tree = isVisible => createElement(FilesWindowContext.Provider, { value: { closed: window.signal } },
    createElement(SurfaceContext.Provider, { value: surface }, createElement(Read, { isVisible })));
  await act(() => { view = create(tree(true)); });
  const unmount = () => act(() => { view?.unmount(); view = undefined; });
  t.after(unmount);
  return {
    get page() { return page; },
    status: () => page?.disks[0]?.status,
    visible: yes => act(() => view.update(tree(yes))),
    close: () => act(() => window.abort()),
    unmount,
  };
}

const volume = (id, opening, extra) => ({
  volume: id, name: { text: "Archive" }, size: 1000, number: 1, opening,
  state: opening === undefined ? "closed" : "open", ...extra,
});
const disk = (id, volumes, extra) => ({
  attachment: id, name: { text: "Atlas" }, number: 1, size: 1000, kind: "disk", alsoOpenFor: [],
  takingOut: { now: "notSafe", since: 1 }, volumes, ...extra,
});
const safe = since => ({ takingOut: { now: "safe", since } });

function service() {
  const opens = [], ejects = [], checks = [];
  let events;
  const request = (list, details) => {
    const { promise, resolve, reject } = Promise.withResolvers();
    list.push({ ...details, resolve: value => act(async () => resolve(value)), reject: () => act(async () => reject(new Error())) });
    return promise;
  };
  const source = {
    state: {
      family: "external-disks-test", name: "state",
      observe(read, missing, unknown) {
        assert.equal(events, undefined);
        events = { read, missing, unknown };
        return () => { events = undefined; };
      },
    },
    isSafeNow: (attachment, since) => request(checks, { attachment, since }),
    open: (volume, options) => request(opens, { volume, options }),
    eject: (attachment, options) => request(ejects, { attachment, options }),
  };
  return {
    source, opens, ejects, checks,
    get events() { return events; },
    show: (disks, ejected = []) => act(() => events.read({ disks, ejected, vanished: [] })),
  };
}

function opened(t, opening) {
  const closing = new AbortController();
  const close = t.mock.fn(async () => { closing.abort(); });
  return {
    kind: "opened", opening, folder: { close }, untilClosing: () => closing.signal,
    released: () => close.mock.callCount(), retire: () => act(() => closing.abort()),
  };
}

test("an omitted service, missing reading or unknown state offers no actions", async t => {
  assert.equal((await mount(t)).page, undefined);
  const fake = service();
  const window = await mount(t, fake.source);
  assert.equal(window.page, undefined);
  await fake.show([disk("a", [volume("v")])]);
  const old = window.page;
  await act(fake.events.unknown);
  assert.equal(window.page, undefined);
  await fake.show([disk("a", [volume("v")])]);
  old.open("v");
  old.eject("a");
  assert.equal(fake.opens.length + fake.ejects.length, 0);
  await act(fake.events.missing);
  assert.equal(window.page, undefined);
  await window.close();
  assert.equal(fake.events, undefined);
});

test("numbers survive a peer leaving, names are isolated and only volume ids can open", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  const first = disk("a", [volume("v", 30, { readOnly: "fileSystem" })]);
  const second = disk("b", [volume("w", undefined, { number: 2 })], { number: 2 });
  await fake.show([first, second]);
  assert.deepEqual(window.page.disks.map(drive => [drive.number, drive.name, drive.volumes[0].name]), [
    [1, "\u2068Atlas\u2069", "\u2068Archive\u2069"], [2, "\u2068Atlas\u2069", "\u2068Archive\u2069"],
  ]);
  assert.equal(window.page.disks[0].volumes[0].isReadOnly, true);
  await fake.show([first]);
  assert.equal(window.page.disks[0].number, 1);
  await fake.show([second]);
  assert.equal(window.page.disks[0].number, 2);
  const parts = ["encrypted", "notReadable", "closing"].map((state, i) =>
    volume(state, undefined, { state, number: i + 1 }));
  await fake.show([disk("c", parts)]);
  for (const id of ["encrypted", "notReadable", "closing", "Atlas", "Archive", "v"]) {
    window.page.open(id);
  }
  assert.equal(fake.opens.length, 0);
  assert.equal(new Set(window.page.disks[0].volumes.map(({ name }) => name)).size, 3);
  assert.deepEqual(window.page.disks[0].volumes.map(v => v.unavailable), ["locked", "unreadable", undefined]);
});

test("every showing needs a fresh yes, including hide, return, lost state and a changed number", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  const drive = since => disk("a", [volume("v")], safe(since));
  await fake.show([drive(5)]);
  assert.equal(window.status(), "unknown");
  assert.equal(fake.checks[0].attachment, "a");
  assert.equal(fake.checks[0].since, 5);
  await fake.checks[0].resolve(true);
  assert.equal(window.status(), "unused");
  await window.visible(false);
  assert.equal(window.status(), "unknown");
  await window.visible(true);
  assert.equal(window.status(), "unknown");
  await fake.show([]);
  await fake.show([drive(5)]);
  await fake.checks[1].resolve(true);
  assert.equal(window.status(), "unknown");
  await fake.show([drive(6)]);
  await fake.checks[2].resolve(true);
  assert.equal(window.status(), "unknown");
  await fake.checks[3].resolve(false);
  assert.equal(window.status(), "unknown");
  await fake.show([drive(7)]);
  await fake.checks[4].reject();
  assert.equal(window.status(), "unknown");
  await fake.show([drive(undefined)]);
  assert.equal(fake.checks.length, 5);
  await fake.show([drive(8)]);
  await fake.checks[5].resolve(true);
  assert.equal(window.status(), "unused");
  await fake.show([{ ...drive(8), alsoOpenFor: [{}] }]);
  assert.equal(window.status(), "ready");
});

test("a shown window needs focus and a fresh answer before each assurance", async t => {
  const fake = service();
  const surface = {};
  const signal = kind => act(() => surface.hear({ kind }));
  const window = await mount(t, fake.source, surface);
  await fake.show([disk("a", [volume("v")], safe(4))]);
  await signal("shown");
  assert.equal(fake.checks.length, 0);
  await signal("focus");
  await fake.checks[0].resolve(true);
  assert.equal(window.status(), "unused");
  await signal("blur");
  assert.equal(window.status(), "unknown");
  await signal("focus");
  assert.equal(window.status(), "unknown");
  await fake.checks[1].resolve(true);
  assert.equal(window.status(), "unused");
  await window.close();
  assert.equal(surface.hear, undefined);
});

test("one window requests a volume and both withdraw their assurance before a watched change", async t => {
  const fake = service();
  const a = await mount(t, fake.source);
  const b = await mount(t, fake.source);
  await fake.show([disk("a", [volume("v")], safe(7))]);
  await fake.checks[0].resolve(true);
  await fake.checks[1].resolve(true);
  assert.deepEqual([a.status(), b.status()], ["unused", "unused"]);
  const before = a.page;
  await act(() => {
    before.open("v");
    before.open("v");
  });
  assert.deepEqual([a.status(), b.status()], ["ready", "ready"]);
  assert.equal(a.page.disks[0].volumes[0].isOpening, true);
  assert.equal(fake.opens.length, 1);
  assert.equal(fake.opens[0].options.canRest, undefined);
  await fake.show([disk("a", [volume("v", 42)])]);
  const folder = opened(t, 42);
  await fake.opens[0].resolve(folder);
  assert.equal(a.page.active.folders.volumeOpening, 42);
  assert.equal(b.page.active, undefined);
  for (const reply of [{ kind: "unavailable", reason: "busy" }, { kind: "notKnown" }]) {
    await act(() => b.page.eject("a"));
    assert.equal(a.page.active.volume, "v");
    await fake.ejects.at(-1).resolve(reply);
    assert.equal(a.page.active.volume, "v");
    assert.equal(folder.released(), 0);
  }
  await act(() => b.page.eject("a"));
  assert.deepEqual([a.status(), b.status()], ["ejecting", "ejecting"]);
  await fake.show([disk("a", [volume("v", 42)], { closing: { eject: 3 } })]);
  assert.equal(a.page.active, undefined);
  assert.equal(folder.released(), 1);
  await fake.ejects.at(-1).resolve({ kind: "busy", eject: 3 });
  assert.equal(b.page.problem, undefined);
  assert.equal(a.page.active, undefined);
  assert.equal(fake.opens.length, 1);
});

test("a failed safety check or unresolved eject withdraws an old yes for every window", async t => {
  const fake = service();
  const a = await mount(t, fake.source);
  const b = await mount(t, fake.source);
  const drive = since => disk("a", [volume("v")], safe(since));
  const statuses = () => [a.status(), b.status()];
  await fake.show([drive(15)]);
  await fake.checks[0].resolve(true);
  assert.equal(a.status(), "unused");
  await fake.checks[1].reject();
  assert.deepEqual(statuses(), ["unknown", "unknown"]);
  for (const [since, result] of [[16, { kind: "notKnown" }], [17, { kind: "failed", eject: 34 }]]) {
    await fake.show([drive(since)]);
    const [first, delayed] = fake.checks.slice(-2);
    await first.resolve(true);
    assert.equal(a.status(), "unused");
    await act(() => b.page.eject("a"));
    assert.deepEqual(statuses(), ["ejecting", "ejecting"]);
    await fake.ejects.at(-1).resolve(result);
    await delayed.resolve(true);
    await fake.show([drive(since)]);
    assert.deepEqual(statuses(), ["unknown", "unknown"]);
    assert.equal(fake.checks.at(-1), delayed);
  }
  await fake.show([drive(18)]);
  for (const check of fake.checks.slice(-2)) await check.resolve(true);
  assert.deepEqual(statuses(), ["unused", "unused"]);
  assert.equal(b.page.problem, undefined);
});

test("a late folder cannot follow a new opening or an earlier queued press", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  const drive = n => disk("a", [volume("v", n), volume("w", 3)]);
  await fake.show([drive()]);
  const before = window.page;
  await act(() => {
    before.open("v");
    before.open("w");
  });
  assert.equal(fake.opens.length, 1);
  await fake.show([drive(1)]);
  await fake.show([drive(2)]);
  assert.ok(fake.opens[0].options.signal.aborted);
  const reply = opened(t, 2);
  await fake.opens[0].resolve(reply);
  assert.equal(reply.released(), 1);
  assert.equal(window.page.active, undefined);
  await act(() => window.page.open("w"));
  await fake.opens[1].resolve({ kind: "notKnown" });
  assert.deepEqual(window.page.problem, { kind: "open", id: "w" });
  assert.equal(fake.opens.length, 2);
});

test("New Window gets its own reader on the current opening even if the original closes first", async t => {
  const fake = service();
  const first = await mount(t, fake.source);
  await fake.show([disk("d", [volume("v", 42)])]);
  await act(() => first.page.open("v"));
  const original = opened(t, 42);
  const next = Promise.withResolvers();
  const again = t.mock.fn(() => next.promise);
  await fake.opens[0].resolve({ ...original, again });
  const location = { ...first.page.active.initial, path: "Photos/Trips" };
  const second = await mount(t, fake.source, undefined, location);
  assert.equal(again.mock.callCount(), 1);
  await first.close();
  assert.equal(original.released(), 1);
  const copy = opened(t, 42);
  await act(async () => next.resolve(copy));
  assert.equal(second.page.active.initial.path, "Photos/Trips");
  assert.equal(second.page.active.folders.volumeOpening, 42);
  assert.equal(copy.released(), 0);
  await second.close();
  assert.equal(copy.released(), 1);
  assert.equal(fake.opens.length, 1);
});

test("a late New Window reader cannot cross an eject, another opening or a return to Home", async t => {
  const fake = service();
  const first = await mount(t, fake.source);
  const current = disk("d", [volume("v", 42)]);
  await fake.show([current]);
  const requests = [];
  const again = () => {
    const request = Promise.withResolvers();
    requests.push(request);
    return request.promise;
  };
  const from = { volume: "v", opening: 42, path: "Photos", again };
  for (const change of ["Home", "closing", "different"]) {
    await fake.show([current]);
    const second = await mount(t, fake.source, undefined, from);
    assert.equal(second.page.opening, "v");
    if (change === "Home") await act(() => second.page.leave());
    if (change === "closing") await fake.show([{ ...current, closing: { eject: 7 } }]);
    if (change === "different") await fake.show([disk("d", [volume("v", 43)])]);
    const copy = opened(t, 42);
    await act(async () => requests.at(-1).resolve(copy));
    assert.equal(second.page.active, undefined);
    assert.equal(copy.released(), 1);
    await second.close();
  }
  const late = await mount(t, fake.source, undefined, from);
  assert.equal(late.page.active, undefined);
  assert.equal(requests.length, 3);
  assert.equal(fake.opens.length, 0);
  await first.close();
});

test("returning Home, switching volumes, closing or unmounting retires pending opens", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  await fake.show([disk("d", [volume("one", 1), volume("two", 2)])]);
  await act(() => window.page.open("one"));
  await act(() => window.page.leave());
  await act(() => window.page.open("one"));
  await act(() => window.page.open("two"));
  const folders = [opened(t, 1), opened(t, 1), opened(t, 2)];
  await fake.opens[2].resolve(folders[2]);
  for (const i of [0, 1]) {
    assert.ok(fake.opens[i].options.signal.aborted);
    await fake.opens[i].resolve(folders[i]);
    assert.equal(folders[i].released(), 1);
  }
  assert.equal(window.page.active.volume, "two");
  await window.close();
  assert.equal(folders[2].released(), 1);
  const next = await mount(t, fake.source);
  await fake.show([disk("d", [volume("one", 1)])]);
  await act(() => next.page.open("one"));
  await next.unmount();
  const late = opened(t, 1);
  await fake.opens[3].resolve(late);
  assert.equal(late.released(), 1);
});

for (const reason of ["closing", "changed opening", "missed eject", "closing signal", "gone", "unknown"]) {
  test(`retire the folder and ignore old actions after ${reason}`, async t => {
    const fake = service();
    const window = await mount(t, fake.source);
    const original = disk("a", [volume("v", 1)]);
    await fake.show([original]);
    await act(() => window.page.open("v"));
    const folder = opened(t, 1);
    await fake.opens[0].resolve(folder);
    const old = window.page;
    assert.equal(old.active.volume, "v");
    switch (reason) {
      case "closing": await fake.show([{ ...original, closing: { eject: 10 } }]); break;
      case "changed opening": await fake.show([disk("a", [volume("v", 2)])]); break;
      case "missed eject": await fake.show([original], [{ attachment: "a", eject: 10, end: "busy" }]); break;
      case "closing signal": await folder.retire(); break;
      case "gone": await fake.show([]); break;
      case "unknown": await act(fake.events.unknown); break;
    }
    assert.equal(window.page?.active, undefined);
    assert.equal(folder.released(), 1);
    await fake.show([original]);
    old.eject("a");
    old.open("v");
    assert.equal(fake.opens.length, 1);
    assert.equal(fake.ejects.length, 0);
  });
}

test("whole-device eject distinguishes a full queue, a write failure and a lost reply without retry", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  await fake.show([disk("a", [volume("v", 1), volume("w", 2)])]);
  window.page.eject("v");
  assert.equal(fake.ejects.length, 0);
  for (const [kind, reply] of [
    ["busy", { kind: "unavailable", reason: "busy" }], ["write", { kind: "failed", eject: 5 }],
    ["unknown", { kind: "notKnown" }], ["eject", { kind: "refused", reason: "behind" }],
    [undefined, { kind: "done", eject: 7 }],
  ]) {
    const previous = fake.ejects.length;
    const old = window.page;
    await act(() => {
      old.eject("a");
      old.eject("a");
      old.open("v");
    });
    assert.equal(fake.ejects.length, previous + 1);
    assert.equal(fake.ejects.at(-1).attachment, "a");
    await fake.ejects.at(-1).resolve(reply);
    assert.equal(window.page.problem?.kind, kind);
    assert.equal(window.status(), "ready");
    assert.equal(fake.opens.length, 0);
  }
});

test("a late eject reply never replaces the next choice’s error, and closing ends the wait", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  await fake.show([disk("a", [volume("v")]), disk("b", [volume("w")])]);
  await act(() => window.page.eject("a"));
  await act(() => window.page.open("w"));
  await fake.opens[0].reject();
  await fake.ejects[0].reject();
  assert.deepEqual(window.page.problem, { kind: "open", id: "w" });
  await act(() => window.page.eject("a"));
  await window.close();
  assert.equal(fake.ejects[1].options.signal.aborted, true);
  await fake.ejects[1].resolve({ kind: "done", eject: 9 });
  assert.equal(window.page, undefined);
});

test("Kit’s state file can withdraw a confirmation before a held watch catches up", async t => {
  const fake = await startFakeDisks();
  t.after(() => fake.stop());
  const attachment = fake.plugIn();
  const answers = [];
  const window = await mount(t, {
    ...fake.disks,
    async isSafeNow(...args) {
      const yes = await fake.disks.isSafeNow(...args);
      answers.push(yes);
      return yes;
    },
  });
  async function until(condition) {
    const until = performance.now() + 5000;
    while (!condition()) {
      assert.ok(performance.now() < until, "no fresh disk reading");
      await act(async () => new Promise(resolve => setTimeout(resolve, 5)));
    }
  }
  await until(() => window.status() === "unused");
  const held = fake.holdState();
  try {
    await window.visible(false);
    fake.setOthers(attachment, [{ name: "another" }]);
    await window.visible(true);
    await until(() => answers.length === 2);
    assert.deepEqual(answers, [true, false]);
    assert.equal(window.status(), "unknown");
  } finally {
    await act(() => held.release());
  }
  await until(() => window.status() === "ready");
});

for (const [kind, reply] of [
  ["busy", { kind: "unavailable", reason: "busy" }], ["write", { kind: "failed", eject: 5 }],
  ["unknown", { kind: "notKnown" }], ["eject", { kind: "refused", reason: "behind" }], ["open", { kind: "notOpened" }],
]) {
  test(`a ${kind} problem stays until Cancel, Try Again or the drive leaving takes it away`, async t => {
    const fake = service();
    const window = await mount(t, fake.source);
    const drive = disk("a", [volume("v")]);
    const isOpen = kind === "open";
    const requests = isOpen ? fake.opens : fake.ejects;
    const fail = async () => {
      await act(() => isOpen ? window.page.open("v") : window.page.eject("a"));
      await requests.at(-1).resolve(reply);
      assert.deepEqual(window.page.problem, { kind, id: isOpen ? "v" : "a" });
    };
    await fake.show([drive]);

    await fail();
    await act(() => window.page.dismissProblem());
    assert.equal(window.page.problem, undefined);
    assert.equal(requests.length, 1);

    await fail();
    await act(() => window.page.retryProblem());
    assert.equal(window.page.problem, undefined);
    assert.equal(requests.length, 3);
    await requests.at(-1).resolve(reply);
    assert.equal(window.page.problem?.kind, kind);

    await fake.show([]);
    assert.equal(window.page.problem, undefined);
    await fake.show([drive]);
    assert.equal(window.page.problem, undefined);
  });
}

test("a drive that stays connected leaves after a good eject, until a volume of it is opened again", async t => {
  const fake = service();
  const window = await mount(t, fake.source);
  const card = (state, extra) => disk("a", [volume("v", state === "open" ? 2 : undefined, state && { state })], { name: { text: "Card" }, ...extra });
  const other = disk("b", [volume("w")], { name: { text: "Card" }, number: 2 });
  const record = (end, eject = 4) => [{ attachment: "a", eject, end }];
  const shown = () => window.page.disks.map(drive => drive.id);

  // Only plugged in, never opened or ejected.
  await fake.show([card()]);
  assert.deepEqual(shown(), ["a"]);
  for (const end of ["failed", "busy"]) {
    await fake.show([card()], record(end));
    assert.deepEqual(shown(), ["a"], end);
  }

  await fake.show([card("open"), other]);
  await act(() => window.page.open("v"));
  const folder = opened(t, 2);
  await fake.opens[0].resolve(folder);
  assert.equal(window.page.active.volume, "v");
  await fake.show([card(), other], record("done"));
  assert.deepEqual(shown(), ["b"]);
  assert.equal(window.page.active, undefined);
  assert.equal(folder.released(), 1);

  // Opened again elsewhere, by this person or another, or resting after that.
  for (const back of [card("opening"), card("open"), card(undefined, { isUsedByAnother: true }),
    card(undefined, { closing: { eject: 5 } }), disk("a", [volume("v", undefined, { rest: "closed" })])]) {
    await fake.show([back, other], record("done"));
    assert.deepEqual(shown(), ["a", "b"]);
    await fake.show([card(), other], record("done"));
    assert.deepEqual(shown(), ["b"]);
  }

  // Put in again, it is another attachment.
  await fake.show([disk("c", [volume("x")])], record("done"));
  assert.deepEqual(shown(), ["c"]);
});
