// The app's non-UI side: a small Node process with system access (here, a SQLite file through
// node:sqlite) that the page talks to over HTTP and server-sent events.
//   node server.mjs PORT DBDIR            one process; each app gets its own database file
// Run one per app (the "UI + a Node process per app" variant) or one for all apps (the "shared
// service" variant): the protocol is the same, the page names its app in every request.
import { createServer } from "node:http";
import { DatabaseSync } from "node:sqlite";
import { join } from "node:path";
import { mkdirSync } from "node:fs";

const port = Number(process.argv[2] ?? 8200);
const dir = process.argv[3] ?? "/tmp/web-eval-db";
mkdirSync(dir, { recursive: true });

const dbs = new Map();
const streams = new Map();

function open(app) {
  let db = dbs.get(app);
  if (db) return db;
  db = new DatabaseSync(join(dir, `${app.replace(/[^a-z0-9-]/gi, "_")}.db`));
  db.exec(`CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, notes TEXT NOT NULL DEFAULT '', done INTEGER NOT NULL DEFAULT 0);
           CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, label TEXT NOT NULL, value INTEGER NOT NULL);`);
  if (db.prepare("SELECT count(*) AS n FROM tasks").get().n === 0) {
    db.exec("BEGIN");
    const t = db.prepare("INSERT INTO tasks (id, title, done) VALUES (?, ?, ?)");
    for (let i = 1; i <= 1000; i++) t.run(i, `Task ${i}: write, compile, run, measure`, i % 3 === 0 ? 1 : 0);
    const it = db.prepare("INSERT INTO items (id, label, value) VALUES (?, ?, ?)");
    for (let i = 1; i <= 10000; i++) it.run(i, `Item ${i}`, (i * 7919) % 1000);
    db.exec("COMMIT");
  }
  dbs.set(app, db);
  return db;
}

const changed = (app, table) => { for (const res of streams.get(app) ?? []) res.write(`data: ${table}\n\n`); };
const FILTER = { all: "", open: "WHERE done = 0", done: "WHERE done = 1" };

const ops = {
  tasks: (db, f) => db.prepare(`SELECT id, title, notes, done FROM tasks ${FILTER[f] ?? ""} ORDER BY id`).all(),
  openCount: (db) => db.prepare("SELECT count(*) AS n FROM tasks WHERE done = 0").get().n,
  items: (db) => db.prepare("SELECT id, label, value FROM items ORDER BY id").all(),
  addTask: (db, title) => (db.prepare("INSERT INTO tasks (title) VALUES (?)").run(title), "tasks"),
  toggleTask: (db, id) => (db.prepare("UPDATE tasks SET done = 1 - done WHERE id = ?").run(id), "tasks"),
  saveTask: (db, id, title, notes) => (db.prepare("UPDATE tasks SET title = ?, notes = ? WHERE id = ?").run(title, notes, id), "tasks"),
  renameTask: (db, id, title) => (db.prepare("UPDATE tasks SET title = ? WHERE id = ?").run(title, id), "tasks"),
  deleteTask: (db, id) => (db.prepare("DELETE FROM tasks WHERE id = ?").run(id), "tasks"),
  bumpItem: (db, id) => (db.prepare("UPDATE items SET value = value + 1 WHERE id = ?").run(id), "items"),
};
const WRITES = new Set(["addTask", "toggleTask", "saveTask", "renameTask", "deleteTask", "bumpItem"]);

createServer((req, res) => {
  res.setHeader("Access-Control-Allow-Origin", "*");
  const url = new URL(req.url, "http://x");
  if (url.pathname === "/events") {
    const app = url.searchParams.get("app") ?? "demo";
    open(app);
    res.writeHead(200, { "Content-Type": "text/event-stream", "Cache-Control": "no-cache" });
    res.write(": ok\n\n");
    if (!streams.has(app)) streams.set(app, new Set());
    streams.get(app).add(res);
    req.on("close", () => streams.get(app).delete(res));
    return;
  }
  if (url.pathname === "/q" && req.method === "POST") {
    let body = "";
    req.on("data", (c) => (body += c));
    req.on("end", () => {
      const { app, op, args } = JSON.parse(body);
      const db = open(app);
      const r = ops[op](db, ...(args ?? []));
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify(WRITES.has(op) ? true : r));
      if (WRITES.has(op)) changed(app, r);
    });
    return;
  }
  res.writeHead(404).end();
}).listen(port, "127.0.0.1");
