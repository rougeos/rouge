import { render, onFrame, onCommit, type FrameInfo } from "../src/renderer/index.ts";
import { openDb } from "../src/db/sqlite.ts";
import { Db, setDb } from "../src/db/live.ts";
import { serveAgentSocket } from "../src/agent/socket.ts";
import { allTables, items, tasks, uiState } from "./schema.ts";
import { css } from "./styles.ts";
import { App } from "./App.tsx";

const g = globalThis as any;
if (!g.__appDb) {
  const path = process.env.APP_DB ?? `/tmp/react-spike-${process.pid}.db`;
  const db = new Db(await openDb(path), allTables);
  db.migrate();
  if (db.raw.all("SELECT 1 FROM tasks LIMIT 1").length === 0) {
    db.transaction(() => {
      ["Sketch the shell layout", "Wire the agent socket", "Measure memory per app", "Try Fast Refresh"].forEach((title, i) =>
        db.insert(tasks, { title, done: i === 1, position: i + 1, created_at: new Date() }),
      );
    });
  }
  g.__appDb = db;
  const sock = serveAgentSocket("react-spike");
  console.log(JSON.stringify({ event: "ready", socket: sock, db: path, runtime: runtimeName() }));
}
setDb(g.__appDb);

let first = true;
onFrame((f) => {
  if (!first) return;
  first = false;
  const startAt = Number(process.env.START_AT ?? NaN);
  console.log(
    JSON.stringify({
      event: "first-frame",
      sinceExternalStartMs: Number.isFinite(startAt) ? Math.round(f.at - startAt) : null,
      sinceTimeOriginMs: Math.round(f.at - performance.timeOrigin),
      paintMs: +f.paintMs.toFixed(2),
    }),
  );
});

render(<App />, { title: process.env.APP_TITLE ?? "React on Blitz", width: 460, height: 620, css });

if (process.env.BENCH) void bench();

/** Resolve on the first frame that contains a commit made after this call. */
function frameAfterNextCommit(): Promise<FrameInfo> {
  return new Promise((resolve) => {
    let target = Infinity;
    const offC = onCommit((seq) => {
      if (target === Infinity) target = seq;
    });
    const offF = onFrame((f) => {
      if (f.seq >= target) {
        offC();
        offF();
        resolve(f);
      }
    });
  });
}

async function bench() {
  const db: Db = g.__appDb;
  await new Promise((r) => setTimeout(r, 500));
  db.transaction(() => {
    db.raw.exec("DELETE FROM items");
    db.upsert(uiState, { key: "app.tab", value: "bench" });
  });
  await frameAfterNextCommit().catch(() => {});
  await new Promise((r) => setTimeout(r, 300));

  // 1,000 rows appear
  let t0 = Date.now();
  let p = frameAfterNextCommit();
  db.transaction(() => {
    for (let i = 1; i <= 1000; i++) db.insert(items, { id: i, label: `Row number ${i}`, n: i });
  });
  let f = await p;
  const insertMs = f.at - t0;
  await new Promise((r) => setTimeout(r, 300));

  // one row changes
  g.__itemRenders = 0;
  t0 = Date.now();
  p = frameAfterNextCommit();
  db.update(items, 1, { n: 424242 });
  f = await p;
  const updateMs = f.at - t0;
  const itemRendersOnUpdate = g.__itemRenders;
  console.log(
    JSON.stringify({
      event: "bench",
      render1000RowsToFrameMs: Math.round(insertMs),
      updateOneRowToFrameMs: Math.round(updateMs),
      itemComponentsRerenderedOnUpdate: itemRendersOnUpdate,
      lastPaintMs: +f.paintMs.toFixed(1),
    }),
  );
  if (process.env.BENCH_EXIT) process.exit(0);
}

function runtimeName() {
  const v = process.versions as Record<string, string>;
  return v.bun ? `bun ${v.bun}` : v.deno ? `deno ${v.deno}` : `node ${v.node}`;
}
