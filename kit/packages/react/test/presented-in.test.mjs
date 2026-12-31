// `presentedIn` (src/reconciler.ts; T1713): one window's own answer to "has it shown the change?". The
// question goes with the batch of the change, about the window that has that `id` then, and nothing but
// the backend's answer for it, that window's end or the caller's signal answers it. The package is
// compiled with esbuild and runs against a fake native host, as in windows.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
const outfile = join(dir, "kit.mjs");
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile, bundle: true, platform: "node", format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});

let send;
const batches = [];
globalThis.__kitHost = {
  connect(cb) { send = (e) => cb(JSON.stringify(e)); },
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
const kit = await import(pathToFileURL(outfile).href);
delete process.env.KIT_RUNS_WITHOUT_WINDOW;

const turns = async (n = 20) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
/** The answer so far: undefined while it waits. */
const soFar = async (p) => { await turns(); return Promise.race([p, Promise.resolve(undefined)]); };
const asks = (from = 0) => batches.slice(from).flatMap((b) => b.ops).filter((o) => o[0] === "pi");
const windowOps = () => batches.flatMap((b) => b.ops).filter((o) => o[0] === "c" && o[2] === "window");

let set;
let setSurface;
const Surface = () => {
  const [isThere, setIsThere] = useState(false);
  setSurface = setIsThere;
  return isThere ? h(kit.ShellSurface, { name: "bar", level: "top" }) : null;
};
const App = () => {
  const [state, setState] = useState({ ids: ["a", "b"], round: 0, key: "" });
  set = setState;
  return state.ids.map((id) => h(kit.Window, { key: id + state.key, id, title: id, onClose() {} }, h("text", {}, `${id} ${state.round}`)));
};
kit.render(h(Fragment, {}, h(App), h(Surface)));
await turns();
/** The element of the newest window with this id. */
const elementOf = (id) => windowOps().filter((o) => o[3].window.id === id).at(-1)[1];
const reset = async () => { set({ ids: ["a", "b"], round: 0, key: "" }); await turns(); };

for (const [name, isFirst] of [["before", true], ["after", false]]) {
  test(`asked ${name} the change, it goes in the change's own batch and is that window's`, async () => {
    const from = batches.length;
    const change = () => set((s) => ({ ...s, round: s.round + 1 }));
    if (!isFirst) change();
    const shown = kit.presentedIn("b");
    if (isFirst) change();
    await turns();
    const [ask] = asks(from);
    assert.equal(asks(from).length, 1);
    assert.equal(ask[1], elementOf("b"));
    const at = batches.findIndex((b, i) => i >= from && b.ops.some((o) => o[0] === "pi"));
    assert.ok(batches.slice(from, at + 1).some((b) => b.ops.some((o) => o[0] === "t" || o[0] === "u")), "the change is sent by then");
    assert.equal(await soFar(shown), undefined);
    send({ t: "presentedin", ask: ask[2], shown: true });
    assert.deepEqual(await shown, { isShown: true });
  });
}

test("each of two windows changed at once has an answer of its own, in any order", async () => {
  const from = batches.length;
  const [a, b] = [kit.presentedIn("a"), kit.presentedIn("b")];
  set((s) => ({ ...s, round: s.round + 1 }));
  await turns();
  const of = (id) => asks(from).find((o) => o[1] === elementOf(id))[2];
  send({ t: "presentedin", ask: of("b"), shown: true });
  assert.deepEqual(await b, { isShown: true });
  assert.equal(await soFar(a), undefined, "the other's frame does not answer it");
  send({ t: "presentedin", ask: of("a"), shown: true });
  assert.deepEqual(await a, { isShown: true });
});

test("a window that the change opens is the one that is meant", async () => {
  const from = batches.length;
  const shown = kit.presentedIn("new");
  set((s) => ({ ...s, ids: ["a", "b", "new"] }));
  await turns();
  assert.deepEqual(asks(from).map((o) => o[1]), [elementOf("new")]);
  send({ t: "presentedin", ask: asks(from)[0][2], shown: true });
  assert.deepEqual(await shown, { isShown: true });
  await reset();
});

test("no window has that id once the change is made: not shown, and nothing is asked", async () => {
  const from = batches.length;
  const [never, gone] = [kit.presentedIn("nobody"), kit.presentedIn("b")];
  set((s) => ({ ...s, ids: ["a"] }));
  assert.deepEqual(await never, { isShown: false });
  assert.deepEqual(await gone, { isShown: false });
  assert.deepEqual(asks(from), []);
  await reset();
});

test("a window that goes first has not shown it, and a later one of its id does not answer", async () => {
  const from = batches.length;
  const shown = kit.presentedIn("b");
  await turns();
  const [[, , ask]] = asks(from);
  set((s) => ({ ...s, key: "again" }));
  assert.deepEqual(await soFar(shown), { isShown: false });
  // The backend's own answer, late: nobody waits.
  send({ t: "presentedin", ask, shown: true });
  assert.deepEqual(await shown, { isShown: false });
  await reset();
});

test("the backend says that the window went", async () => {
  const from = batches.length;
  const shown = kit.presentedIn("a");
  await turns();
  send({ t: "presentedin", ask: asks(from)[0][2], shown: false });
  assert.deepEqual(await shown, { isShown: false });
});

test("a signal ends the wait: before it, in the turn of the call, and while it waits", async () => {
  const from = batches.length;
  assert.deepEqual(await kit.presentedIn("a", { signal: AbortSignal.abort() }), { isShown: false });
  const early = new AbortController();
  const first = kit.presentedIn("a", { signal: early.signal });
  early.abort();
  assert.deepEqual(await first, { isShown: false });
  await turns();
  assert.deepEqual(asks(from), [], "neither was asked");
  const late = new AbortController();
  const second = kit.presentedIn("a", { signal: late.signal });
  assert.equal(await soFar(second), undefined);
  late.abort();
  assert.deepEqual(await second, { isShown: false });
  send({ t: "presentedin", ask: asks(from)[0][2], shown: true });
  // An abort after the answer changes nothing.
  const done = new AbortController();
  const third = kit.presentedIn("a", { signal: done.signal });
  await turns();
  send({ t: "presentedin", ask: asks(from)[1][2], shown: true });
  done.abort();
  assert.deepEqual(await third, { isShown: true });
});

test("behind another change that is due first, it still goes with its own turn's change", async () => {
  const from = batches.length;
  set((s) => ({ ...s, round: 100 }));
  await null;
  const shown = kit.presentedIn("a");
  set((s) => ({ ...s, round: 101 }));
  await turns();
  const [ask] = asks(from);
  const at = batches.findIndex((b) => b.ops.includes(ask));
  assert.ok(batches.slice(from, at + 1).some((b) => JSON.stringify(b.ops).includes("a 101")), "what it waits for is sent by then");
  assert.ok(!batches.slice(at + 1).some((b) => JSON.stringify(b.ops).includes("a 101")));
  send({ t: "presentedin", ask: ask[2], shown: true });
  assert.deepEqual(await shown, { isShown: true });
});

const handedAsks = (from) => batches.slice(from).flatMap((b) => b.ops).filter((o) => o[0] === "hd");

test("whether every shell surface has handed its picture over goes with the change, and is answered once", async () => {
  const from = batches.length;
  const handed = kit.surfacesHanded();
  set((s) => ({ ...s, round: s.round + 1 }));
  await turns();
  const [[, ask]] = handedAsks(from);
  assert.equal(handedAsks(from).length, 1);
  const at = batches.findIndex((b, i) => i >= from && b.ops.some((o) => o[0] === "hd"));
  assert.ok(batches.slice(from, at + 1).some((b) => b.ops.some((o) => o[0] === "t" || o[0] === "u")), "the change is sent by then");
  send({ t: "handed", ask: ask + 1000, handed: true });
  assert.equal(await soFar(handed), undefined, "another's answer is not its");
  send({ t: "handed", ask, handed: true });
  assert.deepEqual(await handed, { isHanded: true });
});

test("asked with nothing left to change it is sent, and a surface that went is a no", async () => {
  const from = batches.length;
  const handed = kit.surfacesHanded();
  await turns();
  send({ t: "handed", ask: handedAsks(from)[0][1], handed: false });
  assert.deepEqual(await handed, { isHanded: false });
  await new Promise((r) => setTimeout(r, 100));
  assert.equal(handedAsks(from).length, 1, "with no shell surface a no is told at once");
});

const pause = (ms) => new Promise((r) => setTimeout(r, ms));
/** The number of the newest `hd` since `from`, once there are `count` of them. */
const handedAsk = async (from, count) => {
  for (let i = 0; i < 100 && handedAsks(from).length < count; i++) await pause(5);
  assert.equal(handedAsks(from).length, count);
  return handedAsks(from)[count - 1][1];
};
/** With a shell surface mounted: a call that waits, and where its batches begin. */
const askedWithASurface = async () => {
  setSurface(true);
  await turns();
  const from = batches.length;
  return [from, kit.surfacesHanded()];
};

test("a no of a surface that is there is asked again after a pause, until a yes", async () => {
  const [from, handed] = await askedWithASurface();
  send({ t: "handed", ask: await handedAsk(from, 1), handed: false });
  await turns();
  assert.equal(handedAsks(from).length, 1, "not before the pause");
  send({ t: "handed", ask: await handedAsk(from, 2), handed: true });
  assert.deepEqual(await handed, { isHanded: true });
  await pause(100);
  assert.equal(handedAsks(from).length, 2);
  setSurface(false);
});

test("a no to the end stays a no, after a short time", async () => {
  const [from, handed] = await askedWithASurface();
  const since = performance.now();
  let answer;
  void handed.then((a) => (answer = a));
  let answered = 0;
  while (!answer && performance.now() - since < 2000) {
    for (const [, ask] of handedAsks(from).slice(answered)) {
      answered++;
      send({ t: "handed", ask, handed: false });
    }
    await pause(5);
  }
  assert.deepEqual(answer, { isHanded: false });
  assert.ok(performance.now() - since >= 300 && answered > 2 && answered <= 15, `${answered} asks`);
  await pause(100);
  assert.equal(handedAsks(from).length, answered);
  setSurface(false);
});

test("a surface that is taken down while the call waits is a no, and nothing more is asked", async () => {
  const [from, handed] = await askedWithASurface();
  send({ t: "handed", ask: await handedAsk(from, 1), handed: false });
  setSurface(false);
  assert.deepEqual(await handed, { isHanded: false });
  await pause(100);
  assert.equal(handedAsks(from).length, 1);
});

