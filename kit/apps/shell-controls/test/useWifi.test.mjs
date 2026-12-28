// The question for a network's password, as the controller has it (src/useWifi.ts, T1897): what is
// asked of the network service for each press, and what each end of a join does to the question. The
// service, the password's field and the notice are stand-ins.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as React from "react";
import { act, create as render } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "../..");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/system": `
    export const network = globalThis.wifi.network;
    export const useSystemValue = () => ({ kind: "value", value: { cable: "none", internet: "offline", wifi: { isOn: true } } });
    export const useNearbyNetworks = () => ({ nearby: { kind: "asking" } });`,
  "@rouge-kit/shell-notices": `export const tellJoinFailed = (name) => globalThis.wifi.told.push(name);`,
  "@rouge-kit/react": `
    export const controller = (hook) => hook;
    export const usePassword = () => globalThis.wifi.password;`,
};
await build({
  entryPoints: [join(app, "src/useWifi.ts")],
  outfile: join(dir, "useWifi.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*"],
  plugins: [{
    name: "stand-ins",
    setup: (on) => {
      on.onResolve({ filter: /^@rouge-kit\/(system|shell-notices|react)$/ }, (it) => ({ path: it.path, namespace: "stand-in" }));
      on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});

const row = (name, more) => ({ key: name, name: { text: name, bytes: name }, security: "password", bars: 2, savedId: undefined, hasWrongPassword: false, isJoined: false, isGone: false, ...more });

/** The controller over stand-ins that keep what they were asked. A join ends when the test says. */
async function start() {
  const wifi = {
    asked: [],
    told: [],
    end: undefined,
    password: { isEmpty: true, clear() { this.isEmpty = true; }, focus() { wifi.asked.push("focus"); } },
  };
  const ask = (what) => new Promise((resolve) => { wifi.asked.push(what); wifi.end = resolve; });
  wifi.network = {
    state: {},
    join: (it) => ask(`join ${it.name.text}`),
    joinWithPassword: (it, password) => ask(`${password === wifi.password ? "typed" : "?"} ${it.name.text}`),
    leave: () => ask("leave"),
    setWifi: () => ask("switch"),
  };
  globalThis.wifi = wifi;
  const { useWifi } = await import(`${pathToFileURL(join(dir, "useWifi.mjs")).href}?${Math.random()}`);
  let now;
  const Probe = () => {
    now = useWifi(false);
    return null;
  };
  await act(async () => void render(React.createElement(Probe)));
  const does = (what) => act(async () => what());
  return { wifi, does, now: () => now, ends: (result) => does(() => wifi.end(result)) };
}

test("a network whose password is needed is asked about, and nothing is sent until it is typed", async () => {
  const it = await start();
  await it.does(() => it.now().join(row("Studio")));
  assert.equal(it.now().question.name, "Studio");
  await it.does(() => it.now().question.join());
  assert.deepEqual(it.wifi.asked, ["focus"]);
  assert.equal(it.now().question.refusal, "empty");
  it.wifi.asked.length = 0;
  it.wifi.password.isEmpty = false;
  await it.does(() => it.now().question.join());
  await it.does(() => it.now().question.join());
  assert.deepEqual(it.wifi.asked, ["typed Studio"], "once, with the field's own");
  assert.equal(it.now().question.isJoining, true);
  await it.ends({ kind: "done", isSaved: true });
  assert.equal(it.now().question, undefined);
  assert.deepEqual(it.wifi.told, []);
});

test("a wrong password stays asked, with the keyboard back in its field", async () => {
  const it = await start();
  await it.does(() => it.now().join(row("Old Office", { savedId: "c", hasWrongPassword: true })));
  it.wifi.password.isEmpty = false;
  await it.does(() => it.now().question.join());
  await it.ends({ kind: "notJoined", reason: "wrongPassword" });
  assert.deepEqual([it.now().question.refusal, it.now().question.isJoining, it.wifi.told, it.wifi.password.isEmpty], ["wrong", false, [], true]);
  assert.deepEqual(it.wifi.asked, ["typed Old Office", "focus"]);
});

test("any other end of the join closes the question, and a failure is told", async () => {
  for (const [result, told] of [
    [{ kind: "notJoined", reason: "outOfReach" }, ["Studio"]],
    [{ kind: "unavailable", reason: "off" }, ["Studio"]],
    [{ kind: "refused", reason: "full" }, ["Studio"]],
    [{ kind: "notJoined", reason: "replaced" }, []],
    [{ kind: "notKnown" }, []],
  ]) {
    const it = await start();
    await it.does(() => it.now().join(row("Studio")));
    it.wifi.password.isEmpty = false;
    await it.does(() => it.now().question.join());
    await it.ends(result);
    assert.deepEqual([it.now().question, it.wifi.told], [undefined, told], result.kind);
  }
});

test("cancel gives up a join under way, and its end is nothing", async () => {
  const it = await start();
  await it.does(() => it.now().join(row("Studio")));
  await it.does(() => it.now().question.cancel());
  assert.deepEqual(it.wifi.asked, [], "nothing to give up before the join");
  await it.does(() => it.now().join(row("Studio")));
  it.wifi.password.isEmpty = false;
  await it.does(() => it.now().question.join());
  const join = it.wifi.end;
  await it.does(() => it.now().question.cancel());
  assert.deepEqual(it.wifi.asked, ["typed Studio", "leave"]);
  assert.equal(it.now().question, undefined);
  await it.does(() => join({ kind: "notJoined", reason: "outOfReach" }));
  assert.deepEqual([it.now().question, it.wifi.told], [undefined, []]);
});

test("a network that needs no password is joined at once, and the question goes", async () => {
  const it = await start();
  await it.does(() => it.now().join(row("Studio")));
  await it.does(() => it.now().join(row("Cafe", { security: "open" })));
  assert.equal(it.now().question, undefined);
  assert.deepEqual(it.wifi.asked, ["join Cafe"]);
});

test("each press that asks is an opening of its own, also for the same network", async () => {
  const it = await start();
  await it.does(() => it.now().join(row("Studio")));
  const first = it.now().question.opening;
  await it.does(() => it.now().question.join());
  assert.equal(it.now().question.opening, first, "a try that was refused is the same opening");
  await it.does(() => it.now().join(row("Studio")));
  const again = it.now().question.opening;
  await it.does(() => it.now().join(row("Office")));
  assert.equal(new Set([first, again, it.now().question.opening]).size, 3);
});
