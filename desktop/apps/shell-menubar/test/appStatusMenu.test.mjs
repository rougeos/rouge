// The menu of an app's icon: the bar's own section, and the app's rows under it.
import assert from "node:assert/strict";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
// (Of the components the rows of an app's menu alone: the rest of it draws.)
const { outputFiles } = await build({
  entryPoints: [at("../src/appStatusMenu.ts")], bundle: true, write: false, format: "esm", platform: "node", logLevel: "silent", external: ["bun:*"],
  alias: { "@rouge-kit/components": at("../../../../kit/packages/components/src/app-menu-entries.ts"), "@rouge-kit/commands": at("../../../../kit/packages/commands/src/notation.ts") },
});
const { appStatusMenu } = await import(`data:text/javascript;base64,${Buffer.from(outputFiles[0].text).toString("base64")}`);

const menu = (app, more) => appStatusMenu("Harbor Chat", { app: { state: "ready", rows: [], ...app }, quitRow: "quit", hasQuitFailed: false, ...more });
const short = (entries) => entries.map((entry) => ("separator" in entry ? "-" : "group" in entry ? `# ${entry.group}` : entry.value));
const OWN = ["# Harbor Chat", "open", "quit"];
const row = (id, title) => ({ id, title, isSeparator: false, isDisabled: false, isMenu: false });

test("the bar's own section is first and the same whatever the app says", () => {
  assert.deepEqual(short(menu({ state: "none" })), OWN);
  assert.deepEqual(short(menu({ rows: [] })), OWN);
  assert.deepEqual(short(menu({ rows: [{ ...row(0, ""), isSeparator: true }] })), OWN);
  assert.deepEqual(short(menu({ state: "silent" })), [...OWN, "-", "silent"]);
  assert.deepEqual(short(menu({ rows: [row(7, "quit"), row(8, "Harbor Chat")] })), [...OWN, "-", "row:7", "row:8"]);
});

test("the row that ends the app is Quit, Force Quit or left to the app's own", () => {
  const quit = menu({}).at(-1);
  assert.deepEqual([quit.value, quit.alternate.value, quit.alternate.isDestructive], ["quit", "quitByForce", true]);
  const forced = menu({}, { quitRow: "quitByForce" });
  assert.deepEqual([short(forced), forced.at(-1).isDestructive], [["# Harbor Chat", "open", "quitByForce"], true]);
  assert.deepEqual(short(menu({ rows: [row(7, "Quit")] }, { quitRow: "none" })), ["# Harbor Chat", "open", "-", "row:7"]);
});

test("the heading says that one could not be ended", () => {
  assert.deepEqual(short(menu({}, { hasQuitFailed: true, quitRow: "quitByForce" })), ["# Harbor Chat could not quit", "open", "quitByForce"]);
});
