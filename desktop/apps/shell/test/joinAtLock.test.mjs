// A saved network that is chosen at the locked screen, and the one word that goes back (T2219). The feed and the
// network service are stand-ins.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const app = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/shell-feed": `
    export const said = [];
    export let chosen;
    export const watchJoin = listener => { chosen = listener; };
    export const sayJoins = (end, number) => said.push(end + " " + number);`,
  "@rouge-kit/system": `
    export { isUnconnected } from ${JSON.stringify(fileURLToPath(new URL("../../../../kit/packages/system/src/networkState.ts", import.meta.url)))};
    export const asked = [];
    export const now = {};
    export const network = {
      saved: async () => { now.whenAsked?.(); return now.saved; },
      stateNow: async () => now.state,
      joinSaved: id => new Promise((end, fail) => asked.push({ id, end, fail })),
    };`,
};
await build({
  stdin: {
    contents: `
      export { joinAtLock } from "./src/joinAtLock.ts";
      export { said, chosen } from "@rouge-kit/shell-feed";
      export { asked, now } from "@rouge-kit/system";`,
    resolveDir: app, loader: "ts",
  },
  outfile: join(dir, "join.mjs"), bundle: true, platform: "node", format: "esm", logLevel: "error",
  plugins: [{ name: "stand-ins", setup: b => {
    b.onResolve({ filter: /^@rouge-kit\/(shell-feed|system)$/ }, ({ path }) => ({ path, namespace: "stand-in" }));
    b.onLoad({ filter: /.*/, namespace: "stand-in" }, ({ path }) => ({ contents: STAND_INS[path], loader: "js", resolveDir: app }));
  } }],
});
const m = await import(pathToFileURL(join(dir, "join.mjs")).href);
m.joinAtLock();

const settled = () => new Promise(setImmediate);
const of = (savedId, more) => ({ savedId, security: "password", isJoinedByItself: true, ...more });
const NOWHERE = { cable: "unplugged", wifi: { isOn: true } };
const at = { a1: 1, b2: 2 };

/** Presses on these, one after the other; the service has saved a1 and b2, and the computer is on no network,
 *  but for `more`. */
async function press(ids, { isLate = () => false, ...more } = {}) {
  m.said.length = m.asked.length = 0;
  Object.assign(m.now, { saved: [of("a1"), of("b2")], state: NOWHERE, whenAsked: undefined }, more);
  ids.forEach(savedId => m.chosen({ savedId, number: at[savedId] ?? 9, isLate }));
  await settled();
  return m.asked.map(a => a.id);
}

test("a network is asked for by its id, and one word says what became of it: done for one that is, and for nothing else", async () => {
  for (const [result, want] of [
    [{ kind: "done", isSaved: true }, "done 1"],
    [{ kind: "notJoined", reason: "wrongPassword" }, "failed 1"],
    [{ kind: "notJoined", reason: "replaced" }, "failed 1"],
    [{ kind: "refused", reason: "notAllowed" }, "failed 1"],
    [{ kind: "unavailable", reason: "notRunning" }, "failed 1"],
    [{ kind: "notKnown" }, "failed 1"],
  ]) {
    assert.deepEqual(await press(["a1"]), ["a1"]);
    assert.deepEqual(m.said, []);
    m.asked[0].end(result);
    await settled();
    assert.deepEqual(m.said, [want], JSON.stringify(result));
  }
  await press(["a1"]);
  m.asked[0].fail(new Error("it broke"));
  await settled();
  assert.deepEqual(m.said, ["failed 1"]);
});

test("of two, each word has the number of its own", async () => {
  assert.deepEqual(await press(["a1", "b2"]), ["a1", "b2"]);
  m.asked[1].end({ kind: "done", isSaved: true });
  await settled();
  m.asked[0].end({ kind: "notJoined", reason: "replaced" });
  await settled();
  assert.deepEqual(m.said, ["done 2", "failed 1"]);
});

test("one that is late is not begun, also where it became so while the service was asked", async () => {
  assert.deepEqual([await press(["a1"], { isLate: () => true }), m.said], [[], ["failed 1"]]);
  let isLate = false;
  assert.deepEqual([await press(["a1"], { isLate: () => isLate, whenAsked: () => { isLate = true; } }), m.said], [[], ["failed 1"]]);
});

test("one with no password is joined only where the computer would do it by itself: on no network, and on its way to none", async () => {
  const open = { security: "open" };
  const joins = async (saved, state) => (await press(["a1"], { saved: saved && [saved], state })).length === 1;
  assert.equal(await joins(of("a1", open), NOWHERE), true);
  assert.equal(await joins(of("a1", open), { cable: "joining", wifi: { isOn: true } }), true);
  for (const [saved, state, why] of [
    [of("a1", open), { cable: "joined", wifi: { isOn: true } }, "on a cable"],
    [of("a1", open), { cable: "none", wifi: { isOn: true, joined: { savedId: "b2" } } }, "on another"],
    [of("a1", open), { cable: "none", wifi: { isOn: true, joining: { savedId: "b2" } } }, "on its way to another"],
    [of("a1", open), undefined, "not known"],
    [of("a1", { ...open, isJoinedByItself: false }), NOWHERE, "the person has turned that off"],
    [of("b2"), NOWHERE, "it is not saved"],
    [undefined, NOWHERE, "the service does not say"],
  ]) {
    assert.equal(await joins(saved, state), false, why);
    assert.deepEqual(m.said, ["failed 1"], why);
  }
  // One that has a password proves by it that it is the saved one.
  assert.equal(await joins(of("a1"), { cable: "joined", wifi: { isOn: true, joined: { savedId: "b2" } } }), true);
});
