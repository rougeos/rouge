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
const kit = join(app, "../..");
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
const first = (more) => wifiEntries(controller(more))[0];

test("the switch is as Wi-Fi is, held by a switch of the computer's, or not there", () => {
  assert.deepEqual([first({}).isSwitchedOn, !!first({}).isDisabled], [true, false]);
  assert.deepEqual([first({ isOn: false, shown: { kind: "off" }, rows: [] }).isSwitchedOn], [false]);
  const held = first({ isOn: false, shown: { kind: "heldOff" }, rows: [] });
  assert.deepEqual([held.isSwitchedOn, held.isDisabled], [false, true]);
  const unknown = wifiEntries(controller({ isOn: undefined, shown: { kind: "unknown" }, rows: [] }));
  assert.ok(unknown.every((e) => e.isSwitchedOn === undefined));
});

test("turned off, nothing that was true of the network stays under the switch", () => {
  const off = wifiEntries(controller({ isOn: false, shown: { kind: "joined", name: NAME, bars: 2, internet: "none" }, rows: [] }));
  assert.equal(off.length, 1);
});

test("the switch asks for the other way", () => {
  const asked = [];
  wifiPick(controller({ setOn: (isOn) => asked.push(isOn) }))("switch");
  wifiPick(controller({ isOn: false, setOn: (isOn) => asked.push(isOn) }))("switch");
  assert.deepEqual(asked, [false, true]);
});

test("no entry's value holds a network's name, and nothing of Wi-Fi writes a log", () => {
  const entries = wifiEntries(controller({ failure: { kind: "join", name: NAME } }));
  assert.ok(entries.some((e) => String(e.label).includes(NAME)));
  for (const e of entries) {
    assert.ok(!String(e.value ?? "").includes(NAME) && !String(e.value ?? "").includes(row.name.bytes), "a name in a value");
  }
  const sources = ["apps/shell-controls/src/useWifi.ts", "apps/shell-controls/src/wifiModel.ts", "apps/shell-controls/src/wifiMenu.ts",
    "apps/shell-controls/src/wifiTile.tsx", "apps/shell-menubar/src/wifiStatus.tsx", "packages/system/src/network.ts", "packages/system/src/networkState.ts"];
  for (const file of sources) {
    assert.doesNotMatch(readFileSync(join(kit, file), "utf8"), /\bconsole\.|process\.std(out|err)/, file);
  }
});
