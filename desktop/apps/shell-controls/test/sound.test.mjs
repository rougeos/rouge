// What the sound menu lists (src/soundMenu.ts, src/soundModel.ts, T2222): the devices and their
// check, what a press on a row asks for, and that rows keep their places while the menu is open.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: 'export * from "./src/soundMenu.ts"; export * from "./src/soundModel.ts"; export * from "./src/soundFixture.ts";',
    resolveDir: app,
  },
  outfile: join(dir, "sound.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { soundEntries, soundPick, soundRows, soundGlyph, soundFixture, fixtureSoundRow } = await import(pathToFileURL(join(dir, "sound.mjs")).href);

const items = (entries) => entries.filter((entry) => "value" in entry);
const row = (entries, value) => items(entries).find((entry) => entry.value === value);

test("the volume, then the outputs and the inputs with a check on the one in use, then Settings", () => {
  const entries = soundEntries(soundFixture());
  assert.deepEqual(entries.map((entry) => ("separator" in entry ? "-" : "group" in entry ? "group" : entry.value)),
    ["group", "volume", "-", "group", "output:1", "output:2", "-", "group", "input:3", "input:4", "-", "settings"]);
  assert.equal(row(entries, "volume").level, 0.56);
  assert.deepEqual(items(entries).filter((entry) => entry.isChecked).map((entry) => entry.value), ["output:1", "input:3"]);
});

test("a press on another device asks for it, and on the one in use for nothing", () => {
  const asked = [];
  const pick = soundPick(soundFixture({
    chooseOutput: (device) => asked.push(["output", device.id]),
    chooseInput: (device) => asked.push(["input", device.id]),
    openSoundSettings: () => asked.push(["settings"]),
  }));
  for (const value of ["output:1", "output:2", "input:4", "input:2", "no-output", "volume", "settings"]) pick(value);
  assert.deepEqual(asked, [["output", 2], ["input", 4], ["settings"]]);
});

test("no Settings row without Settings, and a note for what there is none of", () => {
  const entries = soundEntries(soundFixture({ hasSettings: false, inputs: [], level: undefined }));
  assert.equal(row(entries, "settings"), undefined);
  assert.equal(row(entries, "no-input").label, "No Input Devices");
  assert.equal(row(entries, "no-input").isDisabled, true);
  assert.equal(row(entries, "no-volume").label, "No Volume Control");
  assert.equal(row(entries, "volume"), undefined);
});

test("with no word from the sound server, that alone is said", () => {
  assert.deepEqual(soundEntries(soundFixture({ state: "unknown" })).map((entry) => entry.label), ["Sound Status Not Available"]);
});

test("a device that could not be chosen is named, and one with no name is still a row", () => {
  const entries = soundEntries(soundFixture({ failure: fixtureSoundRow(2, "Studio Display"), outputs: [fixtureSoundRow(5, undefined)] }));
  assert.match(row(entries, "failure").label, /Couldn’t Switch to .*Studio Display/);
  assert.equal(String(row(entries, "output:5").label), "Unnamed Device");
});

test("a socket is named by its kind and number, and the rows stay in the order they came", () => {
  const socket = (id, kind, number) => ({ ...fixtureSoundRow(id, "as the server has it"), kind, number });
  const outputs = [socket(1, "speakers"), socket(2, "headphones"), fixtureSoundRow(3, "Studio Display"), socket(4, "headphones", 2)];
  const entries = soundEntries(soundFixture({ outputs, inputs: [socket(5, "line-in")], failure: outputs[3] }));
  assert.deepEqual([1, 2, 3, 4].map((id) => String(row(entries, `output:${id}`).label).replace(/[\u2068\u2069]/g, "")),
    ["Speakers", "Headphones", "Studio Display", "Headphones 2"]);
  assert.equal(String(row(entries, "input:5").label), "Line In");
  assert.equal(row(entries, "failure").label, "Couldn’t Switch to Headphones 2");
  assert.deepEqual(items(entries).map((entry) => entry.value).filter((value) => value.startsWith("output:")), ["output:1", "output:2", "output:3", "output:4"]);
});

test("while the menu is open a row keeps its place: gone stays, and what is new comes at the end", () => {
  const device = (id, isDefault = false) => ({ id, name: `device ${id}`, isDefault });
  const first = soundRows([], [device(2, true), device(5)]);
  const next = soundRows(first, [device(1), device(5, true)]);
  assert.deepEqual(next.map(({ id, isDefault, isGone }) => [id, isDefault, isGone]), [[2, false, true], [5, true, false], [1, false, false]]);
  const entries = soundEntries(soundFixture({ outputs: next }));
  assert.equal(row(entries, "output:2").isDisabled, true);
  assert.equal(row(entries, "output:5").isDisabled, false);
});

test("the menu's controller takes nothing from the lists of what has nothing connected", async () => {
  // The real controller over stand-ins for what it reads.
  const stands = {
    "@rouge-kit/react": "export const controller = (use) => use;",
    "@rouge-kit/system": `export const sound = { output: "output", devices: "devices" };
      export const useSystemValue = () => ({ kind: "value", value: globalThis.listed });
      export const useSystemWrite = () => ({ set() {} });`,
    "@rouge-kit/shell-db/soundOutput": 'export const useSoundOutput = () => ({ kind: "unknown" });',
    "./useVolume.ts": "export const useVolume = () => ({ level: 0, setLevel() {} });",
    "./useSettingsRow.ts": "export const useSettingsRow = () => ({ isOffered: false, open() {} });",
  };
  await build({
    stdin: { contents: 'export * from "./src/useSound.ts"; export * from "./src/soundFixture.ts";', resolveDir: app },
    outfile: join(dir, "useSound.mjs"),
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*"],
    plugins: [{
      name: "stand-ins",
      setup: (on) => {
        on.onResolve({ filter: /.*/ }, (it) => (Object.hasOwn(stands, it.path) ? { path: it.path, namespace: "stand-in" } : undefined));
        on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: stands[it.path], loader: "js" }));
      },
    }],
    logLevel: "error",
  });
  const { useSound, fixtureSoundDevices } = await import(pathToFileURL(join(dir, "useSound.mjs")).href);
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  globalThis.listed = fixtureSoundDevices;
  let now;
  const Probe = () => {
    now = useSound(false);
    return null;
  };
  act(() => void create(h(Probe)));
  assert.deepEqual([now.outputs.map((row) => row.id), now.inputs.map((row) => row.id)], [[1, 2], [3, 4]]);
});

test("the speaker is as loud as the volume, and crossed while nothing is heard", () => {
  const glyphs = [soundGlyph(undefined, false), soundGlyph(0.5, true), soundGlyph(0, false), soundGlyph(0.375, false), soundGlyph(0.38, false)];
  assert.equal(glyphs[0], glyphs[1]);
  assert.equal(new Set(glyphs.slice(1)).size, 4);
});
