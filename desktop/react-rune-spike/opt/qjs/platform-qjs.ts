// The runtime seam (packages/rune-react/src/platform.ts) for the QuickJS-ng host (opt/qjs):
// the same exports, over the host functions `__host.*` instead of Node-API, node:sqlite and fs.
// The build (opt/dev/build-opt.mjs --target qjs) puts this module in platform.ts's place.
const h = (globalThis as any).__host;

export const isBun = false;
export const runtimeName = "quickjs-ng";

export interface NativeHost {
  run(title: string, width: number, height: number, args: string[]): void;
  connect(onEvent: (json: string) => void): void;
  apply(batch: string): number;
  request(json: string): string;
  quit(): void;
}

const native: NativeHost = {
  run() { throw new Error("run is the host's (main thread)"); },
  connect(onEvent) { (globalThis as any).__qjs.onEvent = onEvent; h.connect(); },
  apply: (batch) => h.apply(batch),
  request: (json) => h.request(json),
  quit: () => h.quit(),
};

export function loadHost(): NativeHost {
  return native;
}

export function log(...args: unknown[]) {
  h.write(2, args.map((a) => (typeof a === "string" ? a : JSON.stringify(a))).join(" ") + "\n");
}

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

/** SQLite in the host (rusqlite, bundled SQLite); rows cross as JSON. */
export async function openSqlite(path: string): Promise<SyncDb> {
  const id = h.dbOpen(path);
  const p = (x: Param[]) => JSON.stringify(x.map((v) => (typeof v === "bigint" ? Number(v) : v)));
  const db: SyncDb = {
    all: (sql, params = []) => JSON.parse(h.dbAll(id, sql, p(params))),
    get: (sql, params = []) => JSON.parse(h.dbAll(id, sql, p(params)))[0],
    run: (sql, params = []) => ({ changes: h.dbRun(id, sql, p(params)) }),
    exec: (sql) => h.dbExec(id, sql),
    close: () => {},
  };
  db.exec("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;");
  return db;
}

/** Calls `cb` when anything in `dir` changes (inotify in the host). */
export function watchPath(dir: string, cb: (file: string) => void): () => void {
  const id = h.watch(dir);
  (globalThis as any).__qjs.onWatch.set(id, cb);
  return () => (globalThis as any).__qjs.onWatch.delete(id);
}

export async function heapBytes(): Promise<number> {
  return h.heapBytes();
}
