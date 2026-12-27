// Live queries (src/index.ts): the write path's transactions (T394), what identifies a query
// (T393), one click giving one consistent next render (T396), and a reader made inside a write
// that is undone (T509). The source is compiled with esbuild first (Node's type stripping refuses
// its parameter properties), and hooks are drawn with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { DatabaseSync } from "node:sqlite";
import { Component, Fragment, Profiler, createElement as h, useLayoutEffect } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: 'export * from "./src/index.ts"; export { openSqliteSync } from "@rouge-kit/react/platform";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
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
const { LiveDb, setDb, tellReaders, useLiveQuery, openSqliteSync } = await import(pathToFileURL(join(dir, "live.mjs")).href);

const ITEMS = "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT); CREATE TABLE other (id INTEGER PRIMARY KEY);";
const count = (db, table = "items") => db.raw.get(`SELECT count(*) AS n FROM ${table}`).n;

/** A database in memory, its statements seen: `execs` lists what went through `exec`, and a
 *  query whose SQL is in `failing` throws when it runs. */
function database(schema = ITEMS) {
  const raw = openSqliteSync(":memory:");
  const execs = [];
  const failing = new Set();
  const db = new LiveDb({
    ...raw,
    all: (sql, params) => {
      if (failing.has(sql)) {
        throw new Error(`refresh failed: ${sql}`);
      }
      return raw.all(sql, params);
    },
    exec: (sql) => {
      execs.push(sql);
      raw.exec(sql);
    },
  });
  db.raw.exec(schema);
  return { db, execs, failing };
}

/** Draws `element` over `db`; returns the renderer. */
function draw(db, element) {
  setDb(db);
  let r;
  act(() => { r = create(element); });
  return r;
}

const insert = (db, name) => db.run("INSERT INTO items (name) VALUES (?)", [name], ["items"]);

// T394: transactions.

test("a transaction after a failed begin opens its own, rolls back on error, and later edits publish", () => {
  const file = join(dir, "locked.db");
  const db = new LiveDb(openSqliteSync(file));
  db.raw.exec(ITEMS);
  // Another connection holds the write lock: BEGIN IMMEDIATE fails at once.
  const other = new DatabaseSync(file);
  other.exec("BEGIN IMMEDIATE");
  assert.throws(() => db.transaction(() => insert(db, "never")), /locked|busy/i);
  other.exec("ROLLBACK");
  other.close();

  const e = db.entry("SELECT id, name FROM items", [], ["items"]);
  let calls = 0;
  const off = db.subscribe(e, () => calls++);
  assert.throws(() => db.transaction(() => { insert(db, "abandoned"); throw new Error("abandoned"); }), /abandoned/);
  assert.equal(count(db), 0, "the failed transaction's write was rolled back");
  assert.equal(calls, 0, "a rollback publishes nothing");

  db.transaction(() => insert(db, "kept"));
  assert.equal(calls, 1, "the next transaction publishes once, after its commit");
  assert.deepEqual(e.result.map((r) => r.name), ["kept"]);
  off();
  db.raw.close();
});

test("a failure in the transaction or at its commit rolls back, throws, and publishes nothing", () => {
  const { db, execs } = database(`
    CREATE TABLE parent (id INTEGER PRIMARY KEY);
    CREATE TABLE child (id INTEGER PRIMARY KEY, parent INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);`);
  const e = db.entry("SELECT id FROM child", [], ["child"]);
  let calls = 0;
  db.subscribe(e, () => calls++);
  // The foreign key is checked at COMMIT, which fails and leaves the transaction open.
  assert.throws(() => db.transaction(() => db.run("INSERT INTO child (parent) VALUES (9)", [], ["child"])), /FOREIGN KEY/);
  assert.equal(execs.at(-1), "ROLLBACK");
  assert.equal(count(db, "child"), 0);
  assert.throws(() => db.transaction(() => { db.run("INSERT INTO child (parent) VALUES (NULL)", [], ["child"]); throw new Error("in the transaction"); }), /in the transaction/);
  assert.equal(count(db, "child"), 0);
  assert.equal(calls, 0);
  // Nested transactions are one: an error inside rolls back the outer one.
  assert.throws(() => db.transaction(() => {
    db.run("INSERT INTO child (parent) VALUES (NULL)", [], ["child"]);
    db.transaction(() => { throw new Error("nested"); });
  }), /nested/);
  assert.equal(count(db, "child"), 0);
  db.transaction(() => db.run("INSERT INTO child (parent) VALUES (NULL)", [], ["child"]));
  assert.equal(calls, 1);
  assert.equal(e.result.length, 1);
});

test("a refresh that fails after a commit: the write stands, its caller gets its value, the other readers their update", () => {
  const { db, execs, failing } = database();
  const listed = db.entry("SELECT id, name FROM items", [], ["items"]);
  const counted = db.entry("SELECT count(*) AS n FROM items", [], ["items"]);
  let listedCalls = 0;
  let countedCalls = 0;
  db.subscribe(listed, () => listedCalls++);
  db.subscribe(counted, () => countedCalls++);
  failing.add(counted.sql);

  assert.equal(db.transaction(() => { insert(db, "a"); return 42; }), 42);
  assert.equal(count(db), 1, "saved once");
  assert.ok(!execs.includes("ROLLBACK"), "no rollback after the commit");
  assert.equal(listedCalls, 1);
  assert.equal(listed.result.length, 1);
  assert.equal(countedCalls, 1, "the failing query's readers are told");
  assert.match(String(counted.error), /refresh failed/);
  assert.equal(counted.result[0].n, 0, "its last good result is kept");

  // The same through `run` outside a transaction.
  assert.equal(insert(db, "b").changes, 1);
  assert.equal(count(db), 2);
  assert.equal(listed.result.length, 2);
  assert.equal(countedCalls, 2);

  // The next refresh that works clears the error.
  failing.clear();
  db.transaction(() => insert(db, "c"));
  assert.equal(counted.error, undefined);
  assert.equal(counted.result[0].n, 3);
  assert.equal(countedCalls, 3);
  assert.equal(listedCalls, 3);
});

test("a reader that throws when told of a commit: the write stands, its caller gets its value, the other readers are told (T514)", () => {
  const { db, execs } = database();
  const listed = db.entry("SELECT id, name FROM items", [], ["items"]);
  const counted = db.entry("SELECT count(*) AS n FROM items", [], ["items"]);
  const told = [];
  db.subscribe(listed, () => told.push("before"));
  db.subscribe(listed, () => { throw new Error("reader broke"); });
  db.subscribe(listed, () => told.push("after"));
  db.subscribe(counted, () => told.push("other query"));

  let value;
  let lines = reported(() => { value = db.transaction(() => { insert(db, "a"); return 42; }); });
  assert.equal(value, 42, "the caller gets the transaction's value");
  assert.equal(count(db), 1, "saved once");
  assert.ok(!execs.includes("ROLLBACK"), "no rollback after the commit");
  assert.deepEqual(told.splice(0), ["before", "after", "other query"], "each other reader is told, once");
  assert.equal(lines.filter((l) => l.includes("reader broke")).length, 1, "the reader's exception is reported once");

  // The same through `run` outside a transaction.
  lines = reported(() => { value = insert(db, "b").changes; });
  assert.equal(value, 1);
  assert.equal(count(db), 2);
  assert.deepEqual(told.splice(0), ["before", "after", "other query"]);
  assert.equal(lines.filter((l) => l.includes("reader broke")).length, 1);

  // And for a reader told of a savepoint that was undone in a transaction that wrote nothing else.
  lines = reported(() => {
    value = db.transaction(() => {
      assert.throws(() => db.transaction(() => {
        insert(db, "undone");
        db.subscribe(db.entry("SELECT name FROM items", [], ["items"]), () => { throw new Error("late reader broke"); });
        throw new Error("nested");
      }), /nested/);
      return "outer";
    });
  });
  assert.equal(value, "outer");
  assert.equal(lines.filter((l) => l.includes("late reader broke")).length, 1);
  assert.equal(count(db), 2);
});

test("tellReaders: an app's own readers are told as a query's are (T514)", () => {
  const told = [];
  const lines = reported(() => tellReaders(new Set([
    () => told.push("before"),
    () => { throw new Error("reader broke"); },
    () => { throw "no error object"; },
    () => told.push("after"),
  ])));
  assert.deepEqual(told, ["before", "after"]);
  assert.equal(lines.length, 2, "each exception once");
  assert.match(lines[0], /reader broke/);
  assert.match(lines[1], /no error object/);

  // What ends a round without end reaches the caller, and is not reported as well.
  const overflow = () => overflow();
  assert.deepEqual(reported(() => assert.throws(() => tellReaders([overflow]), /^RangeError: Maximum call stack size exceeded/)), []);
});

// Two mistakes in an app make a round of writes that only an exception ends: a component that writes
// each time it is drawn, and readers that write when they are told. Drawn with the framework's own
// renderer over a host that does nothing, since React's error has another text in each of its builds;
// in a process of its own with a time limit, since what is guarded against is an app that hangs.
const ROUND = `
import { Component, createElement as h, useLayoutEffect } from "react";
import { render } from "../../react/src/reconciler.ts";
import { LiveDb, setDb, useLiveQuery } from "../src/index.ts";
import { openSqliteSync } from "@rouge-kit/react/platform";
globalThis.__kitHost = { connect() {}, apply() {}, request: () => "null", putBytes() {}, dropBytes() {} };
console.error = () => {};
const db = new LiveDb(openSqliteSync(":memory:"));
setDb(db);
db.raw.exec("CREATE TABLE items (id INTEGER PRIMARY KEY, n INTEGER); INSERT INTO items (n) VALUES (0)");
const add = () => db.run("UPDATE items SET n = n + 1", [], ["items"]);

let caught;
class Boundary extends Component {
  state = { hasFailed: false };
  static getDerivedStateFromError(error) { caught = error.message; return { hasFailed: true }; }
  render() { return this.state.hasFailed ? null : this.props.children; }
}
const Writer = () => {
  const n = useLiveQuery("SELECT id, n FROM items", [], ["items"])[0].n;
  useLayoutEffect(() => { add(); });
  return h("text", null, String(n));
};
render(h(Boundary, null, h(Writer)));
for (const end = Date.now() + 10_000; caught === undefined && Date.now() < end; ) await new Promise((done) => setTimeout(done, 5));

const e = db.entry("SELECT id, n FROM items", [], ["items"]);
db.subscribe(e, add);
db.subscribe(e, add);
let thrown;
try { add(); } catch (error) { thrown = error.message; }
process.stdout.write(JSON.stringify({ caught, thrown }), () => process.exit(0));
`;
await build({
  stdin: { contents: ROUND, resolveDir: fileURLToPath(new URL(".", import.meta.url)), loader: "js" },
  outfile: join(dir, "round.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*", "node:*"],
  logLevel: "error",
});

for (const [mode, message] of [["development", /^Maximum update depth exceeded/], ["production", /^Minified React error #185;/]]) {
  test(`writes that go round without end still end, with React's ${mode} build (T514)`, () => {
    const child = spawnSync(process.execPath, [join(dir, "round.mjs")], { env: { ...process.env, NODE_ENV: mode }, encoding: "utf8", timeout: 20_000 });
    assert.equal(child.status, 0, `it ended by itself: ${child.signal ?? ""} ${child.stderr}`);
    const { caught, thrown } = JSON.parse(child.stdout);
    assert.match(String(caught), message, "the component's error boundary has React's error");
    assert.match(String(thrown), /^Maximum call stack size exceeded/, "the write that the readers answer has the overflow");
  });
}

test("a hook whose refresh fails throws to its own reader; the others draw the write", () => {
  const { db, failing } = database();
  class Boundary extends Component {
    state = { error: undefined };
    static getDerivedStateFromError(error) { return { error }; }
    render() { return this.state.error ? h("failed", { message: this.state.error.message }) : this.props.children; }
  }
  const List = () => h("list", { names: useLiveQuery("SELECT id, name FROM items", [], ["items"]).map((r) => r.name).join() });
  const Count = () => h("count", { n: useLiveQuery("SELECT count(*) AS n FROM items", [], ["items"])[0].n });
  const r = draw(db, h(Fragment, null, h(List), h(Boundary, null, h(Count))));
  failing.add("SELECT count(*) AS n FROM items");
  const consoleError = console.error;
  console.error = () => {}; // React reports the caught error
  let value;
  try {
    act(() => { value = db.transaction(() => { insert(db, "a"); return "saved"; }); });
  } finally {
    console.error = consoleError;
  }
  assert.equal(value, "saved");
  const [list, failed] = r.toJSON();
  assert.equal(list.props.names, "a");
  assert.equal(failed.type, "failed");
  assert.match(failed.props.message, /refresh failed/);
  act(() => r.unmount());
});

// T393: a query is its SQL, its parameters and its tables.

const COUNTS = "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT); CREATE VIEW counts_view AS SELECT 1 AS id, count(*) AS n FROM items;";
const COUNT_SQL = "SELECT id, n FROM counts_view";
const NARROW = ["counts_view"];
const WIDE = ["counts_view", "items"];

/** Draws readers of COUNT_SQL with the given tables; `seen[name]` is what each drew last. */
function readers(db, lists) {
  const seen = {};
  const Reader = (props) => {
    seen[props.name] = useLiveQuery(COUNT_SQL, [], props.tables)[0].n;
    return null;
  };
  const tree = (ls) => h(Fragment, null, ...Object.entries(ls).map(([name, tables]) => h(Reader, { key: name, name, tables })));
  const r = draw(db, tree(lists));
  return { seen, r, update: (ls) => act(() => r.update(tree(ls))) };
}

for (const [order, lists] of [["narrow first", { narrow: NARROW, wide: WIDE }], ["wide first", { wide: WIDE, narrow: NARROW }]]) {
  test(`two readers of one query with different tables: each refreshes on its own tables (${order})`, () => {
    const { db } = database(COUNTS);
    const { seen, r } = readers(db, lists);
    act(() => { insert(db, "a"); });
    assert.equal(seen.wide, 1, "the reader that named items sees the write");
    assert.equal(seen.narrow, 0, "the reader that did not name items is not refreshed by it");
    act(() => r.unmount());
  });
}

test("changing the tables of a mounted reader subscribes it to the new ones", () => {
  const { db } = database(COUNTS);
  const { seen, r, update } = readers(db, { reader: NARROW });
  update({ reader: WIDE });
  act(() => { insert(db, "a"); });
  assert.equal(seen.reader, 1);
  update({ reader: NARROW });
  const narrow = seen.reader;
  act(() => { insert(db, "b"); });
  assert.equal(seen.reader, narrow, "back on its narrow list, it no longer follows items");
  act(() => r.unmount());
});

test("equal queries with equal tables share one entry, whatever the tables' order; one unmounting leaves the rest", async () => {
  const { db } = database(COUNTS);
  const runs = db.stats.queryRuns;
  const { seen, update, r } = readers(db, { a: WIDE, b: ["items", "counts_view", "items"], c: NARROW });
  assert.equal(db.stats.queryRuns - runs, 2, "one run for a and b, one for c");
  act(() => { insert(db, "a"); });
  assert.equal(db.stats.queryRuns - runs, 3, "a write to items re-runs the shared entry once");
  assert.deepEqual(seen, { a: 1, b: 1, c: 0 });

  update({ b: ["items", "counts_view", "items"], c: NARROW });
  await Promise.resolve(); // an entry left without readers goes in a microtask
  act(() => { insert(db, "b"); });
  assert.equal(seen.b, 2, "b still follows items after a unmounted");
  update({ b: ["items", "counts_view", "items"] });
  await Promise.resolve();
  act(() => { db.run("DELETE FROM items", [], ["items", "counts_view"]); });
  assert.equal(seen.b, 0, "b still follows its tables after c unmounted");
  act(() => r.unmount());
});

test("an entry dropped after its last reader left does not take a newer entry of the same key with it", async () => {
  const { db } = database(COUNTS);
  const e = db.entry(COUNT_SQL, [], WIDE);
  // Two unsubscriptions of the same entry queue two checks; between them the entry is dropped
  // and a new one made and subscribed.
  db.subscribe(e, () => {})();
  let fresh;
  let calls = 0;
  queueMicrotask(() => {
    fresh = db.entry(COUNT_SQL, [], WIDE);
    db.subscribe(fresh, () => calls++);
  });
  db.subscribe(e, () => {})();
  await Promise.resolve();
  await Promise.resolve();
  assert.notEqual(fresh, e);
  insert(db, "a");
  assert.equal(calls, 1);
  assert.equal(fresh.result[0].n, 1);
});

// Between a render and its subscription (T396): an entry made by a render is dropped in a
// microtask unless someone subscribed, and a subscription that comes later finds the current
// result.

const LIST_SQL = "SELECT id, name FROM items ORDER BY id";
const COUNT_ITEMS_SQL = "SELECT count(*) AS n FROM items";
const names = (rows) => rows.map((r) => r.name).join();

test("an entry made by a render that nobody subscribed to is dropped, and costs no run after", async () => {
  const { db } = database();
  db.entry(LIST_SQL, [], ["items"]);
  await Promise.resolve();
  const runs = db.stats.queryRuns;
  insert(db, "a");
  assert.equal(db.stats.queryRuns, runs);
});

test("a subscription after its entry was dropped re-attaches it, and re-runs it only if its tables were written since", async () => {
  const { db } = database();
  const rendered = db.entry(LIST_SQL, [], ["items"]);
  await Promise.resolve();
  db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]);
  let runs = db.stats.queryRuns;
  let calls = 0;
  const off = db.subscribe(rendered, () => calls++);
  assert.equal(db.stats.queryRuns, runs, "no write to items since its run");
  insert(db, "a");
  assert.equal(calls, 1);
  assert.equal(names(db.current(rendered)), "a");
  off();
  await Promise.resolve();

  const again = db.entry(LIST_SQL, [], ["items"]);
  await Promise.resolve();
  insert(db, "b"); // while no entry of that key is kept
  runs = db.stats.queryRuns;
  db.subscribe(again, () => calls++);
  assert.equal(db.stats.queryRuns - runs, 1, "re-run once, as it subscribes");
  assert.equal(names(db.current(again)), "a,b");
});

test("a late subscription to an entry whose last reader left goes to the entry now under its key", async () => {
  const { db } = database();
  const first = db.entry(LIST_SQL, [], ["items"]);
  const offFirst = db.subscribe(first, () => {});
  const rendered = db.entry(LIST_SQL, [], ["items"]);
  offFirst();
  await Promise.resolve();
  const current = db.entry(LIST_SQL, [], ["items"]);
  db.subscribe(current, () => {});
  let calls = 0;
  db.subscribe(rendered, () => calls++);
  insert(db, "a");
  assert.equal(calls, 1);
  assert.equal(names(db.current(rendered)), "a");
});

test("a write by another process between a render and its subscription is seen", async () => {
  const file = join(dir, "external.db");
  const db = new LiveDb(openSqliteSync(file));
  db.raw.exec(ITEMS);
  const stop = db.watchExternal(file);
  try {
    const rendered = db.entry(LIST_SQL, [], ["items"]);
    await Promise.resolve();
    const other = new DatabaseSync(file);
    other.exec("INSERT INTO items (name) VALUES ('elsewhere')");
    other.close();
    await new Promise((resolve) => setTimeout(resolve, 400));
    db.subscribe(rendered, () => {});
    assert.equal(names(db.current(rendered)), "elsewhere");
  } finally {
    stop();
    db.raw.close();
  }
});

test("two queries of one table that select different columns keep their rows' identity", () => {
  const { db } = database();
  insert(db, "a");
  const full = db.entry(LIST_SQL, [], ["items"]);
  const ids = db.entry("SELECT id FROM items ORDER BY id", [], ["items"]);
  db.subscribe(full, () => {});
  db.subscribe(ids, () => {});
  const [row] = full.result;
  const [idRow] = ids.result;
  insert(db, "b");
  assert.equal(full.result[0], row);
  assert.equal(ids.result[0], idRow);
});

// T396: one click, one consistent next render.

/** A window of three controllers: two read the same list, one the count. Every render of each
 *  is logged with what it drew, and every commit of the window with what was on screen then. */
function drawWindow(db) {
  const renders = [];
  const commits = [];
  const shown = {};
  const useList = () => useLiveQuery(LIST_SQL, [], ["items"]).map((r) => r.name).join();
  const useCount = () => useLiveQuery(COUNT_ITEMS_SQL, [], ["items"])[0].n;
  const Part = (props) => {
    const value = props.use();
    renders.push(`${props.name}=${value}`);
    useLayoutEffect(() => { shown[props.name] = value; });
    return h("part", { name: props.name, value });
  };
  const onRender = () => commits.push({ ...shown });
  const r = draw(db, h(Profiler, { id: "window", onRender },
    h(Part, { name: "first", use: useList }),
    h(Part, { name: "second", use: useList }),
    h(Part, { name: "count", use: useCount })));
  return { r, renders, commits };
}

test("a click that inserts two rows in one transaction: one publish, one render of each reader, all showing both", () => {
  const { db } = database();
  const runs = db.stats.queryRuns;
  const { r, renders, commits } = drawWindow(db);
  assert.equal(db.stats.queryRuns - runs, 2, "the two identical lists share one initial query; the count is the other");
  const publishes = db.stats.publishes;
  renders.length = 0;
  commits.length = 0;

  act(() => { db.transaction(() => { insert(db, "a"); insert(db, "b"); }); });
  assert.equal(db.stats.publishes - publishes, 1, "one publish for the commit");
  assert.equal(db.stats.queryRuns - runs, 4, "one re-run of the shared list, one of the count");
  assert.deepEqual(renders, ["first=a,b", "second=a,b", "count=2"], "one render of each reader, each with both rows");
  assert.deepEqual(commits, [{ first: "a,b", second: "a,b", count: 2 }], "one commit of the window, with both rows everywhere");
  act(() => r.unmount());
});

test("a rollback exposes nothing and an unrelated write leaves the readers alone", () => {
  const { db } = database();
  const { r, renders, commits } = drawWindow(db);
  const runs = db.stats.queryRuns;
  const publishes = db.stats.publishes;
  renders.length = 0;
  commits.length = 0;
  act(() => {
    assert.throws(() => db.transaction(() => { insert(db, "a"); insert(db, "b"); throw new Error("rolled back"); }), /rolled back/);
  });
  act(() => { db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]); });
  assert.deepEqual(renders, []);
  assert.deepEqual(commits, []);
  assert.equal(db.stats.queryRuns, runs, "no query re-ran");
  assert.equal(db.stats.publishes - publishes, 1, "the unrelated write published, to no reader");
  assert.equal(count(db), 0);
  act(() => r.unmount());
});

test("a reader mounted across a commit draws the current result", () => {
  const { db } = database();
  let drawn;
  const Reader = () => {
    drawn = useLiveQuery(LIST_SQL, [], ["items"]).map((x) => x.name).join();
    return null;
  };
  // The writer's layout effect commits after the reader rendered and before it subscribed.
  const Writer = () => {
    useLayoutEffect(() => { db.transaction(() => insert(db, "a")); }, []);
    return null;
  };
  const r = draw(db, h(Fragment, null, h(Reader), h(Writer)));
  assert.equal(drawn, "a");
  act(() => r.unmount());
});

// T435: a nested transaction is a savepoint, and every parameter SQLite takes works in the key.

test("a nested transaction that throws, caught by the outer one, leaves nothing of its own", () => {
  const { db } = database();
  const items = db.entry(LIST_SQL, [], ["items"]);
  const others = db.entry("SELECT id FROM other", [], ["other"]);
  let itemCalls = 0;
  let otherCalls = 0;
  db.subscribe(items, () => itemCalls++);
  db.subscribe(others, () => otherCalls++);
  const runs = db.stats.queryRuns;

  const value = db.transaction(() => {
    insert(db, "before");
    assert.throws(() => db.transaction(() => {
      insert(db, "given up");
      db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]);
      throw new Error("inner");
    }), /inner/);
    insert(db, "after");
    return "outer";
  });
  assert.equal(value, "outer");
  assert.equal(names(items.result), "before,after", "the inner one's write to items is gone, the outer's stay");
  assert.equal(count(db, "other"), 0, "the inner one's write to other is gone");
  assert.equal(itemCalls, 1);
  assert.equal(otherCalls, 0, "a table only the inner one touched is not published");
  assert.equal(db.stats.queryRuns - runs, 1, "only the list re-ran");
});

test("nested transactions that succeed are part of the outer one, at any depth", () => {
  const { db } = database();
  const items = db.entry(LIST_SQL, [], ["items"]);
  let calls = 0;
  db.subscribe(items, () => calls++);
  db.transaction(() => {
    db.transaction(() => {
      insert(db, "a");
      assert.throws(() => db.transaction(() => { insert(db, "dropped"); throw new Error("deepest"); }), /deepest/);
      insert(db, "b");
    });
    db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]);
  });
  assert.equal(names(items.result), "a,b");
  assert.equal(count(db, "other"), 1);
  assert.equal(calls, 1, "one publish, after the outer commit");
  // An inner failure that the outer one does not catch rolls everything back.
  assert.throws(() => db.transaction(() => { insert(db, "c"); db.transaction(() => { insert(db, "d"); throw new Error("uncaught"); }); }), /uncaught/);
  assert.equal(names(items.result), "a,b");
  assert.equal(count(db), 2);
  // And the next transaction is a transaction of its own.
  db.transaction(() => insert(db, "e"));
  assert.equal(names(items.result), "a,b,e");
});

test("every parameter SQLite takes works in a live query and its key", () => {
  const { db } = database("CREATE TABLE things (id INTEGER PRIMARY KEY, name TEXT, data BLOB);");
  db.run("INSERT INTO things (id, name, data) VALUES (?, ?, ?)", [1n, "one", new Uint8Array([1, 2])], ["things"]);
  const BY_ID = "SELECT id, name FROM things WHERE id = ?";
  const big = db.entry(BY_ID, [1n], ["things"]);
  assert.equal(big.result[0].name, "one");
  assert.equal(db.entry(BY_ID, [1n], ["things"]), big, "an equal bigint is the same query");
  assert.notEqual(db.entry(BY_ID, [1], ["things"]), big, "a number is another key");
  assert.notEqual(db.entry(BY_ID, ["1"], ["things"]), big, "and so is a string");
  assert.notEqual(db.entry(BY_ID, [2n], ["things"]), big);
  assert.notEqual(db.entry(BY_ID, [String(2n ** 62n)], ["things"]), db.entry(BY_ID, [2n ** 62n], ["things"]), "a bigint beyond a number's exact range");

  const BY_DATA = "SELECT id, name FROM things WHERE data = ?";
  const bytes = db.entry(BY_DATA, [new Uint8Array([1, 2])], ["things"]);
  assert.equal(bytes.result[0].name, "one");
  assert.equal(db.entry(BY_DATA, [new Uint8Array([1, 2])], ["things"]), bytes, "equal bytes are the same query");
  assert.notEqual(db.entry(BY_DATA, [new Uint8Array([1, 3])], ["things"]), bytes);

  // A bigint parameter in the hook, refreshed by a write.
  let drawn;
  const Reader = () => {
    drawn = useLiveQuery(BY_ID, [1n], ["things"])[0]?.name;
    return null;
  };
  const r = draw(db, h(Reader));
  assert.equal(drawn, "one");
  act(() => { db.run("UPDATE things SET name = ? WHERE id = ?", ["uno", 1n], ["things"]); });
  assert.equal(drawn, "uno");
  act(() => r.unmount());
});

// T509: a reader made inside a write transaction reads what the transaction wrote so far; when
// that is undone, its next read is what SQLite holds.

/** A database whose one item is saved as "saved". */
function saved(schema = ITEMS) {
  const made = database(schema);
  insert(made.db, "saved");
  return made;
}
const rename = (db, name) => db.run("UPDATE items SET name = ?", [name], ["items"]);
const abandon = (db, fn) => assert.throws(() => db.transaction(() => { fn(); throw new Error("abandoned"); }), /abandoned/);

test("a first reader made inside a transaction that rolls back reads SQLite's value as soon as it ends", async () => {
  const { db } = saved();
  let made;
  abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
    assert.equal(names(db.current(made)), "never", "inside, the transaction's own write");
  });
  assert.equal(db.get("SELECT name FROM items").name, "saved");
  assert.equal(names(db.current(made)), "saved", "the next synchronous read is SQLite's");
  assert.equal(names(db.current(db.entry(LIST_SQL, [], ["items"]))), "saved", "and so is a reader made after it, in the same turn");
  await Promise.resolve();
  assert.equal(names(db.current(made)), "saved", "and after the turn");
});

test("a first reader subscribed inside a transaction that rolls back is told, and keeps SQLite's value after the turn", async () => {
  const { db } = saved();
  let made;
  let calls = 0;
  abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
    db.subscribe(made, () => calls++);
  });
  assert.equal(names(db.current(made)), "saved");
  assert.equal(calls, 1, "its reader saw the undone value: it is told once, after the rollback");
  await Promise.resolve();
  assert.equal(names(db.current(made)), "saved", "it outlives the turn with the saved value");
  rename(db, "later");
  assert.equal(names(db.current(made)), "later", "and follows the next write");
  assert.equal(calls, 2);
});

test("a first reader made inside a failed transaction and subscribed after it, in the same turn, keeps SQLite's value", async () => {
  const { db } = saved();
  let made;
  abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
  });
  let calls = 0;
  db.subscribe(made, () => calls++);
  await Promise.resolve();
  assert.equal(names(db.current(made)), "saved");
  assert.equal(calls, 0);
});

test("a component mounted during a transaction that rolls back draws the saved value", async () => {
  const { db } = saved();
  let drawn;
  const Reader = () => {
    drawn = useLiveQuery(LIST_SQL, [], ["items"]).map((x) => x.name).join();
    return null;
  };
  setDb(db);
  let r;
  // The act inside the transaction draws the component and subscribes it there; what the
  // rollback tells it comes outside any act, so it is drawn by React's scheduler, a task later.
  const consoleError = console.error;
  console.error = () => {}; // React reports the update outside act
  try {
    abandon(db, () => {
      rename(db, "never");
      act(() => { r = create(h(Reader)); });
      assert.equal(drawn, "never");
    });
    await new Promise((resolve) => setImmediate(resolve));
  } finally {
    console.error = consoleError;
  }
  assert.equal(drawn, "saved");
  act(() => r.unmount());
});

test("a first reader made inside a nested transaction that is undone reads the outer one's state, and the saved one after it", async () => {
  const { db } = saved();
  let inner;
  let calls = 0;
  db.transaction(() => {
    db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]);
    assert.throws(() => db.transaction(() => {
      rename(db, "never");
      inner = db.entry(LIST_SQL, [], ["items"]);
      db.subscribe(inner, () => calls++);
      throw new Error("inner");
    }), /inner/);
    assert.equal(names(db.current(inner)), "saved", "after the savepoint is undone, the outer transaction's state");
  });
  assert.equal(count(db, "other"), 1, "the outer one committed");
  assert.equal(names(db.current(inner)), "saved");
  assert.equal(calls, 1, "its reader is told once, after the outer commit");
  await Promise.resolve();
  assert.equal(names(db.current(inner)), "saved");

  // Read again at the outer level after the inner one is undone, then the outer one fails.
  let outer;
  abandon(db, () => {
    rename(db, "outer");
    assert.throws(() => db.transaction(() => {
      rename(db, "inner");
      outer = db.entry("SELECT id, name FROM items WHERE id = ?", [1], ["items"]);
      throw new Error("inner");
    }), /inner/);
    assert.equal(names(db.current(outer)), "outer");
  });
  assert.equal(names(db.current(outer)), "saved");
});

test("a first reader made inside a transaction that commits shows the new value, with one run for the commit", () => {
  const { db } = saved();
  const runs = db.stats.queryRuns;
  let made;
  let calls = 0;
  db.transaction(() => {
    rename(db, "kept");
    made = db.entry(LIST_SQL, [], ["items"]);
    db.subscribe(made, () => calls++);
  });
  assert.equal(names(db.current(made)), "kept");
  assert.equal(db.stats.queryRuns - runs, 2, "its first run and one re-run after the commit");
  assert.equal(calls, 0, "what its reader read is what was committed: nothing to tell");
  rename(db, "after");
  assert.equal(names(db.current(made)), "after");
  assert.equal(calls, 1);
});

// T509's siblings.

test("readers of one query with different tables, made inside a failed transaction, both read SQLite's value (T393)", async () => {
  const { db } = database(COUNTS);
  let narrow;
  let wide;
  abandon(db, () => {
    insert(db, "never");
    narrow = db.entry(COUNT_SQL, [], NARROW);
    wide = db.entry(COUNT_SQL, [], WIDE);
    assert.notEqual(narrow, wide);
    assert.equal(db.current(narrow)[0].n, 1);
  });
  assert.equal(db.current(narrow)[0].n, 0, "the reader whose tables the transaction did not name");
  assert.equal(db.current(wide)[0].n, 0, "the reader whose tables it named");

  // Committed, a new narrow reader's read is the commit's: true, though no table of its own moved.
  await Promise.resolve(); // the first ones are dropped
  db.transaction(() => {
    insert(db, "kept");
    narrow = db.entry(COUNT_SQL, [], NARROW);
  });
  assert.equal(db.current(narrow)[0].n, 1);
});

test("a reader made, read and let go inside a failed transaction reads SQLite's value when it comes back", async () => {
  const { db } = saved();
  let made;
  abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
    db.current(made);
    db.subscribe(made, () => {})();
  });
  assert.equal(names(db.current(made)), "saved");
  await Promise.resolve(); // dropped
  let calls = 0;
  db.subscribe(made, () => calls++);
  assert.equal(names(db.current(made)), "saved");
  rename(db, "later");
  assert.equal(calls, 1);
  assert.equal(names(db.current(made)), "later");
});

test("a second reader that joins an entry made inside a failed transaction shares it, with SQLite's value", () => {
  const { db } = saved();
  const runs = db.stats.queryRuns;
  let first;
  abandon(db, () => {
    rename(db, "never");
    first = db.entry(LIST_SQL, [], ["items"]);
    assert.equal(db.entry(LIST_SQL, [], ["items"]), first, "joined inside the transaction");
  });
  const after = db.entry(LIST_SQL, [], ["items"]);
  assert.equal(after, first, "joined after it, in the same turn");
  assert.equal(names(db.current(after)), "saved");
  assert.equal(db.stats.queryRuns - runs, 2, "one run inside, one after the rollback");
});

test("a reader made inside a failed transaction whose re-read fails gives its error, not the undone value (T394)", () => {
  const { db, failing } = saved();
  let made;
  let calls = 0;
  abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
    db.subscribe(made, () => calls++);
    failing.add(LIST_SQL);
  });
  assert.equal(count(db), 1);
  assert.equal(db.get("SELECT name FROM items").name, "saved", "the rollback happened");
  assert.throws(() => db.current(made), /refresh failed/);
  assert.equal(calls, 1);
  failing.clear();
  rename(db, "later");
  assert.equal(names(db.current(made)), "later", "the next write's refresh clears it");

  // A table made inside the transaction is gone after it: its reader gets SQLite's error.
  let gone;
  abandon(db, () => {
    db.raw.exec("CREATE TABLE scratch (id INTEGER PRIMARY KEY)");
    gone = db.entry("SELECT id FROM scratch", [], ["scratch"]);
  });
  assert.throws(() => db.current(gone), /no such table/);
});

/** Runs `fn` with console.error caught; returns what was written to it. */
function reported(fn) {
  const lines = [];
  const consoleError = console.error;
  console.error = (...args) => lines.push(args.map(String).join(" "));
  try {
    fn();
  } finally {
    console.error = consoleError;
  }
  return lines;
}

test("a reader that throws when told of an undone read leaves the caller the transaction's own error", () => {
  const { db } = saved();
  let made;
  let calls = 0;
  const lines = reported(() => abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
    db.subscribe(made, () => { throw new Error("reader broke"); });
    db.subscribe(made, () => calls++);
  }));
  assert.equal(calls, 1, "the other reader is still told");
  assert.match(lines.join("\n"), /reader broke/, "the reader's exception is reported");
  assert.equal(names(db.current(made)), "saved");

  // The same for a read made inside a savepoint that the outer transaction does not catch.
  let inner;
  const nested = reported(() => assert.throws(() => db.transaction(() => {
    rename(db, "outer");
    db.transaction(() => {
      rename(db, "inner");
      inner = db.entry("SELECT id, name FROM items WHERE id = ?", [1], ["items"]);
      db.subscribe(inner, () => { throw new Error("inner reader broke"); });
      throw new Error("inner write");
    });
  }), /inner write/));
  assert.match(nested.join("\n"), /inner reader broke/);
  assert.equal(names(db.current(inner)), "saved");
});

test("a re-read whose read transaction fails to end leaves the caller the transaction's own error", () => {
  const { db } = saved();
  const exec = db.raw.exec;
  let isArmed = false;
  db.raw.exec = (sql) => {
    exec(sql);
    if (sql === "ROLLBACK") {
      isArmed = true;
    } else if (sql === "COMMIT" && isArmed) {
      isArmed = false;
      throw new Error("read commit failed");
    }
  };
  let made;
  reported(() => abandon(db, () => {
    rename(db, "never");
    made = db.entry(LIST_SQL, [], ["items"]);
  }));
  db.raw.exec = exec;
  assert.equal(names(db.current(made)), "saved");
  db.transaction(() => rename(db, "later"));
  assert.equal(names(db.current(made)), "later", "the next transaction is one of its own");
});

test("a read inside a savepoint that is released is the outer one's: a later savepoint undone does not re-run it", () => {
  const { db } = saved();
  let made;
  db.transaction(() => {
    db.transaction(() => {
      rename(db, "kept");
      made = db.entry(LIST_SQL, [], ["items"]);
    });
    const runs = db.stats.queryRuns;
    assert.throws(() => db.transaction(() => { db.run("INSERT INTO other DEFAULT VALUES", [], ["other"]); throw new Error("sibling"); }), /sibling/);
    assert.equal(db.stats.queryRuns, runs, "no re-run for the sibling's undo");
  });
  assert.equal(names(db.current(made)), "kept");

  // Released, then the outer transaction fails: it is re-read.
  abandon(db, () => {
    db.transaction(() => {
      rename(db, "never");
      made = db.entry("SELECT id, name FROM items WHERE id = ?", [1], ["items"]);
    });
  });
  assert.equal(names(db.current(made)), "kept");
});
