// The rows a React list keeps mounted (T1576; src/virtualList.tsx): the visible rows and the
// viewport either side that the renderer builds are always in them, at any height and speed, and
// asking again gives the same window, so the list comes to rest; and which rows it renders again.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/virtualList.tsx", import.meta.url))],
  outfile: join(dir, "virtualList.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*"],
  logLevel: "error",
});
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
const { band, onVisible, onAsked } = await import(pathToFileURL(join(dir, "virtualList.mjs")));

let tell;
const batches = [];
globalThis.__kitHost = { connect(onEvent) { tell = onEvent; }, apply(json) { batches.push(JSON.parse(json)); }, request: () => "null", dropBytes() {} };
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
const { render, VirtualList } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const COUNT = 5000;
const HEIGHTS = [1, 10, 28, 40, 50, 57, 58, 60, 80, 81, 100, 160, 300];
const SPEEDS = [0, 0.05, 0.5, 1.5, 5];
const places = (vis) => [0, 1, vis, 2500, COUNT - 2 * vis, COUNT - vis];

/** The rows the renderer builds for visible rows `first..last`: `ahead` viewports past them. */
function built(first, last, up, down) {
  const vis = last - first;
  return [Math.max(0, first - Math.ceil(vis * up)), Math.min(COUNT, last + Math.ceil(vis * down))];
}

/** What a frame asks for when row `i` is missing (backend-rune rows.rs). */
function asked(i, first, vis) {
  const [a, b] = i >= first ? [i - Math.floor(vis / 2), i + Math.floor((vis * 3) / 2) + 1] : [i - Math.floor((vis * 3) / 2), i + Math.floor(vis / 2) + 1];
  return [Math.max(0, a), Math.min(COUNT, b)];
}

const holds = (w, [a, b]) => w[0] <= a && w[1] >= b;

function every(run) {
  for (const vis of HEIGHTS)
    for (const speed of SPEEDS)
      for (const v of speed === 0 ? [0] : [speed, -speed])
        for (const first of places(vis)) run(vis, v, first, first + vis);
}

test("the band holds what the renderer builds, in both directions", () => {
  every((vis, v, first, last) => {
    const w = band(first, last, v, COUNT);
    for (const [up, down] of [[0.75, 0.75], [1, 0.25], [0.25, 1]])
      assert.ok(holds(w, built(first, last, up, down)), `vis ${vis} v ${v} first ${first}: ${w}`);
    assert.ok(w[0] >= 0 && w[1] <= COUNT, `${w}`);
    assert.ok(w[1] - w[0] <= Math.max(200, 5 * vis), `vis ${vis} v ${v}: ${w[1] - w[0]} rows`);
  });
});

test("a moving list has more rows ahead than behind, at any height", () => {
  every((vis, v, first, last) => {
    if (v === 0 || first < 3 * vis || last > COUNT - 3 * vis) return;
    const w = band(first, last, v, COUNT);
    const [ahead, behind] = v > 0 ? [w[1] - last, first - w[0]] : [first - w[0], w[1] - last];
    assert.ok(ahead >= 2 * vis && ahead >= Math.min(behind, 3 * vis - 4), `vis ${vis} v ${v}: ${ahead} ahead, ${behind} behind`);
  });
});

test("asking again changes nothing", () => {
  every((vis, v, first, last) => {
    let w = onVisible([0, 120], first, last, v, COUNT);
    assert.equal(onVisible(w, first, last, v, COUNT), w, `range again: vis ${vis} v ${v} first ${first}`);
    // Rows the renderer lacks, as a frame would ask for them, until it lacks none.
    for (const seen of [[first, last], null]) {
      let x = seen ? w : [0, 120];
      for (let turn = 0; ; turn++) {
        const [a, b] = built(first, last, 0.75, 0.75);
        let i = a;
        while (i < b && i >= x[0] && i < x[1]) i++;
        if (i === b) break;
        assert.ok(turn < 6, `vis ${vis} v ${v} first ${first}: still asking, ${x}`);
        const [f, l] = asked(i, first, vis);
        x = onAsked(x, f, l, seen, COUNT);
        assert.ok(holds(x, [f, l]), `asked ${f}..${l}, got ${x}`);
        assert.equal(onAsked(x, f, l, seen, COUNT), x);
      }
      // Then the range is told again, and the frame looks again: nothing is missing and the window stays.
      const y = onVisible(x, first, last, v, COUNT);
      assert.ok(holds(y, built(first, last, 0.75, 0.75)), `vis ${vis} v ${v} first ${first}: ${y}`);
      assert.equal(onVisible(y, first, last, v, COUNT), y);
    }
  });
});

test("a jump asks and is answered with a window around the rows asked", () => {
  for (const vis of HEIGHTS) {
    const x = onAsked([0, 120], 4000, Math.min(COUNT, 4000 + 2 * vis + 1), [0, vis], COUNT);
    assert.ok(holds(x, [4000, Math.min(COUNT, 4000 + 2 * vis + 1)]) && x[0] >= 4000 - 2 * vis, `vis ${vis}: ${x}`);
  }
});

test("a row renders again when its item or renderRow changes, and not when the window moves", async () => {
  const settle = () => new Promise((r) => setTimeout(r, 20));
  let calls = [];
  const draw = (item) => {
    calls.push(item.name);
    return h("text", null, item.name);
  };
  let items = Array.from({ length: 1000 }, (_, i) => ({ id: i, name: `Row ${i}` }));
  const list = (renderRow) => h(VirtualList, { items, rowHeight: 20, getKey: (it) => it.id, renderRow });
  render(list(draw));
  await settle();
  const id = batches.flatMap((b) => b.ops).find(([op, , kind]) => op === "c" && kind === "vlist")[1];
  assert.equal(calls.length, 120, "the first window");

  calls = [];
  tell(JSON.stringify({ t: "range", id, first: 110, last: 140 }));
  await settle();
  const moved = band(110, 140, 0, 1000);
  assert.deepEqual(calls, items.slice(120, moved[1]).map((it) => it.name), "the rows that came in, and no other");

  calls = [];
  items = items.map((it) => (it.id === 130 ? { ...it, name: "Changed" } : it));
  batches.length = 0;
  render(list(draw));
  await settle();
  assert.deepEqual(calls, ["Changed"]);
  assert.ok(JSON.stringify(batches).includes("Changed"), "and it is sent");

  calls = [];
  batches.length = 0;
  render(list((it) => h("text", null, `New ${it.name}`)));
  await settle();
  assert.ok(JSON.stringify(batches).includes("New Changed") && JSON.stringify(batches).includes("New Row 131"), "a new renderRow shows at once");
});
