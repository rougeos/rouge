// A saved network that is chosen at the locked screen, and the one word that goes back (T2219). The feed and the
// network service are stand-ins.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const app = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/shell-feed": `
    export const said = [];
    export let chosen;
    export const watchJoin = listener => { chosen = listener; };
    export const sayJoins = end => said.push(end);`,
  "@rouge-kit/system": `
    export const asked = [];
    export const network = { joinSaved: id => new Promise(end => asked.push({ id, end })) };`,
};
await build({
  stdin: {
    contents: `
      export { joinAtLock } from "./src/joinAtLock.ts";
      export { said, chosen } from "@rouge-kit/shell-feed";
      export { asked } from "@rouge-kit/system";`,
    resolveDir: app, loader: "ts",
  },
  outfile: join(dir, "join.mjs"), bundle: true, platform: "node", format: "esm", logLevel: "error",
  plugins: [{ name: "stand-ins", setup: b => {
    b.onResolve({ filter: /^@rouge-kit\/(shell-feed|system)$/ }, ({ path }) => ({ path, namespace: "stand-in" }));
    b.onLoad({ filter: /.*/, namespace: "stand-in" }, ({ path }) => ({ contents: STAND_INS[path], loader: "js" }));
  } }],
});
const m = await import(pathToFileURL(join(dir, "join.mjs")).href);
m.joinAtLock();

/** What is said of joins that are asked for in this order and end in the order given. */
async function said(ids, ...ends) {
  m.said.length = m.asked.length = 0;
  ids.forEach(id => m.chosen(id));
  assert.deepEqual(m.asked.map(a => a.id), ids);
  for (const [i, result] of ends) {
    m.asked[i].end(result);
    await new Promise(setImmediate);
  }
  return [...m.said];
}

test("a network is asked for by its id, and one word says what became of it", async () => {
  assert.deepEqual(await said(["a1"], [0, { kind: "done", isSaved: true }]), ["done"]);
  for (const result of [{ kind: "notJoined", reason: "notFound" }, { kind: "notJoined", reason: "wrongPassword" }, { kind: "refused", reason: "notAllowed" }, { kind: "unavailable", reason: "notRunning" }]) {
    assert.deepEqual(await said(["a1"], [0, result]), ["failed"], JSON.stringify(result));
  }
  // What is so is in the network's state, which the sign shows.
  assert.deepEqual(await said(["a1"], [0, { kind: "notKnown" }]), ["done"]);
});

test("of two, only what became of the last is said", async () => {
  assert.deepEqual(await said(["a1", "b2"], [0, { kind: "notJoined", reason: "replaced" }]), []);
  assert.deepEqual(await said(["a1", "b2"], [0, { kind: "notJoined", reason: "notFound" }], [1, { kind: "done", isSaved: true }]), ["done"]);
});
