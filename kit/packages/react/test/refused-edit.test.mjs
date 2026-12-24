// A controlled field whose app refuses an edit by throwing from `onChangeText` or `onChange` is given
// the app's value again, as one that refuses it by keeping its value is (T1221). The reconciler is
// compiled with esbuild and runs against a fake native host that keeps what it is sent: no window, no
// native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import fs, { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const batches = [];
let event;
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
const { render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

/** After the timers and the commits that are due now. */
const settled = async () => {
  await new Promise((r) => setTimeout(r, 0));
  await new Promise((r) => setImmediate(r));
};

/** Fields by name, each with the props `field` gives for it. `type` sends an edit as the host does;
 *  `sent` is the values the host was given since, by field; `logged` what was written to the error
 *  output. */
let shown = 0;
async function form(t, fields) {
  const logged = [];
  t.mock.method(fs, "writeSync", (_, text) => logged.push(String(text)));
  syncBuiltinESMExports();
  t.after(() => { t.mock.restoreAll(); syncBuiltinESMExports(); });
  const ids = {};
  const Field = ({ name, field }) => h("input", { ref: (node) => { if (node) ids[name] = node.id; }, ...field() });
  await new Promise((tell) => {
    const Form = () => {
      useEffect(tell, []);
      return h("view", {}, Object.entries(fields).map(([name, field]) => h(Field, { key: name, name, field })));
    };
    render(h(Form, { key: ++shown }));
  });
  await settled();
  batches.length = 0;
  return {
    logged,
    type: (name, text, seq) => event({ t: "input", id: ids[name], v: text, seq }),
    sent: async () => {
      await settled();
      const values = batches.splice(0).flatMap((b) => b.ops).filter((o) => o[0] === "v");
      return values.map(([, id, value, seq]) => [Object.keys(ids).find((name) => ids[name] === id), value, seq]);
    },
  };
}

const refuse = () => { throw new Error("the database is busy"); };

for (const handler of ["onChangeText", "onChange"]) {
  test(`${handler} that throws: the host gets the app's value again, with no timer from before`, async (t) => {
    const f = await form(t, { name: () => ({ value: "wo", [handler]: refuse }) });
    f.type("name", "work", 1);
    assert.deepEqual(await f.sent(), [["name", "wo", 1]]);
    assert.ok(f.logged.some((line) => line.includes("handler error") && line.includes("the database is busy")), f.logged.join(""));
  });
}

test("two edits refused before the answer goes out: one answer, to the newest", async (t) => {
  const f = await form(t, { name: () => ({ value: "wo", onChangeText: refuse }) });
  f.type("name", "wor", 1);
  f.type("name", "work", 2);
  assert.deepEqual(await f.sent(), [["name", "wo", 2]]);
});

test("an edit the app took before it threw stays", async (t) => {
  const Taking = () => {
    const [value, setValue] = useState("wo");
    return h("input", { ref: Taking.ref, value, onChangeText: (next) => { setValue(next); refuse(); } });
  };
  let id;
  Taking.ref = (node) => { if (node) id = node.id; };
  const f = await form(t, { other: () => ({ value: "" }) });
  await new Promise((tell) => {
    const Form = () => { useEffect(tell, []); return h(Taking); };
    render(h(Form, { key: ++shown }));
  });
  await settled();
  batches.length = 0;
  event({ t: "input", id, v: "work", seq: 1 });
  assert.deepEqual(await f.sent(), []);
});

test("an uncontrolled field is left as it is", async (t) => {
  const f = await form(t, { name: () => ({ defaultValue: "wo", onChangeText: refuse }) });
  f.type("name", "work", 1);
  assert.deepEqual(await f.sent(), []);
});

test("a refusal in one field leaves another's accepted edit", async (t) => {
  const Kept = () => {
    const [value, setValue] = useState("a");
    return { value, onChangeText: setValue };
  };
  const f = await form(t, { refusing: () => ({ value: "wo", onChangeText: refuse }), taking: Kept });
  f.type("taking", "ab", 1);
  f.type("refusing", "work", 2);
  assert.deepEqual(await f.sent(), [["refusing", "wo", 2]]);
});
