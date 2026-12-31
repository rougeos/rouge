// Several windows (docs/proposals/several-windows.md; src/window.tsx, src/reconciler.ts "the
// windows"): each open `<Window>` is an element at the top of the tree, with what the app says of it on
// that element, and what the backend tells of a window names its element (`root`). The reconciler is
// compiled with esbuild and runs against a fake native host (`globalThis.__kitHost`): no window, no
// native module, as in early-close.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import fs, { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useContext, useEffect, useLayoutEffect, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// The package's log writes to the process's standard error (platform.ts, log): its lines about
// windows and launches are kept here.
const lines = [];
const writeSync = fs.writeSync;
fs.writeSync = (fd, text, ...rest) => (fd === 2 && /a <Window> is not drawn|is in no <Window>|onLaunch handler failed|mayConfirm|shown handler error/.test(String(text)) ? lines.push(String(text)) : writeSync(fd, text, ...rest));
syncBuiltinESMExports();

let send;
const batches = [];
const requests = [];
/** The windows as the batches have them: each element at the top, with what it says and its content.
 *  And the names of those open after each batch. */
let kinds, props, top, children;
const after = [];
globalThis.__kitHost = {
  connect(cb) { send = (e) => cb(JSON.stringify(e)); },
  apply(json) {
    const batch = JSON.parse(json);
    batches.push(batch);
    for (const [op, a, b, c] of batch.ops) {
      if (op === "c") { kinds.set(a, b); props.set(a, c); }
      if (op === "u") props.set(a, { ...props.get(a), ...b });
      if (op === "a") {
        const at = a === 0 ? top : (children.get(a) ?? children.set(a, []).get(a));
        const was = at.indexOf(b);
        if (was >= 0) at.splice(was, 1);
        at.splice(c ? at.indexOf(c) : at.length, 0, b);
      }
      if (op === "d") (a === 0 ? top : children.get(a)).splice((a === 0 ? top : children.get(a)).indexOf(b), 1);
    }
    after.push(names());
  },
  request(json) {
    const r = JSON.parse(json);
    if (r.op !== "language") requests.push(r);
    return "null";
  },
  dropBytes() {},
};
const turns = async (n = 20) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };

/** The package as an app loads it, with a thread and its windows of its own. */
let loads = 0;
async function load({ env = { KIT_RUNS_WITHOUT_WINDOW: "1" } } = {}) {
  const outfile = join(dir, `kit-${++loads}.mjs`);
  await build({
    entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
    outfile, bundle: true, platform: "node", format: "esm",
    external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
    logLevel: "error",
  });
  delete globalThis.__kitWindow;
  delete globalThis.__kitSurfaces;
  delete globalThis.__kitInput;
  delete globalThis.__kitDisplayScale;
  [kinds, props, top, children] = [new Map(), new Map(), [], new Map()];
  requests.length = batches.length = lines.length = after.length = 0;
  Object.assign(process.env, env);
  const kit = await import(pathToFileURL(outfile).href);
  for (const k of Object.keys(env)) delete process.env[k];
  return kit;
}
/** The open windows' names, in the tree's order. */
const names = () => top.filter((n) => kinds.get(n) === "window").map((n) => props.get(n).window.id);
const rootOf = (id) => top.find((n) => props.get(n).window?.id === id);
const show = async (kit, element) => { kit.render(element); await turns(); };

/** An app that keeps a list of windows, as Files does: a close takes that one out of it. */
function appOf(kit, seen, content = () => null, more = () => ({})) {
  let set;
  const App = () => {
    const [ids, setIds] = useState(["a", "b", "c"]);
    set = setIds;
    return ids.map((id) => h(kit.Window, {
      key: id, id, title: `Window ${id}`,
      onClose() { seen.push(`close ${id}`); setIds((now) => now.filter((i) => i !== id)); },
      ...more(id),
    }, content(id)));
  };
  return { App, set: async (ids) => { set(ids); await turns(); } };
}

test("each is an element of its own with what the app says of it, and a change is one element's", async () => {
  const kit = await load();
  await show(kit, [
    h(kit.Window, { key: 1, id: "a", title: "A", minSize: { width: 300, height: 200 }, onClose() {} }, h("view", {})),
    h(kit.Window, { key: 2, id: "b", isLoading: true, initialSize: { width: 500, height: 400 }, onClose() {} }, h("view", {})),
  ]);
  assert.equal(batches.length, 1, "both in the first commit's batch");
  assert.deepEqual(top.map((n) => props.get(n).window), [{ id: "a", title: "A", min_size: [300, 200] }, { id: "b", loading: true, first_size: [500, 400] }]);
  const b = rootOf("b");
  batches.length = 0;
  await show(kit, [
    h(kit.Window, { key: 1, id: "a", title: "A", minSize: { width: 300, height: 200 }, onClose() {} }, h("view", {})),
    h(kit.Window, { key: 2, id: "b", title: "B", isClosable: false, onClose() {} }, h("view", {})),
  ]);
  assert.deepEqual(batches.flatMap((x) => x.ops), [["u", b, { window: { id: "b", title: "B", closable: false } }]]);
  assert.deepEqual(requests, [], "the tree says all of it");
});

test("the resize motion belongs to the window that asks for it with a size", async () => {
  const kit = await load();
  const window = (id, height, shouldAnimateResize) => h(kit.Window, {
    key: id, id, size: { width: 428, height }, shouldAnimateResize, onClose() {},
  }, h("view", {}));
  await show(kit, [window("a", 108, true), window("b", 108)]);
  assert.deepEqual(top.map((n) => props.get(n).window), [
    { id: "a", size: [428, 108], should_animate_resize: true },
    { id: "b", size: [428, 108] },
  ]);
  batches.length = 0;
  await show(kit, [window("a", 182, true), window("b", 108, false)]);
  assert.deepEqual(batches.flatMap((x) => x.ops), [["u", rootOf("a"), { window: { id: "a", size: [428, 182], should_animate_resize: true } }]]);
  await show(kit, [window("a", 108, false), window("b", 108)]);
  assert.deepEqual(props.get(rootOf("a")).window, { id: "a", size: [428, 108] });
});

test("a close reaches the window that was closed, in any order, and the others stay", async () => {
  const kit = await load();
  const seen = [];
  const { App, set } = appOf(kit, seen);
  await show(kit, h(App));
  assert.deepEqual(names(), ["a", "b", "c"]);
  // The first of the app's windows first: nothing leans on it.
  send({ t: "windowclosed", root: rootOf("a") });
  await turns();
  assert.deepEqual([seen, names(), requests], [["close a"], ["b", "c"], []]);
  send({ t: "windowclosed", root: rootOf("c") });
  await turns();
  await set(["b", "d"]);
  assert.deepEqual([seen, names()], [["close a", "close c"], ["b", "d"]]);
  // One the app has taken away meanwhile: nobody is told.
  const d = rootOf("d");
  await set(["b"]);
  send({ t: "windowclosed", root: d });
  await turns();
  assert.deepEqual([seen.length, names(), requests], [2, ["b"], []]);
  send({ t: "windowclosed", root: rootOf("b") });
  await turns();
  assert.deepEqual([seen, names()], [["close a", "close c", "close b"], []]);
  await set(["e"]);
  assert.deepEqual(names(), ["e"]);
});

test("a held close is of its own window: answered, or over", async () => {
  const kit = await load();
  const seen = [];
  const { App, set } = appOf(kit, seen);
  await show(kit, h(App));
  const a = rootOf("a");
  send({ t: "windowclosed", root: a, hold: "asked" });
  await turns();
  assert.deepEqual([seen, names()], [["close a"], ["b", "c"]]);
  send({ t: "windowclosed", root: a, hold: "over" });
  await turns();
  assert.deepEqual([seen, names()], [["close a"], ["b", "c"]], "answered as it was over");
  await set(["b", "c"]);
  // One that is not answered goes when it is over, told once.
  const told = [];
  await show(kit, h(kit.Window, { id: "stays", onClose() { told.push("stays"); } }, h("view", {})));
  const stays = rootOf("stays");
  send({ t: "windowclosed", root: stays, hold: "asked" });
  await turns();
  assert.deepEqual([told, names()], [["stays"], ["stays"]]);
  send({ t: "windowclosed", root: stays, hold: "over" });
  await turns();
  assert.deepEqual([told, names()], [["stays"], []]);
});

test("a second <Window> with the id of an open one is not drawn, and a line says so", async () => {
  const kit = await load();
  await show(kit, [
    h(kit.Window, { key: 1, onClose() {} }, h("view", { testID: "first" })),
    h(kit.Window, { key: 2, onClose() {} }, h("view", { testID: "second" })),
    h(kit.Window, { key: 3, id: "a", onClose() {} }),
    h(kit.Window, { key: 4, id: "a", onClose() {} }),
  ]);
  assert.deepEqual([after, props.get(children.get(top[0])[0]).id], [[[undefined, "a"]], "first"], "gone by the end of the batch it came in");
  assert.equal(lines.length, 2, lines.join(""));
  assert.match(lines[0], /another without an id is open/);
  assert.match(lines[1], /another with the id "a" is open/);
  // In the place of the one that goes in the same commit, it is drawn.
  await show(kit, h(kit.Window, { key: 5, id: "a", title: "Again", onClose() {} }));
  assert.deepEqual([names(), lines.length], [["a"], 2]);
  // One not shown is not open: it has its window once the other is gone.
  const two = (isShown) => [h(kit.Window, { key: 5, id: "a", onClose() {} }), h(kit.Window, { key: 6, id: "a", isShown, onClose() {} })];
  await show(kit, two(false));
  assert.deepEqual([names(), lines.length], [["a"], 2]);
  await show(kit, two(true));
  assert.deepEqual([names(), lines.length], [["a"], 3]);
});

test("keys, the mouse's buttons, a menu's item, the scale and a resize reach the window they are of", async () => {
  const kit = await load();
  const heard = [];
  const Content = ({ id }) => {
    const surface = useContext(kit.SurfaceContext);
    const scale = kit.useDisplayScale();
    useEffect(() => kit.addKeyListener((e) => heard.push(`${id} ${e.key}`), surface), [surface]);
    useEffect(() => kit.addNavigateListener((to) => heard.push(`${id} ${to}`), surface), [surface]);
    useEffect(() => kit.addMenuItemListener((number) => heard.push(`${id} item ${number}`), surface), [surface]);
    return h("text", {}, `${id} at ${scale}`);
  };
  const { App } = appOf(kit, [], (id) => h(Content, { id }), (id) => ({ onResizeEnd: ({ width }) => heard.push(`${id} is ${width} wide`) }));
  await show(kit, h(App));
  kit.addKeyListener((e) => heard.push(`app ${e.key}`));
  send({ t: "key", key: "x", root: rootOf("b") });
  send({ t: "navigate", to: "back", root: rootOf("c") });
  send({ t: "menuitem", number: 12, root: rootOf("a") });
  send({ t: "windowresized", width: 700, height: 500, root: rootOf("c") });
  assert.deepEqual(heard.splice(0), ["b x", "app x", "c back", "a item 12", "c is 700 wide"]);
  const texts = () => top.map((n) => props.get(children.get(n)[0]).text);
  send({ t: "displayscale", scale: 2, root: rootOf("b") });
  await turns();
  assert.deepEqual(texts(), ["a at 1", "b at 2", "c at 1"]);
  // Nothing of a window that is gone reaches the others.
  send({ t: "key", key: "x", root: 9999 });
  send({ t: "navigate", to: "back", root: 9999 });
  send({ t: "menuitem", number: 12, root: 9999 });
  assert.deepEqual(heard, []);
  // A key of none is everyone's.
  send({ t: "key", key: "y" });
  assert.deepEqual(heard, ["a y", "b y", "c y", "app y"]);
});

test("what a window tells of itself reaches the listeners in it, and one that comes late", async () => {
  const kit = await load();
  const heard = [];
  let hearLate = {};
  const Content = ({ id }) => {
    const surface = useContext(kit.SurfaceContext);
    useEffect(() => kit.addWindowSignalListener(({ kind, ms, isConfirmed }) => heard.push([id, kind, ms, isConfirmed]), surface), [surface]);
    hearLate[id] = () => {
      const late = [];
      kit.addWindowSignalListener(({ kind, ms }) => late.push([kind, ms]), surface)();
      return late;
    };
    return null;
  };
  const { App, set } = appOf(kit, [], (id) => h(Content, { id }));
  await show(kit, h(App));
  send({ t: "windowshown", root: rootOf("a"), ms: 10.5, shown: "display" });
  send({ t: "windowshown", root: rootOf("b"), ms: 20, shown: "sent" });
  send({ t: "windowfocus", root: rootOf("b"), on: true, ms: 21 });
  assert.deepEqual(heard.splice(0), [["a", "shown", 10.5, true], ["b", "shown", 20, false], ["b", "focus", 21, true]]);
  assert.deepEqual([hearLate.a(), hearLate.b(), hearLate.c()], [[["shown", 10.5]], [["shown", 20], ["focus", 21]], []]);
  send({ t: "windowfocus", root: rootOf("b"), on: false, ms: 30 });
  assert.deepEqual([heard.splice(0), hearLate.b()], [[["b", "blur", 30, true]], [["shown", 20]]]);
  // Of a window that is gone: no one's. One that opens after it has heard nothing yet.
  const gone = rootOf("b");
  await set(["a", "c"]);
  send({ t: "windowfocus", root: gone, on: true, ms: 40 });
  await set(["a", "b", "c"]);
  assert.deepEqual([heard, hearLate.b()], [[], []]);
});

test("onShown: each window once, and one that takes over an open window for itself", async () => {
  const kit = await load();
  const heard = [];
  const element = (id, key, name = key) => h(kit.Window, { key, id, title: id, onClose() {}, onShown: () => { heard.push(name); if (name === "fails") throw new Error("no"); } }, h("view", {}));
  const shown = (id) => send({ t: "windowshown", root: rootOf(id), ms: 1, shown: "display" });
  await show(kit, [element("a", "first"), element("b", "second")]);
  assert.deepEqual(heard, [], "not at the commit");
  shown("b");
  assert.deepEqual(heard.splice(0), ["second"]);
  // The keyboard's coming and going is another matter, and a render with another function tells nothing.
  send({ t: "windowfocus", root: rootOf("b"), on: true, ms: 2 });
  await show(kit, [element("a", "first", "first, later"), element("b", "second")]);
  assert.deepEqual(heard, []);
  shown("a");
  assert.deepEqual(heard.splice(0), ["first, later"]);
  // Another request in the same window, with its `id`: what the one before heard is not its own.
  const before = rootOf("b");
  await show(kit, [element("a", "first"), element("b", "third")]);
  assert.notEqual(rootOf("b"), before);
  assert.deepEqual(heard, []);
  send({ t: "windowshown", root: before, ms: 3, shown: "display" });
  assert.deepEqual(heard, []);
  shown("b");
  assert.deepEqual(heard.splice(0), ["third"]);
  // Hidden and shown again.
  const c = (isShown) => h(kit.Window, { key: "c", id: "c", title: "c", isShown, onClose() {}, onShown: () => heard.push("c") });
  await show(kit, [c(true)]);
  shown("c");
  await show(kit, [c(false)]);
  await show(kit, [c(true)]);
  assert.deepEqual(heard, ["c"]);
  shown("c");
  assert.deepEqual(heard.splice(0), ["c", "c"]);
  // One that fails is in the log, and the events go on.
  await show(kit, [element("a", "fails"), element("b", "goes on")]);
  shown("a"); shown("b");
  assert.deepEqual([heard, lines.length], [["fails", "goes on"], 1]);
});

test("mayConfirm: the answer is the input's own, while its handlers run", async () => {
  const kit = await load();
  const said = [];
  const ask = () => { said.push(kit.mayConfirm()); };
  const Content = () => {
    const surface = useContext(kit.SurfaceContext);
    useEffect(() => kit.addKeyListener(ask, surface), [surface]);
    return h("view", {
      onPress: ask, onDoublePress: ask, onLongPress: ask, onSubmit: ask, onKeyDown: ask, onRowAction: ask, onHoverChange: ask, onContextMenu: ask, onTrack: ask,
      accessibleActions: [{ name: "Open", onInvoke: ask }],
    });
  };
  const { App } = appOf(kit, [], () => h(Content));
  await show(kit, h(App));
  const id = children.get(rootOf("b"))[0];
  const presses = [
    { t: "press", id }, { t: "dpress", id }, { t: "longpress", id }, { t: "submit", id, v: "x", seq: 1 }, { t: "keydown", id, key: "Enter" },
    { t: "row", id, key: "r", action: 1 }, { t: "action", id, n: 0 }, { t: "track", id, phase: "up" }, { t: "key", key: "Enter", root: rootOf("b") },
  ];
  for (const e of presses) send(e);
  assert.deepEqual([said.splice(0), lines], [presses.map(() => true), []]);
  for (const e of presses) send({ ...e, early: "focus" });
  assert.deepEqual(said.splice(0), presses.map(() => false));
  assert.equal(lines.length, presses.length);
  // The line names the window and the moment, once for an input.
  lines.length = 0;
  for (const [early, window] of [["shown", "a"], ["focus", "b"], ["repeat", "c"]]) send({ t: "press", id: children.get(rootOf(window))[0], early });
  const says = [/window "a".*first on the screen/, /window "b".*got the keyboard/, /window "c".*held key/];
  assert.equal(lines.length, 3);
  says.forEach((r, i) => assert.match(lines[i], r));
  // The next input is judged by itself.
  said.length = lines.length = 0;
  send({ t: "press", id });
  assert.deepEqual([said.splice(0), lines], [[true], []]);
  // No press and no key, and nothing at all.
  send({ t: "hover", id, on: true });
  send({ t: "context", id, x: 1, y: 1 });
  send({ t: "track", id, phase: "down" });
  send({ t: "track", id, phase: "up", canceled: true });
  ask();
  assert.deepEqual([said.splice(0), lines.length], [[false, false, false, false, false], 5]);
  assert.match(lines[4], /outside of a press or a key/);
});

test("mayConfirm: not after an await, nor in no <Window>; the choice in a system's menu is a press", async () => {
  const kit = await load();
  const said = [];
  const late = async () => { said.push(kit.mayConfirm()); await undefined; said.push(kit.mayConfirm()); };
  await show(kit, h(kit.Window, { id: "a", title: "A", onClose() {} }, h("view", { onPress: late })));
  send({ t: "press", id: children.get(rootOf("a"))[0] });
  await turns();
  assert.deepEqual(said.splice(0), [true, false]);
  let chosen;
  for (const early of [undefined, "shown"]) {
    kit.native.openSystemMenu({ entries: [], place: { x: 0, y: 0 } }, () => { chosen = kit.mayConfirm(); });
    send({ t: "system-menu-closed", id: requests.findLast((r) => r.op === "system-menu").id, value: "x", early });
    assert.equal(chosen, !early);
  }
  const alone = await load();
  await show(alone, h("view", { onPress: () => said.push(alone.mayConfirm()) }));
  send({ t: "press", id: top[0] });
  assert.deepEqual(said, [false]);
  assert.match(lines.at(-1), /in no <Window>/);
});

test("each window publishes its own commands", async () => {
  const kit = await load();
  const docs = { a: ["one"], b: ["two"], c: ["one"] };
  const publish = {};
  const Content = ({ id }) => {
    const surface = useContext(kit.SurfaceContext);
    useLayoutEffect(() => (publish[id] = () => kit.native.publishCommands(() => docs[id], surface))(), [surface]);
    return null;
  };
  const { App, set } = appOf(kit, [], (id) => h(Content, { id }));
  await show(kit, h(App));
  const sent = () => batches.splice(0).flatMap((x) => x.ops).filter(([op]) => op === "cm").map(([, doc, root]) => [doc[0], root]);
  const [a, b, c] = ["a", "b", "c"].map(rootOf);
  assert.deepEqual(sent(), [["one", a], ["two", b], ["one", c]], "all in one batch, the same text too");
  docs.b = ["three"];
  publish.a(); publish.b();
  await turns();
  assert.deepEqual(sent(), [["three", b]], "only what changed");
  // One published in no window, and one of a window that has gone.
  kit.native.publishCommands(() => ["app"]);
  publish.c();
  await set(["a", "b"]);
  assert.deepEqual(sent(), [["app", undefined]]);
});

test("a launch is answered with the window that its handler names, opens or leaves to be found", async () => {
  const kit = await load();
  const { App, set } = appOf(kit, []);
  await show(kit, h(App));
  requests.length = 0;
  const answers = async (handler, { ask = 3, during, ...launch } = { kind: "open", paths: ["/a"] }) => {
    const off = kit.onLaunch(handler);
    send({ t: "launch", ask, ...launch });
    await during?.();
    await turns();
    off();
    return requests.splice(0).map(({ op, ask: of, ...rest }) => (assert.deepEqual([op, of], ["launched", ask]), rest));
  };
  assert.deepEqual(await answers(() => "b"), [{ root: rootOf("b") }], "one that is open");
  assert.deepEqual(await answers(() => "later"), [{ window: "later" }], "one that is not there yet");
  assert.deepEqual(await answers(() => false), [{ refused: true }]);
  assert.deepEqual(await answers(() => undefined), [{}], "nothing has changed");
  // What it opened, in its own turn or after waiting for something.
  assert.deepEqual(await answers(() => void set(["a", "b", "c", "d"])), [{ root: rootOf("d") }]);
  assert.deepEqual(await answers(async () => { await Promise.resolve(); void set(["a", "b", "c", "d", "e"]); }), [{ root: rootOf("e") }]);
  assert.deepEqual(await answers(async () => "a"), [{ root: rootOf("a") }]);
  // One that fails says nothing.
  assert.deepEqual([await answers(async () => { throw new Error("gone"); }), await answers(() => { throw new Error("gone"); })], [[{}], [{}]]);
  assert.equal(lines.filter((line) => line.includes("an onLaunch handler failed: Error: gone")).length, 2);
  // Two at once: each its own answer, the first one last.
  const finish = {};
  const off = kit.onLaunch(({ paths: [path] }) => new Promise((done) => (finish[path] = done)));
  for (const [ask, path] of [[4, "/a"], [5, "/b"]]) send({ t: "launch", kind: "open", paths: [path], ask });
  finish["/b"]("b");
  await turns();
  finish["/a"]("a");
  await turns();
  off();
  assert.deepEqual(requests.splice(0), [{ op: "launched", ask: 5, root: rootOf("b") }, { op: "launched", ask: 4, root: rootOf("a") }]);
  // An app that takes none is not waited for. One that takes them only now answers all the same.
  send({ t: "launch", kind: "open", paths: ["/a"], ask: 6 });
  await turns();
  assert.deepEqual(requests.splice(0), [{ op: "launched", ask: 6 }]);
  const late = kit.onLaunch(() => "a");
  await turns();
  assert.deepEqual(requests.splice(0), [{ op: "launched", ask: 6, root: rootOf("a") }]);
  // One that only shows the app asks nothing.
  send({ t: "launch", kind: "activate" });
  await turns();
  late();
  assert.deepEqual(requests, []);
});

test("the window that a launch is answered with is the one open under that id then, and no later one (T1715)", async () => {
  const kit = await load();
  const { App, set } = appOf(kit, []);
  await show(kit, h(App));
  requests.length = 0;
  let finish;
  const off = kit.onLaunch(() => new Promise((done) => (finish = done)));
  let ask = 20;
  /** `during` comes between the answer and the turn in which it is sent. */
  const answered = async (said, during) => {
    send({ t: "launch", kind: "open", paths: ["/a"], ask: ++ask });
    await turns();
    finish(said);
    await turns(1);
    await during();
    await turns();
    return requests.splice(0).map(({ op, ask: of, ...rest }) => (assert.deepEqual([op, of], ["launched", ask]), rest));
  };
  assert.deepEqual(await answered("b", () => {}), [{ root: rootOf("b") }], "it is still there");
  const first = rootOf("b");
  // The person closes it, and the app opens another of the same id, for something else.
  const closed = () => { kit.instantly(() => set(["a", "c"])); };
  assert.deepEqual(await answered("b", () => { closed(); kit.instantly(() => set(["a", "c", "b"])); }), [{ refused: true }], "another has the id by then");
  assert.notEqual(rootOf("b"), first);
  assert.deepEqual(await answered("b", closed), [{ refused: true }], "none has it by then");
  assert.deepEqual(await answered("b", () => { kit.instantly(() => set(["a", "c", "b"])); }), [{ root: rootOf("b") }], "it was not there yet: the first that opens with it");
  assert.deepEqual(await answered("d", () => {}), [{ window: "d" }], "nor is it yet: left to the backend");
  off();
});

test("a launch is never answered unasked with a window that belongs to another", async () => {
  const kit = await load();
  // As an app that shows file dialogs for others: each over the window that asked.
  const { App, set } = appOf(kit, [], () => null, (id) => (id.startsWith("dialog") ? { parent: { handle: "asked" } } : {}));
  await show(kit, h(App));
  requests.length = 0;
  const answers = async (handler) => {
    const off = kit.onLaunch(handler);
    send({ t: "launch", kind: "open", paths: ["/a"], ask: 7 });
    await turns();
    off();
    return requests.splice(0);
  };
  assert.deepEqual(await answers(() => void set(["a", "b", "c", "dialog1"])), [{ op: "launched", ask: 7 }], "the one used last is left to the backend");
  assert.deepEqual(await answers(() => void set(["a", "b", "c", "dialog1", "d", "dialog2"])), [{ op: "launched", ask: 7, root: rootOf("d") }], "the app's own beside it");
  assert.deepEqual(await answers(() => "dialog1"), [{ op: "launched", ask: 7, root: rootOf("dialog1") }], "named, it is the answer");
  assert.deepEqual(await answers(() => (void set(["a", "dialog3"]), "dialog3")), [{ op: "launched", ask: 7, root: rootOf("dialog3") }], "named as it opens");
});

test("a window is brought forward by its id", async () => {
  const kit = await load();
  const { App } = appOf(kit, []);
  await show(kit, h(App));
  requests.length = 0;
  assert.deepEqual([kit.bringForward("a"), kit.bringForward("gone")], [true, false]);
  await turns();
  assert.deepEqual(requests.splice(0), [{ op: "bringForward", root: rootOf("a") }]);
});

test("Close Window is asked of the window it is in", async () => {
  const kit = await load();
  const closes = {};
  const Content = ({ id }) => { closes[id] = useContext(kit.WindowActionsContext).close; return null; };
  const { App } = appOf(kit, [], (id) => h(Content, { id }));
  await show(kit, h(App));
  closes.b();
  closes.a();
  assert.deepEqual(requests, [{ op: "closeWindow", root: rootOf("b") }, { op: "closeWindow", root: rootOf("a") }]);
});

test("the window a visible start opened is the first <Window>'s, and goes when the app shows none", async () => {
  const kit = await load();
  await show(kit, null);
  assert.deepEqual(requests, [], "it waits for one");
  await show(kit, h(kit.Window, { id: "a", isShown: false, onClose() {} }));
  assert.deepEqual(requests, [{ op: "window", open: false }]);
  await show(kit, h(kit.Window, { id: "a", isShown: true, onClose() {} }));
  assert.deepEqual([names(), requests.length], [["a"], 1]);
});

test("closed before any <Window> had it: the first of the commit is told, and the others open", async () => {
  const kit = await load();
  const seen = [];
  const { App } = appOf(kit, seen);
  kit.render(h(App));
  send({ t: "windowclosed" });
  await turns();
  assert.deepEqual([seen, names()], [["close a"], ["b", "c"]]);
  assert.ok(!after.some((ids) => ids.includes("a")), "its window was never asked for");
});

test("an app that ends with its last window: the others close as in any app, and their handlers are called", async () => {
  const kit = await load({ env: {} });
  const seen = [];
  const { App, set } = appOf(kit, seen);
  await show(kit, h(App));
  send({ t: "windowclosed", root: rootOf("a") });
  await turns();
  assert.deepEqual([seen, names()], [["close a"], ["b", "c"]]);
  await set([]);
  assert.deepEqual([names(), requests], [[], []], "it asks for no window to close: the backend keeps the one used last");
});

test("an element in no <Window> is said once there are two", async () => {
  const kit = await load();
  const of = (...ids) => [h("view", { key: 0 }), ...ids.map((id) => h(kit.Window, { key: id, id, onClose() {} }))];
  await show(kit, of("a"));
  assert.deepEqual(lines, []);
  await show(kit, of("a", "b"));
  await show(kit, of("a", "b", "c"));
  assert.equal(lines.length, 1, lines.join(""));
  assert.match(lines[0], /in no <Window>/);
});

test("a start's own --size is of the window that opens alone, for as long as it is there", async () => {
  const kit = await load({ env: { KIT_RUNS_WITHOUT_WINDOW: "1", KIT_SIZE_ASKED: "1" } });
  const size = { width: 640, height: 480 };
  const window = (id, title) => h(kit.Window, { key: id, id, title, initialContentSize: size, size, shouldAnimateResize: true, onClose() {} });
  await show(kit, window("a"));
  await show(kit, [window("a", "A"), window("b", "B")]);
  assert.deepEqual(top.map((n) => props.get(n).window), [
    { id: "a", title: "A", restorable: false },
    { id: "b", title: "B", size: [640, 480], should_animate_resize: true, content_size: size, tells_late_size: true },
  ], "the desktop has no say in the size of that one either, and it has in the other's");
});
