// Controller hooks and their fakes (src/fakes.tsx, kit/docs/app-structure.md): with no fake the
// real hook runs; inside <Fakes> the fake runs with the same arguments; an inner <Fakes> adds to
// an outer one; a change of which controllers are faked mounts the children again, and a change
// of a fake alone does not. Compiled with esbuild first (the file is TSX), and rendered with
// react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useState } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/fakes.tsx", import.meta.url))],
  outfile: join(dir, "fakes.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "react",
  external: ["react", "react/*"],
  logLevel: "error",
});
const { controller, fake, realOf, Fakes } = await import(pathToFileURL(join(dir, "fakes.mjs")).href);
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const useGreeting = controller(function useGreeting(name) {
  return `hello ${name}`;
});
const useCount = controller(function useCount() {
  return 1;
});

// What a screen shows: both controllers, and a counter of its own (its UI state).
function Screen() {
  const [clicks, setClicks] = useState(0);
  return h("text", { onPress: () => setClicks((n) => n + 1) }, `${useGreeting("owner")} ${useCount()} ${clicks}`);
}

function render(el) {
  let r;
  act(() => { r = create(el); });
  return r;
}
const shown = (r) => r.toJSON().children.join("");
const press = (r) => act(() => r.root.findByType("text").props.onPress());

test("with no fake, the real hook runs", () => {
  assert.equal(shown(render(h(Screen))), "hello owner 1 0");
});

test("inside <Fakes>, the fake runs with the controller's arguments", () => {
  const r = render(h(Fakes, { fakes: [fake(useGreeting, (name) => `fake ${name}`)] }, h(Screen)));
  assert.equal(shown(r), "fake owner 1 0");
});

test("an inner <Fakes> adds to the outer one, and wins for a controller both give", () => {
  const r = render(h(Fakes, { fakes: [fake(useGreeting, () => "outer"), fake(useCount, () => 7)] },
    h(Fakes, { fakes: [fake(useGreeting, () => "inner")] }, h(Screen))));
  assert.equal(shown(r), "inner 7 0");
});

test("a new set of fakes mounts the children again; a changed fake alone keeps their state", () => {
  const wrap = (fakes) => h(Fakes, { fakes }, h(Screen));
  const r = render(wrap([fake(useGreeting, () => "a")]));
  press(r);
  assert.equal(shown(r), "a 1 1");
  act(() => r.update(wrap([fake(useGreeting, () => "b")])));
  assert.equal(shown(r), "b 1 1", "the same controllers faked: the screen keeps its state");
  act(() => r.update(wrap([fake(useGreeting, () => "b"), fake(useCount, () => 2)])));
  assert.equal(shown(r), "b 2 0", "another controller faked: the screen starts again");
});

test("fake() and realOf() take only controllers; realOf() gives the real hook", () => {
  assert.throws(() => fake(() => 1, () => 2), /was not declared with controller\(\)/);
  assert.throws(() => realOf(() => 1), /was not declared with controller\(\)/);
  assert.equal(realOf(useCount)(), 1);
});
