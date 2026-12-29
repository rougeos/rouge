// The menus of the app in front, as the bar's controller opens and closes them (src/useAppMenus.ts, T2369): one at a
// time, what is said of one that takes its time, and a choice in the menus that are drawn. The module that has the
// menus is a stand-in; it has checks of its own (desktop/apps/shell-app-menus/test).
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
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/shell-app-menus": `
    const { menus } = globalThis;
    export const watchAppMenuBar = (listener) => (menus.tell = listener, { now: undefined, stop: () => void (menus.tell = undefined) });
    export const openInAppMenu = (menu, item, listener) => {
      menus.asked.push("open " + item + " in " + menu.binding);
      menus.read = listener;
      return () => void menus.asked.push("close " + item);
    };
    export const chooseInAppMenu = async (menu, item) => void menus.asked.push("choose " + item + " in " + menu.binding);`,
  "@rouge-kit/react": `export const controller = (hook) => hook;`,
};
await build({
  entryPoints: [join(app, "src/useAppMenus.ts")],
  outfile: join(dir, "useAppMenus.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*"],
  plugins: [{
    name: "stand-ins",
    setup: (on) => {
      on.onResolve({ filter: /^@rouge-kit\/(shell-app-menus|react)$/ }, (it) => ({ path: it.path, namespace: "stand-in" }));
      on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});
globalThis.menus = { asked: [] };
const { useAppMenus } = await import(pathToFileURL(join(dir, "useAppMenus.mjs")).href);

const FILE = { id: 1, title: "File", isMenu: true };
const EDIT = { id: 2, title: "Edit", isMenu: true };
const barOf = (binding) => ({ menu: { window: 7, binding, run: 1 }, titles: [FILE, EDIT] });

function start(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { menus } = globalThis;
  menus.asked = [];
  let now;
  const Bar = () => {
    now = useAppMenus();
    return null;
  };
  let bar;
  act(() => { bar = render(React.createElement(Bar)); });
  return {
    now: () => now,
    asked: () => menus.asked.splice(0),
    tells: (next) => act(() => menus.tell(next)),
    reads: (state, ...rows) => act(() => menus.read({ state, rows })),
    does: (what) => act(() => what(now)),
    passes: (ms) => act(() => t.mock.timers.tick(ms)),
    ends: () => act(() => bar.unmount()),
  };
}

test("a menu that opens is coming, then late, then what the app says; and nothing is late any more once it was read", (t) => {
  const { now, asked, tells, reads, does, passes } = start(t);
  assert.deepEqual([now().titles, now().open], [[], undefined]);
  tells(barOf(1));
  assert.deepEqual(now().titles, [FILE, EDIT]);
  does((it) => it.onOpenChange(1));
  assert.deepEqual([now().open, asked()], [{ title: 1, state: "coming", rows: [] }, ["open 1 in 1"]]);
  passes(99);
  assert.equal(now().open.state, "coming");
  passes(1);
  assert.equal(now().open.state, "late");
  reads("silent");
  assert.equal(now().open.state, "silent");
  does((it) => it.onOpenChange(2));
  assert.deepEqual([now().open, asked()], [{ title: 2, state: "coming", rows: [] }, ["close 1", "open 2 in 1"]]);
  reads("ready", FILE);
  passes(1000);
  assert.deepEqual(now().open, { title: 2, state: "ready", rows: [FILE] });
  // Closed as it is late, or before.
  does((it) => it.onOpenChange(1));
  does((it) => it.onOpenChange(undefined));
  passes(1000);
  assert.deepEqual([now().open, asked()], [undefined, ["close 2", "open 1 in 1", "close 1"]]);
});

test("a choice is in the menus that are drawn, and other menus are another bar", (t) => {
  const { now, asked, tells, does, ends } = start(t);
  tells(barOf(1));
  const first = now();
  does((it) => it.choose(5));
  tells(barOf(2));
  assert.notEqual(now().id, first.id);
  // (A press on the way as they changed: it goes to the menus it was made in, where nothing runs any more.)
  does(() => first.choose(5));
  does((it) => it.choose(5));
  assert.deepEqual(asked(), ["choose 5 in 1", "choose 5 in 1", "choose 5 in 2"]);
  // None are in front: nothing opens and nothing is chosen.
  tells(undefined);
  does((it) => it.onOpenChange(1));
  does((it) => it.choose(5));
  assert.deepEqual([now().titles, now().open, asked()], [[], undefined, []]);
  tells(barOf(3));
  does((it) => it.onOpenChange(2));
  ends();
  assert.deepEqual(asked(), ["open 2 in 3", "close 2"]);
});
