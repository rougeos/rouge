// A program's parts (src/part.tsx, T809): an error in one stops there. The package is compiled with
// esbuild and runs against a fake native host (`globalThis.__kitHost`) that keeps the batches: no
// window, no native module. What a surface is on screen is read from the operations sent, as the
// core would apply them. The errors that no part catches are thrown in a process of their own, as
// the test runner takes them for its own here.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useEffect, useLayoutEffect, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const batches = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) { batches.push(JSON.parse(json).ops); },
  request() { return "null"; },
  dropBytes() {},
};
const { render, Part, ShellSurface } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const turns = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

/** The surfaces at the top of the tree after `list`, by their operations: name, node, children. */
function surfaces(list = batches) {
  const nodes = new Map();
  let top = [];
  for (const op of list.flat()) {
    if (op[0] === "c") nodes.set(op[1], { id: op[1], shell: op[3]?.shell, children: [] });
    else if (op[0] === "a" || op[0] === "d") {
      const [kind, parent, child] = op;
      const of = parent === 0 ? top : nodes.get(parent)?.children ?? [];
      const rest = of.filter((n) => n !== child);
      if (kind === "a") rest.push(child);
      if (parent === 0) top = rest;
      else if (nodes.has(parent)) nodes.get(parent).children = rest;
    }
  }
  return top.map((id) => nodes.get(id)).filter((n) => n.shell).map((n) => ({ id: n.id, name: n.shell.name, shell: n.shell, children: n.children.length }));
}
const named = (name) => surfaces().find((s) => s.name === name);

const BAR = { name: "bar", level: "aboveWindows", edge: "top", isSpaceReserved: true, thickness: 100, reservedThickness: 28, pointer: "regions" };

/** A part with a bar that reserves space and an overlay that does not, which throws when asked: as
 *  it draws, or in an effect. `fails.left` says how many more times. */
let ask;
const fails = { left: 0, how: "draw", mounts: 0 };
const Content = () => {
  const [, again] = useState(0);
  ask = () => again((n) => n + 1);
  useEffect(() => { fails.mounts++; }, []);
  useLayoutEffect(() => {
    if (fails.left > 0 && fails.how === "effect") { fails.left--; throw new Error("in an effect"); }
  });
  if (fails.left > 0 && fails.how === "draw") throw new Error("as it draws");
  return h("view", {});
};
const Failing = () => h(Fragment, null, h(ShellSurface, BAR, h(Content)), h(ShellSurface, { name: "overlay", level: "aboveAll" }, h("view", {})));
const Other = () => h(ShellSurface, { name: "other", level: "aboveWindows", edge: "bottom" }, h("view", {}));
const program = (key) => h(Fragment, { key }, h(Part, { name: "failing" }, h(Failing)), h(Part, { name: "other" }, h(Other)));

/** The program mounted afresh, with `left` failures to come. */
async function start(key) {
  Object.assign(fails, { left: 0, how: "draw", mounts: 0 });
  render(program(key));
  await turns();
  assert.deepEqual(surfaces().map((s) => s.name).sort(), ["bar", "other", "overlay"]);
}

// A drawing error is thrown again by React's own second try of the same update, so "once" is a
// flag that the part's next mounting clears.
async function failOnce(how) {
  Object.assign(fails, { left: how === "effect" ? 1 : Infinity, how });
  const restore = () => { fails.left = 0; };
  if (how === "draw") {
    // Cleared once the part is without its content, before it is mounted again.
    const catchOnce = Part.prototype.componentDidCatch;
    Part.prototype.componentDidCatch = function (e) { restore(); Part.prototype.componentDidCatch = catchOnce; catchOnce.call(this, e); };
  }
  ask();
  await turns();
}

for (const how of ["draw", "effect"]) {
  test(`a part that fails once (${how}) is mounted again in the same batch, and the others are left alone`, async () => {
    await start(`once-${how}`);
    const bar = named("bar"), other = named("other"), from = batches.length;
    await failOnce(how);
    const sent = batches.slice(from).filter((b) => b.some((op) => op[0] === "d" && op[1] === 0));
    assert.equal(sent.length, 1, "the surface goes and comes back in one batch");
    assert.notEqual(named("bar").id, bar.id, "the part was not mounted again");
    assert.equal(named("bar").children, 1);
    assert.equal(named("other").id, other.id, "the other part was touched");
    assert.equal(fails.mounts, 2);
  });
}

test("a part that keeps failing is away with its space kept, longer each time, then left out", async (t) => {
  await start("keeps");
  const other = named("other");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  Object.assign(fails, { left: Infinity, how: "draw" });
  ask();
  await turns();
  for (const away of [1000, 2000, 4000]) {
    const bar = named("bar");
    assert.ok(bar, `its space is kept before ${away} ms`);
    assert.equal(bar.children, 0, "with nothing in it");
    assert.deepEqual([bar.shell.edge, bar.shell.reserves, bar.shell.thickness, bar.shell.reservedThickness, bar.shell.pointer], ["top", true, 100, 28, "none"]);
    assert.equal(named("overlay"), undefined, "a surface that reserves nothing goes");
    t.mock.timers.tick(away - 1);
    await turns();
    assert.equal(named("bar").id, bar.id, `it was mounted again before ${away} ms`);
    t.mock.timers.tick(1);
    await turns();
  }
  assert.deepEqual(surfaces().map((s) => s.name), ["other"], "left out at the fifth failure, its space given back");
  t.mock.timers.tick(600_000);
  await turns();
  assert.deepEqual(surfaces().map((s) => [s.name, s.id]), [["other", other.id]]);
});

test("a part comes back when it is asked for, away or left out, and only then", async (t) => {
  Object.assign(fails, { left: 0, how: "draw", mounts: 0 });
  let comeBack;
  let stops = 0;
  const comesBackOn = (back) => { comeBack = back; return () => { stops++; }; };
  render(h(Part, { key: "asked", name: "failing", comesBackOn }, h(Failing)));
  await turns();
  const bar = named("bar");
  comeBack();
  await turns();
  assert.equal(named("bar").id, bar.id, "one that is there is left alone");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  Object.assign(fails, { left: Infinity, how: "draw" });
  ask();
  await turns();
  assert.equal(named("bar").children, 0, "away");
  fails.left = 0;
  comeBack();
  await turns();
  const back = named("bar");
  assert.equal(back.children, 1, "back before its time");
  t.mock.timers.tick(1000);
  await turns();
  assert.equal(named("bar").id, back.id, "and not mounted once more when that comes");
  fails.left = Infinity;
  ask();
  await turns();
  for (const away of [2000, 4000]) { t.mock.timers.tick(away); await turns(); }
  assert.deepEqual(surfaces(), [], "left out");
  comeBack();
  await turns();
  assert.deepEqual(surfaces(), [], "it fails still: left out again at once");
  fails.left = 0;
  comeBack();
  await turns();
  assert.equal(named("bar").children, 1, "and it is back once it draws");
  render(h(Fragment, { key: "gone" }));
  await turns();
  assert.equal(stops, 1);
});

test("a part that is away comes back whole when it draws again", async (t) => {
  await start("back");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  Object.assign(fails, { left: Infinity, how: "draw" });
  ask();
  await turns();
  assert.equal(named("bar").children, 0);
  fails.left = 0;
  t.mock.timers.tick(1000);
  await turns();
  assert.equal(named("bar").children, 1);
  assert.equal(named("bar").shell.pointer, "regions");
  assert.deepEqual(surfaces().map((s) => s.name).sort(), ["bar", "other", "overlay"]);
});

test("an error in a timer or a promise is said once, and a program with parts goes on; one without ends", () => {
  const script = (inPart) => `
    globalThis.__kitHost = { connect() {}, apply() {}, request() { return "null"; }, dropBytes() {} };
    const { createElement: h } = await import("react");
    const { writeSync } = await import("node:fs");
    const { render, Part } = await import(${JSON.stringify(pathToFileURL(join(dir, "react.mjs")).href)});
    render(${inPart ? `h(Part, { name: "one" }, h("view", {}))` : `h("view", {})`});
    const fail = () => { throw new Error("from a timer"); };
    setTimeout(() => {
      setTimeout(fail, 0);
      setTimeout(fail, 10);
      setTimeout(() => { Promise.reject(new Error("from a promise")); }, 20);
      // Not console.log: render sends the console to standard error (platform.ts).
      setTimeout(() => { writeSync(1, "went on"); process.exit(0); }, 60);
    }, 50);
  `;
  const run = (inPart) => {
    const file = join(dir, `errors-${inPart}.mjs`);
    writeFileSync(file, script(inPart));
    return spawnSync(process.execPath, [file], { encoding: "utf8", timeout: 20_000 });
  };
  const went = run(true);
  assert.equal(went.status, 0, went.stderr);
  assert.match(went.stdout, /went on/);
  const said = went.stderr.split("\n").filter((l) => l.includes('"app-error"')).map((l) => JSON.parse(l));
  assert.deepEqual(said.map((l) => [l.origin, /from a \w+/.exec(l.error)?.[0], l.goesOn]), [
    ["uncaughtException", "from a timer", true],
    ["unhandledRejection", "from a promise", true],
  ]);
  const ended = run(false);
  assert.notEqual(ended.status, 0, "without a part the thread ends, as before");
  assert.doesNotMatch(ended.stdout, /went on/);
  assert.match(ended.stderr, /from a timer/);
});
