// The one runtime-specific module. Everything that differs between Node, Bun or a future
// runtime lives here; the reconciler, the Tailwind runtime and the data layer only call these.
//
// A third runtime must provide (see README, "What another runtime must provide"):
//   1. loading a Node-API addon (or an equivalent binding to the same four calls: run, connect,
//      apply, request), and a thread for JavaScript other than the main thread, which Rune owns;
//   2. a synchronous SQLite with prepared statements (openSqlite);
//   3. a file watcher (watchPath) for writes to the database from other processes;
//   4. a synchronous write to stderr (log), because a worker's console may be relayed through
//      the blocked main thread;
//   5. queueMicrotask, setTimeout and performance.now (React's scheduler needs nothing else).
import { createRequire } from "node:module";
import { existsSync, writeSync, watch } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const isBun = typeof (globalThis as any).Bun !== "undefined";
export const runtimeName = isBun ? "bun" : "node";

export interface NativeHost {
  run(title: string, width: number, height: number, args: string[]): void;
  connect(onEvent: (json: string) => void): void;
  apply(batch: string): number;
  request(json: string): string;
  quit(): void;
}

function addonPath(): string {
  const env = process.env.RUNE_REACT_ADDON;
  if (env) return env;
  const here = dirname(fileURLToPath(import.meta.url));
  for (const p of [join(here, "rune_react_host.node"), join(here, "../../../rune_react_host.node"), join(process.cwd(), "rune_react_host.node")]) {
    if (existsSync(p)) return p;
  }
  throw new Error("rune_react_host.node not found (set RUNE_REACT_ADDON)");
}

export function loadHost(): NativeHost {
  const g = globalThis as any;
  if (!g.__runeReactHost) g.__runeReactHost = createRequire(import.meta.url)(addonPath());
  return g.__runeReactHost;
}

/** Synchronous log to stderr (safe in a worker whose parent thread is blocked in Rune). */
export function log(...args: unknown[]) {
  const s = args.map((a) => (typeof a === "string" ? a : JSON.stringify(a))).join(" ") + "\n";
  try {
    writeSync(2, s);
  } catch {}
}

/** Route console output of this thread through `log`. */
export function useSyncConsole() {
  for (const k of ["log", "info", "warn", "error", "debug"] as const) (console as any)[k] = (...a: unknown[]) => log(...a.map((x) => (x instanceof Error ? x.stack : x)));
}

export type Param = string | number | bigint | null | Uint8Array;
export interface SyncDb {
  all<T = Record<string, unknown>>(sql: string, params?: Param[]): T[];
  get<T = Record<string, unknown>>(sql: string, params?: Param[]): T | undefined;
  run(sql: string, params?: Param[]): { changes: number };
  exec(sql: string): void;
  close(): void;
}

/** node:sqlite on Node, bun:sqlite on Bun; statements are cached by SQL text. */
export async function openSqlite(path: string): Promise<SyncDb> {
  const mod: any = isBun ? await import("bun:sqlite" as string) : await import("node:sqlite");
  const Ctor = isBun ? mod.Database : (mod.DatabaseSync ?? mod.Database);
  const raw = isBun ? new Ctor(path, { create: true }) : new Ctor(path);
  const cache = new Map<string, any>();
  const stmt = (sql: string) => {
    let s = cache.get(sql);
    if (!s) cache.set(sql, (s = raw.prepare(sql)));
    return s;
  };
  const db: SyncDb = {
    all: (sql, p = []) => stmt(sql).all(...p),
    get: (sql, p = []) => stmt(sql).get(...p) ?? undefined,
    run: (sql, p = []) => ({ changes: Number(stmt(sql).run(...p).changes) }),
    exec: (sql) => raw.exec(sql),
    close: () => raw.close(),
  };
  db.exec("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;");
  return db;
}

/** Calls `cb` when anything in `dir` changes (used for the WAL file of a database). */
export function watchPath(dir: string, cb: (file: string) => void): () => void {
  const w = watch(dir, (_ev, f) => cb(String(f ?? "")));
  return () => w.close();
}

/** JavaScript heap in use, for measurements (V8 on Node, JavaScriptCore on Bun). */
export async function heapBytes(): Promise<number> {
  if (isBun) {
    const jsc: any = await import("bun:jsc" as string);
    return jsc.heapStats().heapSize;
  }
  return process.memoryUsage().heapUsed;
}
