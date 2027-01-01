// What a write through live-query costs (T394, T393, T396; the load of D501): a draft-sized text
// written into one row ten times a second while a list of a few hundred rows is live, in a WAL
// database on disk. Prints, per write, the commit alone (the same statement on a database with no
// live queries) and the whole of `transaction` (commit, the changed-tables notice, the re-run of
// the affected queries), and how many queries re-ran; then the same for an edit of one row of the
// list, which re-runs the list. The React render and the frame are not in it.
//   node tests/bench/live_writes.mjs [ROWS] [WRITES]   # from kit/, after tools/yarn install
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const rows = Number(process.argv[2] ?? 300);
const writes = Number(process.argv[3] ?? 50);
// Under tests/run (gitignored), not the system's temporary folder.
const run = fileURLToPath(new URL("../run", import.meta.url));
mkdirSync(run, { recursive: true });
const dir = mkdtempSync(join(run, "live-writes-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: 'export { LiveDb } from "./src/index.ts"; export { openSqliteSync } from "@rouge-kit/react/platform";',
    resolveDir: fileURLToPath(new URL("../../packages/live-query", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "live.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { LiveDb, openSqliteSync } = await import(pathToFileURL(join(dir, "live.mjs")).href);

const SCHEMA = `
  CREATE TABLE items (id INTEGER PRIMARY KEY, title TEXT NOT NULL, detail TEXT NOT NULL, updated INTEGER NOT NULL);
  CREATE TABLE drafts (id INTEGER PRIMARY KEY, body TEXT NOT NULL);
  INSERT INTO drafts (id, body) VALUES (1, '');`;
const LIST = "SELECT id, title, detail, updated FROM items ORDER BY updated DESC, id";
const DRAFT = "SELECT id, body FROM drafts WHERE id = 1";

function open(name, isLive) {
  const db = new LiveDb(openSqliteSync(join(dir, name)));
  db.raw.exec(SCHEMA);
  db.transaction(() => {
    for (let i = 0; i < rows; i++) {
      db.run("INSERT INTO items (title, detail, updated) VALUES (?, ?, ?)", [`Item ${i}`, `Detail of item ${i}, a line of text`, i], ["items"]);
    }
  });
  if (isLive) {
    for (const [sql, tables] of [[LIST, ["items"]], [DRAFT, ["drafts"]]]) {
      db.subscribe(db.entry(sql, [], tables), () => {});
    }
  }
  return db;
}

const text = (n) => "A paragraph of a draft, typed and pasted. ".repeat(48).slice(0, 2000) + n;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const median = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)];
const p95 = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length * 0.95)];
const ms = (x) => x.toFixed(3);

async function measure(label, statement, params, tables) {
  const plain = open(`${label}-plain.db`, false);
  const live = open(`${label}-live.db`, true);
  const commit = [];
  const whole = [];
  const runs = [];
  for (let i = 0; i < writes; i++) {
    let t = performance.now();
    plain.transaction(() => plain.run(statement, params(i), tables));
    commit.push(performance.now() - t);
    const before = live.stats.queryRuns;
    t = performance.now();
    live.transaction(() => live.run(statement, params(i), tables));
    whole.push(performance.now() - t);
    runs.push(live.stats.queryRuns - before);
    await sleep(100);
  }
  console.log(`${label}: ${writes} writes, 10 a second, with a list of ${rows} rows live`);
  console.log(`  commit alone      median ${ms(median(commit))} ms, p95 ${ms(p95(commit))} ms`);
  console.log(`  transaction       median ${ms(median(whole))} ms, p95 ${ms(p95(whole))} ms (commit, notice, re-runs)`);
  console.log(`  queries re-run    ${[...new Set(runs)].join(" or ")} a write`);
}

await measure("draft", "UPDATE drafts SET body = ? WHERE id = 1", (i) => [text(i)], ["drafts"]);
await measure("list-row", "UPDATE items SET detail = ?, updated = ? WHERE id = 7", (i) => [`Edited ${i}`, rows + i], ["items"]);
