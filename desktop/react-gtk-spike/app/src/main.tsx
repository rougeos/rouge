import * as Gtk from "@gtkx/gi/gtk";
import { createRoot } from "@gtkx/react";
import { Profiler } from "react";
import "./theme.css";
import { openDb } from "./db/sqlite.ts";
import { Db, setDb } from "./db/live.ts";
import { allTables, items, tasks, uiState } from "./app/schema.ts";
import { App } from "./app/App.tsx";
import { frameAfterNextCommit, noteCommit, onFrame } from "./frames.ts";

const g = globalThis as any;
if (!g.__appDb) {
    const path = process.env.APP_DB ?? `/tmp/react-gtk-spike-${process.pid}.db`;
    const db = new Db(await openDb(path), allTables);
    db.migrate();
    if (db.raw.all("SELECT 1 FROM tasks LIMIT 1").length === 0) {
        db.transaction(() => {
            ["Sketch the shell layout", "Wire the agent socket", "Measure memory per app", "Try Fast Refresh"].forEach(
                (title, i) => db.insert(tasks, { title, done: i === 1, position: i + 1, created_at: new Date() }),
            );
        });
    }
    g.__appDb = db;
    console.log(JSON.stringify({ event: "ready", db: path, runtime: runtimeName() }));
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
        }),
    );
});

if (process.env.FRAME_LOG && !g.__frameLog) {
    // One line per frame that shows a new commit: used to time hot reload (tools/hmr.mjs).
    g.__frameLog = true;
    let last = -1;
    onFrame((f) => {
        if (f.seq === last) return;
        last = f.seq;
        console.log(JSON.stringify({ event: "commit-frame", seq: f.seq, at: f.at }));
    });
}

createRoot().render(
    <Profiler id="app" onRender={noteCommit}>
        <App />
    </Profiler>,
);

if (process.env.FRAME_TIMES && !g.__frameTimes) {
    // Every painted frame, for the busy-JavaScript stall test (tools/boundary.sh).
    g.__frameTimes = true;
    onFrame((f) => console.log(JSON.stringify({ event: "frame", at: f.at })));
}

if (process.env.FFI_BENCH) setTimeout(ffiBench, 500);

if (process.env.FRAME_TIMES && !g.__busySignal) {
    // SIGUSR2: keep JavaScript busy for 2 s (tools/boundary.sh).
    g.__busySignal = true;
    process.on("SIGUSR2", () => {
        const t0 = Date.now();
        console.log(JSON.stringify({ event: "busy-start", at: t0 }));
        while (Date.now() - t0 < 2000) {
            // spin
        }
        console.log(JSON.stringify({ event: "busy-end", at: Date.now() }));
    });
}

/** Cost of one call across the boundary: GTKX's generated binding -> napi -> libffi -> GTK. */
function ffiBench() {
    const label = new Gtk.Label();
    const out: Record<string, number> = {};
    const time = (name: string, n: number, fn: (i: number) => void) => {
        for (let i = 0; i < 1000; i++) fn(i); // warm up
        const t0 = process.hrtime.bigint();
        for (let i = 0; i < n; i++) fn(i);
        out[name] = Number(process.hrtime.bigint() - t0) / n / 1000; // µs per call
    };
    const texts = Array.from({ length: 64 }, (_, i) => `Row ${i}`);
    time("getVisible_us", 100_000, () => label.getVisible());
    time("setMarginStart_us", 100_000, (i) => label.setMarginStart(i & 7));
    time("setLabel_us", 100_000, (i) => label.setLabel(texts[i & 63]));
    time("getLabel_us", 100_000, () => label.getLabel());
    console.log(JSON.stringify({ event: "ffi-bench", runtime: runtimeName(), ...out }));
    if (process.env.BENCH_EXIT) process.exit(0);
}

if (process.env.BENCH) void bench();
const nRows = Number(process.env.BENCH_ROWS ?? 0);
if (nRows > 0) rowsBench(nRows);

/** The React-on-Blitz proof's in-process 1,000-row test, on the "1,000 rows" tab. */
async function bench() {
    const db: Db = g.__appDb;
    await new Promise((r) => setTimeout(r, 800));
    let p = frameAfterNextCommit();
    db.transaction(() => {
        db.raw.exec("DELETE FROM items");
        db.upsert(uiState, { key: "app.tab", value: "bench" });
    });
    await p;
    await new Promise((r) => setTimeout(r, 300));

    let t0 = Date.now();
    let c0 = process.cpuUsage();
    p = frameAfterNextCommit();
    db.transaction(() => {
        for (let i = 1; i <= 1000; i++) db.insert(items, { id: i, label: `Row number ${i}`, n: i });
    });
    let f = await p;
    const insertMs = f.at - t0;
    const insertCpu = process.cpuUsage(c0);
    await new Promise((r) => setTimeout(r, 300));

    g.__itemRenders = 0;
    t0 = Date.now();
    c0 = process.cpuUsage();
    p = frameAfterNextCommit();
    db.update(items, 1, { n: 424242 });
    f = await p;
    const updateMs = f.at - t0;
    const updateCpu = process.cpuUsage(c0);
    console.log(
        JSON.stringify({
            event: "bench",
            render1000RowsToFrameMs: Math.round(insertMs),
            render1000RowsCpuMs: Math.round((insertCpu.user + insertCpu.system) / 1000),
            updateOneRowToFrameMs: Math.round(updateMs),
            updateOneRowCpuMs: Math.round((updateCpu.user + updateCpu.system) / 1000),
            itemComponentsRerenderedOnUpdate: g.__itemRenders,
        }),
    );
    if (process.env.BENCH_EXIT) process.exit(0);
}

/** desktop/bench's "rows" phase, in-process as for the React-on-Blitz proof (desktop/bench/apps/react-rows.tsx). */
function rowsBench(n: number) {
    const interval = Number(process.env.BENCH_INTERVAL_MS ?? 100);
    const delay = Number(process.env.BENCH_DELAY_MS ?? 3000);
    let i = 0;
    g.__rowRenders = 0;
    const step = () => {
        if (i === 0) console.log(JSON.stringify({ event: "rows-start" }));
        i++;
        g.__appDb.update(tasks, (i % 10) + 1, { title: `Task ${(i % 10) + 1}, edit ${i}` });
        if (i < n) setTimeout(step, interval);
        else
            setTimeout(
                () => console.log(JSON.stringify({ event: "rows-end", updates: n, rowRenders: g.__rowRenders })),
                interval,
            );
    };
    setTimeout(step, delay);
}

function runtimeName() {
    const v = process.versions as Record<string, string>;
    return v.bun ? `bun ${v.bun}` : v.deno ? `deno ${v.deno}` : `node ${v.node}`;
}
