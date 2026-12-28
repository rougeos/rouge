// What is kept in the dock, and what the first change to it writes (T780). The store here is a plain
// one in memory, with the words of the desktop's (@rouge-kit/shell-db, store.ts).
import assert from "node:assert/strict";
import test from "node:test";
import { FIRST_KEPT, foldersOf, isHidingOf, keptOf, removeFolder, setFolderView, setHiding, setKept, sizeOf } from "../src/tables.ts";

function plainStore() {
  const tables = { dockApps: new Map(), dockFolders: new Map(), dockSettings: new Map() };
  let depth = 0;
  const written = [];
  const note = what => written.push([depth, what]);
  return {
    written,
    all: table => [...tables[table].values()],
    get: (table, id) => tables[table].get(id),
    put: (table, row) => { note(`${table}:${row.id}`); tables[table].set(row.id, row); },
    remove: (table, id) => { note(`-${table}:${id}`); tables[table].delete(id); },
    together: change => { depth += 1; try { return change(); } finally { depth -= 1; } },
  };
}
const folders = store => foldersOf(store.all("dockFolders"), store.all("dockSettings"));
const kept = store => keptOf(store.all("dockApps"), store.all("dockSettings"));

test("until the person changes them, the kept apps are the first ones, and no row says so", () => {
  const store = plainStore();
  assert.deepEqual(kept(store), FIRST_KEPT);
  assert.equal(store.all("dockApps").length, 0);
});

test("the first change writes them all with the change, as one", () => {
  const store = plainStore();
  setKept(store, "com.rougeos.Mail", false);
  assert.deepEqual(kept(store), FIRST_KEPT.filter(id => id !== "com.rougeos.Mail"));
  assert.ok(store.written.every(([depth]) => depth === 1), JSON.stringify(store.written));
});

test("an app kept anew is after the others; keeping it again changes nothing", () => {
  const store = plainStore();
  setKept(store, "com.rougeos.Files", false);
  setKept(store, "org.example.Notes", true);
  assert.equal(kept(store).at(-1), "org.example.Notes");
  const before = kept(store);
  setKept(store, "com.rougeos.Browser", true);
  assert.deepEqual(kept(store), before);
});

test("with every app let go the dock keeps none, and the first ones do not come back", () => {
  const store = plainStore();
  FIRST_KEPT.forEach(id => setKept(store, id, false));
  assert.deepEqual(kept(store), []);
  setKept(store, "org.example.Notes", true);
  assert.deepEqual(kept(store), ["org.example.Notes"]);
});

test("it hides once the person chose that, until they choose again; the rest stays as it was", () => {
  const store = plainStore();
  const hides = () => isHidingOf(store.all("dockSettings"));
  assert.equal(hides(), false);
  setHiding(store, true);
  assert.equal(hides(), true);
  assert.deepEqual(kept(store), FIRST_KEPT);
  setHiding(store, false);
  assert.equal(hides(), false);
  assert.equal(isHidingOf([{ id: "isHiding", value: "sometimes" }]), false);
});

test("the size is the regular one but for the word small", () => {
  assert.equal(sizeOf([]), "regular");
  assert.equal(sizeOf([{ id: "size", value: "small" }]), "small");
  assert.equal(sizeOf([{ id: "size", value: "huge" }]), "regular");
});

test("Downloads is in the dock until the person takes it away, and no row says so", () => {
  const store = plainStore();
  assert.deepEqual(folders(store), [{ word: "downloads", view: "grid" }]);
  assert.equal(store.written.length, 0);
});

test("a folder taken away stays away, and the apps are as they were", () => {
  const store = plainStore();
  removeFolder(store, "downloads");
  assert.deepEqual(folders(store), []);
  setFolderView(store, "downloads", "list");
  assert.deepEqual(folders(store), [], "a view does not bring it back");
  assert.deepEqual(kept(store), FIRST_KEPT);
  assert.ok(store.written.every(([depth]) => depth === 1), JSON.stringify(store.written));
});

test("how a folder opens is kept, and a word that this program does not know is the grid", () => {
  const store = plainStore();
  setFolderView(store, "downloads", "list");
  assert.deepEqual(folders(store), [{ word: "downloads", view: "list" }]);
  setFolderView(store, "downloads", "grid");
  assert.deepEqual(folders(store), [{ word: "downloads", view: "grid" }]);
  store.put("dockFolders", { id: "downloads", position: 0, view: "fan" });
  store.put("dockFolders", { id: "later", position: 1, view: "grid" });
  assert.deepEqual(folders(store), [{ word: "downloads", view: "grid" }]);
});
