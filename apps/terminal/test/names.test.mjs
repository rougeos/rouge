// An environment renamed, added, stopped or removed elsewhere shows as it is at once, when the service
// tells of it, and on the way back to the window (T3128). The real workspace; the window's focus, the
// terminals and the service are stand-ins.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement, Profiler } from "react";
import { act, create } from "react-test-renderer";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "terminal-names-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { native, render } from "@rouge-kit/react";
      export { Button, IconButton, Menu, TerminalView } from "@rouge-kit/components";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";

const terminals = new Map();
let send;
let serial = 0;
globalThis.__kitHost = {
  connect(hear) {
    send = event => hear(JSON.stringify(event));
  },
  apply() {},
  request: () => "null",
  dropBytes() {},
  terminalOpen: (_, hear) => {
    terminals.set(++serial, hear);
    return serial;
  },
  terminalShown(id, visible) {
    if (visible) {
      terminals.get(id)({ is: "measured", reset: 0, columns: 110, rows: 30 });
    }
    return 0;
  },
  terminalAct() {},
  terminalClose() {},
  terminalReset: () => 1,
  terminalWrite() {},
  terminalGoLive() {},
};
const { Terminal, native, render, Button, IconButton, Menu, TerminalView } = await import(pathToFileURL(bundle).href);
await act(async () => render(null));

const WINDOW = 7;

function host(id, sessions = [], state = "running", name = id) {
  return { id, name, state, folders: [], ended: [], sessions: sessions.map(id => ({ id, name: "", windows: 0 })) };
}

const done = value => ({ kind: "done", value });

async function mount(t, environments) {
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  const connections = [];
  const detached = [];
  const waits = [];
  const saved = { layouts: [], save(layout) { this.layouts.push(layout); } };
  // With no shell anywhere a window with its saved state starts one by itself (T3210). These are
  // about presses, so there the state is one that could not be read.
  const isReadable = environments.some(entry => entry.sessions.length);
  const world = { environments };
  const followers = new Set();
  const service = {
    follow: t.mock.fn(onNews => {
      followers.add(onNews);
      return () => followers.delete(onNews);
    }),
    list: t.mock.fn(async () => done(structuredClone(world.environments))),
    create: t.mock.fn(async environment => {
      const session = `new${service.create.mock.callCount() + 1}`;
      const entry = world.environments.find(row => row.id === environment);
      entry.state = "running";
      entry.sessions.push({ id: session, name: "", windows: 0 });
      return done({ environment, session });
    }),
    waitForSetup: t.mock.fn(() => {
      const { promise, resolve } = Promise.withResolvers();
      waits.push({ end: end => act(async () => { resolve(end); }) });
      return promise;
    }),
    connect(pair, terminal, size, signal, onRefresh, onLive) {
      const { promise, resolve } = Promise.withResolvers();
      connections.push({ ...pair, finish: resolve });
      terminal.reset();
      terminal.goLive();
      onLive(true);
      return {
        finished: promise,
        onResize: async () => "written",
        onInput: async () => "written",
        detach: async () => {
          detached.push(pair.session);
          resolve({ kind: "detached" });
        },
      };
    },
  };
  let commits = 0;
  let root;
  await act(async () => {
    root = create(
      createElement(Profiler, { id: "app", onRender: () => { commits++; } }, createElement(Terminal, { service, saved: isReadable ? saved : undefined })),
      { createNodeMock: element => element.type === "window" ? { id: WINDOW } : null },
    );
  });
  t.after(() => act(() => root.unmount()));
  // What the service says by itself: as it is now, to whoever follows.
  const tell = (more = {}) => act(async () => {
    for (const onNews of followers) {
      onNews({ environments: structuredClone(world.environments), ...more });
    }
  });
  const all = testID => root.root.findAll(node => node.props.testID === testID && typeof node.type === "string");
  const words = node => node.children.map(child => typeof child === "string" ? child : words(child)).join("");
  const button = id => [...root.root.findAllByType(Button), ...root.root.findAllByType(IconButton)].find(node => node.props.testID === id)?.props;
  const menu = () => root.root.findByType(Menu).props;
  return {
    world, service, connections, detached, waits, saved, button, menu, followers, tell,
    stop: () => act(() => root.unmount()),
    commits: () => commits,
    // The window becomes active again.
    comeBack: () => act(async () => { send({ t: "windowfocus", root: WINDOW, on: true, ms: 1 }); }),
    title: () => words(all("terminal-environment")[0]).replaceAll(/[\u2068\u2069]/g, ""),
    groups: () => menu().entries.flatMap(entry => entry.group ? [entry.group.replaceAll(/[\u2068\u2069]/g, "")] : []),
    has: id => all(id).length > 0,
    screens: () => root.root.findAllByType(TerminalView).map(node => node.props.testID),
    shellLabel: () => String(root.root.findByType(TerminalView).props.label).replaceAll(/[\u2068\u2069]/g, ""),
    press: id => act(async () => { button(id).onPress(); }),
    choose: id => act(async () => { menu().onAction(id); }),
    // The next List answers when told to.
    hold() {
      const { promise, resolve } = Promise.withResolvers();
      service.list.mock.mockImplementationOnce(() => promise);
      return resolve;
    },
  };
}

const web = name => host("w", ["one"], "running", name);

test("a new name is in the title, the menu and the shell on the way back", async t => {
  const ui = await mount(t, [web("Web"), host("r", [], "stopped", "Rust")]);
  assert.equal(ui.title(), "Web");
  ui.world.environments = [web("Website"), host("r", [], "stopped", "Rust 2")];
  await ui.comeBack();
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.groups(), ["Website", "Rust 2"]);
  assert.equal(ui.shellLabel(), "Shell in Website");
  assert.equal(ui.connections.length, 1);
  assert.deepEqual(ui.detached, []);
});

test("an environment added or removed elsewhere, and one stopped, are so in the menu", async t => {
  const ui = await mount(t, [web("Web"), host("r", [], "stopped", "Rust")]);
  ui.world.environments = [web("Web"), host("g", [], "stopped", "Go")];
  await ui.comeBack();
  assert.deepEqual(ui.groups(), ["Web", "Go"]);
  ui.world.environments = [host("w", [], "stopped", "Web"), host("g", [], "stopped", "Go")];
  await ui.comeBack();
  assert.equal(String(ui.menu().entries.find(entry => entry.value === "new-w").label), "Start and Open Shell");
  // Its tab stays: the shell says for itself that it ended, and Refresh then takes the tab.
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.deepEqual(ui.detached, []);
});

test("a tab whose environment is not in the list is kept, and comes back with it", async t => {
  const ui = await mount(t, [web("Web")]);
  for (const environments of [[], [host("r", [], "stopped", "Rust")]]) {
    const saves = ui.saved.layouts.length;
    ui.world.environments = environments;
    await ui.comeBack();
    assert.deepEqual(ui.screens(), []);
    assert.equal(ui.has("terminal-error"), true);
    assert.equal(ui.title(), "Terminal");
    assert.equal(ui.saved.layouts.length, saves);
    ui.world.environments = [web("Web")];
    await ui.comeBack();
    assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
    assert.equal(ui.has("terminal-error"), false);
  }
  assert.equal(ui.connections.length, 1);
  assert.deepEqual(ui.detached, []);
});

test("Refresh takes the tab of an environment that was removed", async t => {
  const ui = await mount(t, [web("Web")]);
  ui.world.environments = [host("r", [], "stopped", "Rust")];
  await ui.comeBack();
  await ui.press("terminal-refresh");
  assert.deepEqual(ui.saved.layouts.at(-1).sessions, []);
});

test("with nothing new in the answer nothing is drawn again", async t => {
  const ui = await mount(t, [web("Web")]);
  // What an attach changes is not shown.
  ui.world.environments[0].sessions[0].windows = 2;
  const before = ui.commits();
  await ui.comeBack();
  assert.equal(ui.service.list.mock.callCount(), 2);
  assert.equal(ui.commits(), before);
});

test("a press in the moment the new list arrives still opens its shell", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  const answer = ui.hold();
  await ui.comeBack();
  const { onPress } = ui.button("terminal-new-w");
  ui.world.environments = [host("w", [], "stopped", "Website")];
  await act(async () => {
    answer(done(structuredClone(ui.world.environments)));
    // Taken in, and not yet drawn.
    await new Promise(resolve => setImmediate(resolve));
    onPress();
    onPress();
  });
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
});

test("a press before the answer is not lost, and the new name follows it", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  const answer = ui.hold();
  await ui.comeBack();
  ui.world.environments = [host("w", [], "stopped", "Website")];
  await ui.press("terminal-new-w");
  await act(async () => { answer(done([host("w", [], "stopped", "Old")])); });
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
});

test("an answer older than a later request never replaces it", async t => {
  const ui = await mount(t, [web("Web")]);
  const late = ui.hold();
  await ui.comeBack();
  ui.world.environments = [web("Newest")];
  await ui.comeBack();
  await act(async () => { late(done([web("Older")])); });
  assert.equal(ui.title(), "Newest");
});

test("a read that fails on the way back changes nothing and says nothing", async t => {
  const ui = await mount(t, [web("Web")]);
  for (const answer of [
    async () => ({ kind: "notSent" }), async () => ({ kind: "failed", parameters: { reason: "not_in_dev_mode" } }),
    async () => { throw new Error("gone"); },
  ]) {
    ui.service.list.mock.mockImplementationOnce(answer);
    const before = ui.commits();
    const reads = ui.service.list.mock.callCount();
    await ui.comeBack();
    assert.equal(ui.service.list.mock.callCount(), reads + 1);
    assert.equal(ui.commits(), before);
    assert.equal(ui.has("terminal-error"), false);
    assert.equal(ui.title(), "Web");
  }
});

test("during a download the list is read on the way back too, and the wait goes on", async t => {
  for (const end of [{ kind: "ready" }, { kind: "failed", reason: "diskFull" }]) {
    await t.test(end.kind, async t => {
      const ui = await mount(t, [host("w", [], "stopped", "Web")]);
      ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "failed", parameters: { reason: "preparing" } }));
      await ui.press("terminal-new-w");
      ui.world.environments = [host("w", [], "stopped", "Website")];
      await ui.comeBack();
      assert.equal(ui.service.list.mock.callCount(), 2);
      assert.deepEqual(ui.groups(), ["Website"]);
      assert.equal(ui.has("terminal-download-row"), true);
      await ui.waits[0].end(end);
      assert.equal(ui.service.list.mock.callCount(), 2);
      assert.deepEqual(ui.groups(), ["Website"]);
      assert.equal(ui.service.create.mock.callCount(), end.kind === "ready" ? 2 : 1);
      assert.equal(ui.has("terminal-download-row"), end.kind === "failed");
    });
  }
});

test("while a shell is made the list is read only afterwards", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  const made = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => made.promise);
  await ui.press("terminal-new-w");
  ui.world.environments = [host("w", ["slow"], "running", "Website")];
  await ui.comeBack();
  assert.equal(ui.service.list.mock.callCount(), 1);
  await act(async () => { made.resolve(done({ environment: "w", session: "slow" })); });
  assert.equal(ui.service.list.mock.callCount(), 2);
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.screens(), ["terminal-screen-slow"]);
});

test("a shell that may have started is not read over on the way back", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "uncertain", refreshed: { kind: "notSent" } }));
  await ui.press("terminal-new-w");
  ui.world.environments = [host("w", ["maybe"], "running", "Website")];
  await ui.comeBack();
  assert.equal(ui.service.list.mock.callCount(), 1);
  assert.equal(ui.has("terminal-error"), true);
  assert.equal(ui.title(), "Terminal");
  // Once the person has chosen a shell, the names are read.
  ui.world.environments[0].sessions.push({ id: "other", name: "", windows: 0 });
  await ui.press("terminal-refresh");
  ui.world.environments[0].name = "Renamed";
  await ui.comeBack();
  assert.equal(ui.service.list.mock.callCount(), 2);
  await ui.choose("w:maybe");
  assert.equal(ui.service.list.mock.callCount(), 3);
  assert.deepEqual(ui.groups(), ["Renamed"]);
});

test("what a press was refused for stays said beside the new name", async t => {
  const ui = await mount(t, [web("Web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "failed", parameters: { reason: "failed" } }));
  await ui.choose("new-w");
  assert.equal(ui.has("terminal-error"), true);
  ui.world.environments = [web("Website")];
  await ui.comeBack();
  assert.equal(ui.title(), "Website");
  assert.equal(ui.has("terminal-error"), true);
});

// With the window not in front: nothing below comes back to it.
test("a rename, a new environment, a stop, a start and a removal show as the service tells of them", async t => {
  const ui = await mount(t, [web("Web"), host("r", [], "stopped", "Rust")]);
  const label = id => String(ui.menu().entries.find(entry => entry.value === `new-${id}`).label);
  ui.world.environments = [web("Website"), host("r", [], "stopped", "Rust")];
  await ui.tell();
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.groups(), ["Website", "Rust"]);
  assert.equal(ui.shellLabel(), "Shell in Website");
  ui.world.environments = [web("Website"), host("r", [], "running", "Rust"), host("g", [], "stopped", "Go")];
  await ui.tell();
  assert.deepEqual(ui.groups(), ["Website", "Rust", "Go"]);
  assert.equal(label("r"), "New Session");
  ui.world.environments = [web("Website"), host("g", [], "stopped", "Go")];
  await ui.tell();
  assert.deepEqual(ui.groups(), ["Website", "Go"]);
  ui.world.environments = [host("w", [], "stopped", "Website"), host("g", [], "stopped", "Go")];
  await ui.tell();
  assert.equal(label("w"), "Start and Open Shell");
  // The open shell stays, on the one connection it had.
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.connections.length, 1);
  assert.deepEqual(ui.detached, []);
  assert.equal(ui.service.create.mock.callCount(), 0);
});

test("the picker follows too", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  ui.world.environments = [host("w", [], "running", "Website"), host("g", [], "stopped", "Go")];
  await ui.tell();
  assert.equal(String(ui.button("terminal-new-w").label).replaceAll(/[\u2068\u2069]/g, ""), "New shell in Website");
  assert.equal(ui.has("terminal-new-g"), true);
  ui.world.environments = [host("g", [], "stopped", "Go")];
  await ui.tell();
  assert.equal(ui.has("terminal-new-w"), false);
});

test("a word that says nothing new reads no list and draws nothing, and nothing is asked between words", async t => {
  const ui = await mount(t, [web("Web")]);
  const before = ui.commits();
  await ui.tell();
  ui.world.environments[0].sessions[0].windows = 2;
  await ui.tell();
  await new Promise(resolve => setTimeout(resolve, 1200));
  assert.equal(ui.service.list.mock.callCount(), 1);
  assert.equal(ui.commits(), before);
});

test("a word that came before the first list is held against it", async t => {
  const list = Promise.withResolvers();
  const world = [web("Older")];
  let ui;
  // Told as the following begins, while the first List is still out.
  t.mock.method(native, "publishCommands", () => {});
  const news = [web("Newer")];
  const service = {
    list: t.mock.fn(async () => service.list.mock.callCount() ? done(structuredClone(news)) : list.promise),
    follow: onNews => {
      onNews({ environments: structuredClone(news) });
      return () => {};
    },
    connect: () => ({ finished: new Promise(() => {}), onResize: async () => "written", onInput: async () => "written", detach: async () => {} }),
  };
  await act(async () => {
    ui = create(createElement(Terminal, { service }), { createNodeMock: () => null });
  });
  t.after(() => act(() => ui.unmount()));
  await act(async () => { list.resolve(done(world)); });
  assert.equal(service.list.mock.callCount(), 2);
  assert.equal(ui.root.findByType(Menu).props.entries[0].group.replaceAll(/[\u2068\u2069]/g, ""), "Newer");
});

test("a word during a press is taken after it, and the press counts", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  const made = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => made.promise);
  await ui.press("terminal-new-w");
  ui.world.environments = [host("w", ["slow"], "running", "Website")];
  await ui.tell();
  assert.equal(ui.service.list.mock.callCount(), 1);
  await act(async () => { made.resolve(done({ environment: "w", session: "slow" })); });
  assert.equal(ui.service.list.mock.callCount(), 2);
  assert.equal(ui.title(), "Website");
  assert.deepEqual(ui.screens(), ["terminal-screen-slow"]);
});

test("a press made on the list that a word replaced still opens its shell", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  const { onPress } = ui.button("terminal-new-w");
  ui.world.environments = [host("w", [], "stopped", "Website")];
  await act(async () => {
    for (const onNews of ui.followers) {
      onNews({ environments: structuredClone(ui.world.environments) });
    }
    await new Promise(resolve => setImmediate(resolve));
    onPress();
    onPress();
  });
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
});

test("a shell that may have started is not read over by a word either", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "uncertain", refreshed: { kind: "notSent" } }));
  await ui.press("terminal-new-w");
  ui.world.environments = [host("w", ["maybe"], "running", "Website")];
  await ui.tell();
  assert.equal(ui.service.list.mock.callCount(), 1);
  assert.equal(ui.has("terminal-error"), true);
});

test("an image's download elsewhere reads no list, and a rename during this window's own shows at once", async t => {
  const ui = await mount(t, [host("w", [], "stopped", "Web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "failed", parameters: { reason: "preparing" } }));
  await ui.press("terminal-new-w");
  await ui.tell();
  assert.equal(ui.service.list.mock.callCount(), 1);
  ui.world.environments = [host("w", [], "stopped", "Website")];
  await ui.tell();
  assert.deepEqual(ui.groups(), ["Website"]);
  assert.equal(ui.has("terminal-download-row"), true);
  await ui.waits[0].end({ kind: "ready" });
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
});

test("closing the window ends the following", async t => {
  const ui = await mount(t, [web("Web")]);
  assert.equal(ui.followers.size, 1);
  await ui.stop();
  assert.equal(ui.followers.size, 0);
});
