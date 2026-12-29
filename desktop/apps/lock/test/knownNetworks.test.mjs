// Which networks the locked screen's menu offers, and that nothing with a name in it is read while the menu is
// closed (T2219). The network service is a stand-in: what is read of it is the test's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const app = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const SYSTEM = `
  export { isUnconnected } from ${JSON.stringify(fileURLToPath(new URL("../../../../kit/packages/system/src/networkState.ts", import.meta.url)))};
  export const network = { state: {} };
  export const now = { state: { kind: "unknown" }, nearby: { kind: "asking" }, read: [] };
  const read = (what, value) => (now.read.push(what), value);
  export const useSystemValue = source => (source ? read("state", now.state) : { kind: "unknown" });
  export const useNearbyNetworks = (_, isLooking) => ({ nearby: isLooking ? read("nearby", now.nearby) : { kind: "asking" } });`;
await build({
  stdin: {
    contents: `
      export { useKnownNetworks } from "./src/useKnownNetworks.ts";
      export { now } from "@rouge-kit/system";`,
    resolveDir: app, loader: "ts",
  },
  outfile: join(dir, "known.mjs"), bundle: true, platform: "node", format: "esm", logLevel: "error",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{ name: "stand-in", setup: b => {
    b.onResolve({ filter: /^@rouge-kit\/system$/ }, ({ path }) => ({ path, namespace: "stand-in" }));
    b.onLoad({ filter: /.*/, namespace: "stand-in" }, () => ({ contents: SYSTEM, loader: "js", resolveDir: app }));
  } }],
});
const { now, useKnownNetworks } = await import(pathToFileURL(join(dir, "known.mjs")).href);

const of = (text, more) => ({ name: { text, bytes: text }, security: "password", bars: 2, savedId: text, hasWrongPassword: false, ...more });
const stateOf = (wifi, cable = "unplugged") => ({ kind: "value", value: { cable, wifi: { isOn: true, ...wifi } } });
const list = (...networks) => ({ kind: "list", networks, isLooking: false, isComplete: true });

/** The menu's list. `now`: with that read of the service, open or not. */
function known(t) {
  let saw;
  const Menu = ({ isOpen }) => { saw = useKnownNetworks(isOpen); };
  let r;
  t.after(() => act(() => r.unmount()));
  return (state, nearby, isOpen = true) => {
    Object.assign(now, { state, nearby, read: [] });
    act(() => { r ? r.update(h(Menu, { isOpen })) : r = create(h(Menu, { isOpen })); });
    return { look: saw.look, rows: saw.rows.map(row => `${row.name.text}${row.isJoined ? " joined" : ""}${row.isGone ? " gone" : ""}`) };
  };
}

test("the saved ones near by and the one that it is on, with none that wants a password", t => {
  const see = known(t);
  const nearby = list(of("Harbor"), of("Lantern"), of("Stranger", { savedId: undefined }), of("Changed", { hasWrongPassword: true }));
  assert.deepEqual(see(stateOf({ joined: of("Lantern") }), nearby), { look: "done", rows: ["Lantern joined", "Harbor"] });
});

test("one with no password is offered only while the computer is on no network and on its way to none", t => {
  const nearby = list(of("Harbor"), of("Airport", { security: "open" }));
  for (const [state, want] of [
    [stateOf({}), ["Harbor", "Airport"]],
    [stateOf({ joined: of("Harbor") }), ["Harbor joined"]],
    [stateOf({ joining: of("Harbor") }), ["Harbor"]],
    [stateOf({}, "joined"), ["Harbor"]],
    [stateOf({}, "joining"), ["Harbor", "Airport"]],
    [stateOf({ joined: of("Airport", { security: "open" }) }), ["Airport joined", "Harbor"]],
  ]) {
    assert.deepEqual(known(t)(state, nearby).rows, want, JSON.stringify(state));
  }
});

test("what is not to be joined any more stays in its place, and is gone", t => {
  const see = known(t);
  const [harbor, airport, lantern] = [of("Harbor", { bars: 3 }), of("Airport", { security: "open" }), of("Lantern", { bars: 1 })];
  assert.deepEqual(see(stateOf({}), list(harbor, airport, lantern)).rows, ["Harbor", "Airport", "Lantern"]);
  assert.deepEqual(see(stateOf({ joining: harbor }), list(harbor, airport, lantern)).rows, ["Harbor", "Airport gone", "Lantern"]);
  assert.deepEqual(see(stateOf({}), list({ ...harbor, hasWrongPassword: true }, airport, lantern)).rows, ["Harbor gone", "Airport", "Lantern"]);
});

test("closed, neither the state nor the list is read, and nothing of them is kept", t => {
  const see = known(t);
  const [state, nearby] = [stateOf({ joined: of("Harbor") }), list(of("Harbor"), of("Lantern"))];
  assert.deepEqual([see(state, nearby, false).rows, now.read], [[], []]);
  assert.equal(see(state, nearby).rows.length, 2);
  assert.deepEqual([see(state, nearby, false).rows, now.read], [[], []]);
  // Opened again it begins anew: nothing of the last time is there as gone.
  assert.deepEqual(see(state, list(of("Lantern"))).rows, ["Harbor joined", "Lantern"]);
});

test("a look that is not over, one that is and one that failed are three things", t => {
  const see = known(t);
  assert.deepEqual(see({ kind: "unknown" }, list(of("Harbor"))), { look: "looking", rows: [] });
  assert.deepEqual(see(stateOf({}), { kind: "asking" }), { look: "looking", rows: [] });
  assert.deepEqual(see(stateOf({}), { ...list(), isLooking: true }), { look: "looking", rows: [] });
  assert.deepEqual(see(stateOf({}), list()), { look: "done", rows: [] });
  assert.deepEqual(see(stateOf({}), { kind: "ended", reason: "notRunning" }), { look: "failed", rows: [] });
});
