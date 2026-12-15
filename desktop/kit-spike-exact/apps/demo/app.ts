// Data module for the demo: runs on Hermes on native hosts. SQLite through the
// host's storage API; every open goes through one queue (an open locks the file).
import type { Answer, Database, Result, Sources, Storage } from './app.contract.d.ts';

export const grants = 'sqlite.open app:/data/tasks.db';

const DB = 'app:/data/tasks.db';
let queue: Promise<unknown> = Promise.resolve();
function withDb<T>(storage: Storage, work: (db: Database) => Promise<T>): Promise<T> {
  const run = queue.then(async () => {
    const db = await storage.sqlite.open(DB);
    try {
      await db.execute('CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0)');
      // A change counter kept by triggers, so a write from any process is seen by polling one row.
      await db.execute('CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, n INTEGER NOT NULL)');
      await db.execute("INSERT OR IGNORE INTO meta (k, n) VALUES ('version', 0)");
      await db.execute("CREATE TRIGGER IF NOT EXISTS t_ins AFTER INSERT ON tasks BEGIN UPDATE meta SET n = n + 1 WHERE k = 'version'; END");
      await db.execute("CREATE TRIGGER IF NOT EXISTS t_upd AFTER UPDATE ON tasks BEGIN UPDATE meta SET n = n + 1 WHERE k = 'version'; END");
      await db.execute("CREATE TRIGGER IF NOT EXISTS t_del AFTER DELETE ON tasks BEGIN UPDATE meta SET n = n + 1 WHERE k = 'version'; END");
      return await work(db);
    } finally {
      await db.close();
    }
  });
  queue = run.catch(() => {});
  return run;
}

const bake = <T>(fallback: T) => (error: unknown): T => {
  if ((error as { code?: string }).code === 'bake') return fallback;
  throw error;
};

const sources: Sources = {
  slowLoad: ([key]): Promise<Result<'slowLoad'>> =>
    new Promise((resolve) => setTimeout(() => resolve({ text: `Loaded (request ${key})` }), 800)),
  dbVersion: (_a, _s, storage): Promise<Result<'dbVersion'>> =>
    withDb(storage, async (db) => {
      const { rows } = await db.query("SELECT n FROM meta WHERE k = 'version'");
      return { n: Number(rows[0]?.[0] ?? 0) };
    }).catch(bake({ n: 0 })),
  loadTasks: (_a, _s, storage): Promise<Result<'loadTasks'>> =>
    withDb(storage, async (db) => {
      const { rows } = await db.query('SELECT id, title, done FROM tasks ORDER BY id');
      return rows.map(([id, title, done]) => ({ id: String(id), title: String(title), done: Number(done) !== 0 }));
    }).catch(bake([] as Result<'loadTasks'>)),
  addTask: ([title], _s, storage): Promise<Result<'addTask'>> =>
    withDb(storage, async (db) => {
      await db.execute('INSERT INTO tasks (title) VALUES (?)', [title]);
      return { ok: true };
    }),
  setDone: ([id, done], _s, storage): Promise<Result<'setDone'>> =>
    withDb(storage, async (db) => {
      await db.execute('UPDATE tasks SET done = ? WHERE id = ?', [done ? 1 : 0, Number(id)]);
      return { ok: true };
    }),
  bigRows: (): Result<'bigRows'> =>
    Array.from({ length: 10000 }, (_, i) => ({ id: String(i + 1), label: `Row ${i + 1} of 10,000` })),
};

export const answer: Answer = (source, args, store, storage, native) =>
  sources[source](args, store, storage, native);
