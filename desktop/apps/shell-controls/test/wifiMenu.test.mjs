// What the Wi-Fi menu lists in each state (src/wifiMenu.ts, T1897), and that nothing but what is
// on screen holds a network's name: not an entry's value, which becomes its element's id and so
// stands in the inspect tree and in a check's output, and nothing that could write a log.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  entryPoints: [join(app, "src/wifiMenu.ts")],
  outfile: join(dir, "wifiMenu.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { wifiEntries, wifiPick } = await import(pathToFileURL(join(dir, "wifiMenu.mjs")).href);

const NAME = "Zebra Crossing";
const row = { key: NAME, name: { text: NAME, bytes: "WmVicmE=" }, security: "open", bars: 2, savedId: undefined, hasWrongPassword: false, isJoined: false, isGone: false };
const controller = (more) => ({ shown: { kind: "notJoined" }, isOn: true, rows: [row], isBusy: false, failure: undefined, setOn: () => {}, join: () => {}, ...more });
const none = { isOffered: false, open: () => {} };
const offered = { isOffered: true, open: () => {} };
const first = (more) => wifiEntries(controller(more), none)[0];

test("the switch is as Wi-Fi is, held by a switch of the computer's, or not there", () => {
  assert.deepEqual([first({}).isSwitchedOn, !!first({}).isDisabled], [true, false]);
  assert.deepEqual([first({ isOn: false, shown: { kind: "off" }, rows: [] }).isSwitchedOn], [false]);
  const held = first({ isOn: false, shown: { kind: "heldOff" }, rows: [] });
  assert.deepEqual([held.isSwitchedOn, held.isDisabled], [false, true]);
  const unknown = wifiEntries(controller({ isOn: undefined, shown: { kind: "unknown" }, rows: [] }), none);
  assert.ok(unknown.every((e) => e.isSwitchedOn === undefined));
});

test("turned off, nothing that was true of the network stays under the switch", () => {
  const off = wifiEntries(controller({ isOn: false, shown: { kind: "joined", name: NAME, bars: 2, internet: "none" }, rows: [] }), none);
  assert.equal(off.length, 1);
});

test("the switch asks for the other way", () => {
  const asked = [];
  wifiPick(controller({ setOn: (isOn) => asked.push(isOn) }), none)("switch");
  wifiPick(controller({ isOn: false, setOn: (isOn) => asked.push(isOn) }), none)("switch");
  assert.deepEqual(asked, [false, true]);
});

test("no entry's value holds a network's name, and nothing of Wi-Fi writes a log", () => {
  const entries = wifiEntries(controller({ failure: { kind: "join", name: NAME } }), none);
  assert.ok(entries.some((e) => String(e.label).includes(NAME)));
  for (const e of entries) {
    assert.ok(!String(e.value ?? "").includes(NAME) && !String(e.value ?? "").includes(row.name.bytes), "a name in a value");
  }
  const sources = ["../desktop/apps/shell-controls/src/useWifi.ts", "../desktop/apps/shell-controls/src/wifiModel.ts", "../desktop/apps/shell-controls/src/wifiMenu.ts",
    "../desktop/apps/shell-controls/src/wifiTile.tsx", "../desktop/apps/shell-menubar/src/wifiStatus.tsx", "packages/system/src/network.ts", "packages/system/src/networkState.ts"];
  for (const file of sources) {
    assert.doesNotMatch(readFileSync(join(kit, file), "utf8"), /\bconsole\.|process\.std(out|err)/, file);
  }
});

test("the way to Settings ends the menu in every state of it, and only where it is offered", () => {
  const states = [{}, { isOn: false, shown: { kind: "off" }, rows: [] }, { isOn: false, shown: { kind: "heldOff" }, rows: [] },
    { isOn: undefined, shown: { kind: "unknown" }, rows: [] }, { shown: { kind: "cable" } }, { shown: { kind: "joining", name: NAME }, isBusy: true }];
  for (const state of states) {
    const last = wifiEntries(controller(state), offered).slice(-2);
    assert.deepEqual([last[0].separator, last[1].value, String(last[1].label)], [true, "settings", "Wi-Fi Settings…"], JSON.stringify(state));
    assert.equal(wifiEntries(controller(state), none).some((entry) => entry.value === "settings"), false, JSON.stringify(state));
  }
  const asked = [];
  wifiPick(controller({ setOn: () => asked.push("switch"), join: () => asked.push("join") }), { isOffered: true, open: () => asked.push("open") })("settings");
  assert.deepEqual(asked, ["open"]);
});

test("connected by cable, the first row says so, takes no press and comes before the switch", () => {
  const asked = [];
  const cable = controller({ shown: { kind: "cable" }, setOn: () => asked.push("switch"), join: () => asked.push("join") });
  const [way, line, sw, , network] = wifiEntries(cable, none);
  assert.deepEqual([way.value, String(way.label), String(way.description), way.isChecked, way.isDisabled], ["connection", "Ethernet", "Connected", true, true]);
  assert.deepEqual([line.separator, sw.value, network.value], [true, "switch", "join:0"]);
  wifiPick(cable, none)(way.value);
  assert.deepEqual(asked, []);
  for (const shown of [{ kind: "notJoined" }, { kind: "off" }, { kind: "joined", name: NAME, bars: 2, internet: "usual" }]) {
    assert.equal(first({ shown }).value, "switch", shown.kind);
  }
});
