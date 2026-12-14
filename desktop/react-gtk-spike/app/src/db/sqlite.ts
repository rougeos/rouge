// Thin adapter over the runtime's built-in synchronous SQLite: node:sqlite on Node and Deno,
// bun:sqlite on Bun. Both are in-process and synchronous, so components can read during render.
export type Param = string | number | bigint | null | Uint8Array;

export interface SyncDb {
  all<T = Record<string, unknown>>(sql: string, params?: Param[]): T[];
  run(sql: string, params?: Param[]): { changes: number };
  exec(sql: string): void;
  close(): void;
}

const isBun = typeof (globalThis as any).Bun !== "undefined";

export async function openDb(path: string): Promise<SyncDb> {
  let db: SyncDb;
  const host = (globalThis as any).__host;
  if (host) {
    // QuickJS-ng host: rusqlite behind host functions, values passed as JSON.
    const h = host.dbOpen(path);
    db = {
      all: (sql, params = []) => JSON.parse(host.dbAll(h, sql, JSON.stringify(params))),
      run: (sql, params = []) => ({ changes: host.dbRun(h, sql, JSON.stringify(params)) }),
      exec: (sql) => host.dbExec(h, sql),
      close: () => {},
    };
  } else if (isBun) {
    // Computed so the bundler leaves it alone: GTKX's build refuses a bundle that names a
    // module it cannot resolve (bun:sqlite exists only under Bun).
    const bunSqlite = "bun" + String.fromCharCode(58) + "sqlite";
    const { createRequire } = await import("node:module");
    const { Database } = createRequire(import.meta.url)(bunSqlite);
    const raw = new Database(path, { create: true });
    const cache = new Map<string, any>();
    const stmt = (sql: string) => {
      let s = cache.get(sql);
      if (!s) cache.set(sql, (s = raw.prepare(sql)));
      return s;
    };
    db = {
      all: (sql, params = []) => stmt(sql).all(...params),
      run: (sql, params = []) => ({ changes: Number(stmt(sql).run(...params).changes) }),
      exec: (sql) => raw.exec(sql),
      close: () => raw.close(),
    };
  } else {
    const mod: any = await import("node:sqlite");
    const Database = mod.Database ?? mod.DatabaseSync;
    const raw = new Database(path);
    const cache = new Map<string, any>();
    const stmt = (sql: string) => {
      let s = cache.get(sql);
      if (!s) cache.set(sql, (s = raw.prepare(sql)));
      return s;
    };
    db = {
      all: (sql, params = []) => stmt(sql).all(...params),
      run: (sql, params = []) => ({ changes: Number(stmt(sql).run(...params).changes) }),
      exec: (sql) => raw.exec(sql),
      close: () => raw.close(),
    };
  }
  db.exec("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;");
  return db;
}
