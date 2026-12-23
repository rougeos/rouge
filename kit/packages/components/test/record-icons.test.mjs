// How the rows of a table, a list and a sidebar send their icons (packages/react/src/reconciler.ts):
// each drawing once, whatever number of rows or icon elements show it, and each row naming its own by
// number. The components and the reconciler are bundled together, as an app is built, against a fake
// native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { Icon } from "./src/icon.tsx";
      export { List } from "./src/list.tsx";
      export { Sidebar } from "./src/sidebar.tsx";
      export { Table } from "./src/table.tsx";
      export { render } from "@rouge-kit/react";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "rows.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
globalThis.__kitHost = {
  connect() {},
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
};
const { Icon, List, Sidebar, Table, render } = await import(pathToFileURL(join(dir, "rows.mjs")).href);

/** What the host knows by number: every drawing sent so far. */
const drawings = new Map();

/** Renders `element` and gives what it sends: how often each drawing, and the icon each row then
 *  draws, by its key. Fails on a row that names a drawing before it is sent. */
async function sent(element) {
  render(element);
  // Every render here sends something: waited for, however busy the machine is.
  for (const end = Date.now() + 10_000; !batches.length && Date.now() < end; ) await new Promise((r) => setTimeout(r, 5));
  await new Promise((r) => setTimeout(r, 20));
  const times = {};
  const rows = {};
  for (const [op, id, ...rest] of batches.splice(0).flatMap((b) => b.ops)) {
    if (op === "gl") {
      drawings.set(id, rest[0].o);
      times[rest[0].o] = (times[rest[0].o] ?? 0) + 1;
    }
    if (op !== "rd") continue;
    for (const record of rest[2]) {
      const icon = "g0" in record ? record.g0 : record.glyph;
      assert.ok(!icon?.gls || drawings.has(icon.gls), "a drawing is sent ahead of the rows that name it");
      rows[record.key] = icon && (icon.gls ? drawings.get(icon.gls) : "whole");
    }
  }
  return { times, rows };
}

const drawing = (o) => ({ v: 24, o });
const ids = Array.from({ length: 30 }, (_, i) => `r${i}`);
const allDraw = (o) => Object.fromEntries(ids.map((id) => [id, o]));

const forms = {
  table: (key, icon) => h(Table, { key, label: "Files", rowKey: (r) => r.id, rows: ids.map((id) => ({ id, icon: icon(id) })),
    columns: [{ id: "name", title: "Name", value: (r) => r.id, icon: (r) => r.icon }] }),
  list: (key, icon) => h(List, { key, label: "Files", items: ids.map((id) => ({ id, title: id, icon: icon(id) })) }),
  sidebar: (key, icon) => h(Sidebar, { key, label: "Files", sections: [{ id: "s", items: ids.map((id) => ({ id, label: id, icon: icon(id) })) }] }),
};

for (const [name, form] of Object.entries(forms)) {
  test(`${name}: a drawing is sent once for all its rows, and a changed one reaches the rows that show it`, async () => {
    const [plain, dark] = [`M1 1 ${name}`, `M2 2 ${name}`];
    // A new object for each row, as an app that makes its icons as it goes gives them.
    const first = await sent(form(name, () => drawing(plain)));
    assert.equal(first.times[plain], 1);
    assert.deepEqual(Object.fromEntries(ids.map((id) => [id, first.rows[id]])), allDraw(plain));

    // One row's icon changes: only the new drawing is sent.
    const one = await sent(form(name, (id) => drawing(id === "r3" ? dark : plain)));
    assert.deepEqual([one.times[plain], one.times[dark]], [undefined, 1]);
    assert.equal(one.rows.r3, dark);

    // All of them change, and change back: nothing is sent a second time.
    const all = await sent(form(name, () => drawing(dark)));
    assert.deepEqual([all.times[plain], all.times[dark]], [undefined, undefined]);
    assert.deepEqual(Object.fromEntries(ids.map((id) => [id, all.rows[id]])), allDraw(dark));
    const back = await sent(form(name, () => drawing(plain)));
    assert.equal(back.times[plain], undefined);
    assert.equal(back.rows.r3, plain);
  });
}

test("an icon element and a table's rows share a drawing", async () => {
  const shared = drawing("M3 3 shared");
  const { times, rows } = await sent(h(Fragment, null, h(Icon, { icon: shared }), forms.table("beside", () => shared)));
  assert.equal(times[shared.o], 1);
  assert.equal(rows.r0, shared.o);
});

test("a row with no icon names none", async () => {
  const { rows } = await sent(forms.list("none", (id) => (id === "r0" ? undefined : drawing("M4 4"))));
  assert.equal(rows.r0, null);
  assert.equal(rows.r1, "M4 4");
});
