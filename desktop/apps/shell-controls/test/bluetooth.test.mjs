// What the Bluetooth menu lists in each state (src/bluetoothMenu.ts, src/bluetoothModel.ts, T2224),
// and that nothing but what is on screen holds a device's name.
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
  stdin: {
    contents: 'export * from "./src/bluetoothMenu.ts"; export * from "./src/bluetoothModel.ts"; export * from "./src/bluetoothFixture.ts";',
    resolveDir: app,
  },
  outfile: join(dir, "bluetooth.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { bluetoothEntries, bluetoothPick, bluetoothRows, bluetoothShown, bluetoothFixture, fixtureDevice } =
  await import(pathToFileURL(join(dir, "bluetooth.mjs")).href);

const NAME = "Zebra Crossing";
const keyboard = fixtureDevice(NAME, "keyboard", { link: "connected", isLastKeyboard: true, battery: 45 });
const mouse = fixtureDevice("Field Mouse", "mouse");
const none = { isOffered: false, open: () => {} };
const offered = { isOffered: true, open: () => {} };
const of = (devices, more, power) => bluetoothEntries(bluetoothFixture(devices, more, power), none);
const at = (entries, value) => entries.find((e) => e.value === value);
const values = (entries) => entries.flatMap((e) => (e.value ? [e.value] : []));

test("no item without the service or an adapter, and one that was there says it is not known", () => {
  assert.equal(bluetoothShown({ kind: "noService" }, true).kind, "absent");
  assert.equal(bluetoothShown({ kind: "value", value: { hasAdapter: false, isOn: false } }, true).kind, "absent");
  assert.equal(bluetoothShown({ kind: "unknown" }, false).kind, "absent");
  assert.equal(bluetoothShown({ kind: "unknown" }, true).kind, "unknown");
  assert.deepEqual(bluetoothShown({ kind: "value", value: { hasAdapter: true, isOn: false } }, false), { kind: "there", isOn: false });
});

test("connected devices come first, and no row moves while the menu is open", () => {
  const names = (rows) => rows.map((row) => row.kind);
  const other = fixtureDevice("B", "speaker");
  const first = bluetoothRows([], [other, { ...mouse, link: "connected" }]);
  assert.deepEqual(names(first), ["mouse", "speaker"]);
  assert.deepEqual(names(bluetoothRows(first, [{ ...other, link: "connected" }, mouse, keyboard])), ["mouse", "speaker", "keyboard"]);
  assert.deepEqual(names(bluetoothRows(first, [other])), ["speaker"]);
});

test("the last keyboard is disconnected from a submenu that warns first", () => {
  const row = at(of([keyboard, mouse]), "device:0");
  assert.equal(row.isChecked, true);
  assert.deepEqual([row.submenu[0].isWarning, row.submenu[0].isDisabled, row.submenu[1].value], [true, true, "drop:0"]);
  assert.equal(at(of([{ ...keyboard, isLastKeyboard: false }]), "device:0").submenu, undefined);
});

test("switching off says what it leaves, and asks again", () => {
  assert.equal(at(of([keyboard]), "off"), undefined);
  const entries = of([keyboard], { leaving: "keyboard" });
  assert.equal(at(entries, "leaving").isWarning, true);
  assert.ok(at(entries, "off"));
  const asked = [];
  const pick = bluetoothPick(bluetoothFixture([keyboard], { setOn: (isOn) => asked.push(isOn) }))
  pick("switch");
  pick("off");
  assert.deepEqual(asked, [false, false]);
});

test("a refused press and a failed connection say the same at the row's end, and no note does", () => {
  const refused = of([mouse], { failure: { kind: "connect", device: mouse } });
  const failed = of([{ ...mouse, hasFailed: true }]);
  assert.equal(at(refused, "device:0").detail, at(failed, "device:0").detail);
  assert.equal(at(refused, "failure"), undefined);
  const left = of([{ ...mouse, link: "connected" }], { failure: { kind: "disconnect", device: mouse } });
  assert.notEqual(at(left, "device:0").detail, at(failed, "device:0").detail);
  assert.ok(at(of([], { failure: { kind: "switch", isOn: true } }, "off"), "failure"));
});

test("the switch is held by a switch of the computer's, and before the devices are known", () => {
  const first = (entries) => [entries[0].isSwitchedOn, !!entries[0].isDisabled];
  assert.deepEqual(first(of([])), [true, false]);
  assert.deepEqual(first(of([], {}, "off")), [false, false]);
  assert.deepEqual(first(of([], {}, "offBySwitch")), [false, true]);
  assert.deepEqual(first(of([], { details: undefined, rows: [] })), [true, true]);
  assert.ok(values(of([], {}, "offBySwitch")).includes("held-off"));
});

test("a press on a row asks for that device, and no menu of another kind forgets one", () => {
  const asked = [];
  const pick = bluetoothPick(bluetoothFixture([keyboard, mouse], { toggle: (device) => asked.push(device.kind) }))
  pick("device:1");
  pick("drop:0");
  assert.deepEqual(asked, ["mouse", "keyboard"]);
  const source = readFileSync(join(app, "src/useBluetooth.ts"), "utf8") + readFileSync(join(app, "src/bluetoothMenu.ts"), "utf8");
  assert.doesNotMatch(source, /bluetooth\.forget|useAddDevice/);
});

test("no entry's value holds a device's name, and nothing of Bluetooth writes a log", () => {
  const entries = of([keyboard, mouse], { leaving: "keyboard", failure: { kind: "disconnect", device: keyboard } });
  assert.ok(entries.some((e) => String(e.label).includes(NAME)));
  for (const value of values([...entries, ...entries.flatMap((e) => e.submenu ?? [])])) assert.ok(!value.includes(NAME), "a name in a value");
  const sources = ["useBluetooth.ts", "bluetoothModel.ts", "bluetoothMenu.ts", "bluetoothTile.tsx"].map((file) => join(app, "src", file));
  sources.push(join(kit, "../desktop/apps/shell-menubar/src/bluetoothStatus.tsx"));
  for (const file of sources) assert.doesNotMatch(readFileSync(file, "utf8"), /\bconsole\.|process\.std(out|err)/, file);
});

test("the way to Settings ends the menu in every state of it, and only where it is offered", () => {
  const devices = [bluetoothFixture([]), bluetoothFixture([mouse]), bluetoothFixture([mouse], {}, "off"), bluetoothFixture([mouse], {}, "offBySwitch"),
    { ...bluetoothFixture([]), shown: { kind: "unknown" }, isOn: undefined, details: undefined }];
  for (const given of devices) {
    const last = bluetoothEntries(given, offered).slice(-2);
    assert.deepEqual([last[0].separator, last[1].value, String(last[1].label)], [true, "settings", "Bluetooth Settings…"]);
    assert.equal(at(bluetoothEntries(given, none), "settings"), undefined);
  }
  const asked = [];
  bluetoothPick(bluetoothFixture([mouse], { setOn: () => asked.push("switch"), toggle: () => asked.push("device") }), { isOffered: true, open: () => asked.push("open") })("settings");
  assert.deepEqual(asked, ["open"]);
});
