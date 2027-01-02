// What is kept in the dock, and what the first change to it writes (T780). The store here is a plain
// one in memory, with the words of the desktop's (@rouge-kit/shell-db, store.ts).
import assert from "node:assert/strict";
import test from "node:test";
import { FIRST_KEPT, foldersOf, isHidingOf, keptOf, MAX_FOLDERS, setFolderKept, setFolderView, setHiding, setKept, setSize, setTrash, sizeOf, trashOf } from "../src/tables.ts";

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
/** How each is named there: a word, or a path. */
const named = store => folders(store).map(folder => folder.word ?? Buffer.from(folder.path).toString());
const STANDARD = { documents: "Papers", downloads: "Downloads", projects: undefined };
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

test("the size is whole points from 32 to 72, 48 at first, and the words of an earlier dock go on meaning 48 and 40", () => {
  const of = value => sizeOf([{ id: "size", value }]);
  assert.equal(sizeOf([]), 48);
  assert.deepEqual(["regular", "small", "huge", "", "44.5"].map(of), [48, 40, 48, 48, 48]);
  assert.deepEqual(["32", "57", "72", "8", "900"].map(of), [32, 57, 72, 32, 72]);
  const store = plainStore();
  setSize(store, 57);
  assert.equal(sizeOf(store.all("dockSettings")), 57);
});

test("Downloads is in the dock until the person takes it away, and no row says so", () => {
  const store = plainStore();
  assert.deepEqual(folders(store), [{ id: "downloads", word: "downloads", view: "grid" }]);
  assert.equal(store.written.length, 0);
});

test("a folder taken away stays away, and the apps are as they were", () => {
  const store = plainStore();
  assert.equal(setFolderKept(store, STANDARD, "Downloads", false), "letGo");
  assert.deepEqual(folders(store), []);
  setFolderView(store, "downloads", "list");
  assert.deepEqual(folders(store), [], "a view does not bring it back");
  assert.deepEqual(kept(store), FIRST_KEPT);
  assert.ok(store.written.every(([depth]) => depth === 1), JSON.stringify(store.written));
});

test("how a folder opens is kept, and a word that this program does not know is the grid", () => {
  const store = plainStore();
  setFolderView(store, "downloads", "list");
  assert.deepEqual(folders(store), [{ id: "downloads", word: "downloads", view: "list" }]);
  setFolderView(store, "downloads", "grid");
  assert.deepEqual(folders(store), [{ id: "downloads", word: "downloads", view: "grid" }]);
  store.put("dockFolders", { id: "downloads", position: 0, view: "fan" });
  store.put("dockFolders", { id: "later", position: 1, view: "grid" });
  assert.deepEqual(folders(store), [{ id: "downloads", word: "downloads", view: "grid" }]);
});

test("any folder is kept after the others, once, and comes back as it is on the disk", () => {
  const store = plainStore();
  const bytes = Uint8Array.from([0x41, 0xff, 0x2f, 0x42]);
  for (const path of ["Projects/Été", bytes, "Papers", "Projects/Été", bytes, "Papers", "Downloads"]) {
    assert.equal(setFolderKept(store, STANDARD, path, true), "kept");
  }
  assert.deepEqual(folders(store), [
    { id: "downloads", word: "downloads", view: "grid" },
    { id: "path:Projects/Ã\x89tÃ©", path: Buffer.from("Projects/Été"), view: "grid" },
    { id: "path:A\xff/B", path: Buffer.from(bytes), view: "grid" },
    { id: "documents", word: "documents", view: "grid" },
  ]);
  setFolderView(store, "path:A\xff/B", "list");
  assert.equal(folders(store)[2].view, "list");
  assert.ok(store.written.every(([depth]) => depth === 1), JSON.stringify(store.written));
});

test("Downloads is written once the person keeps it, and stays where a later program has others first", () => {
  const store = plainStore();
  assert.equal(setFolderKept(store, STANDARD, "Projects", false), "letGo");
  assert.equal(store.written.length, 0, "what is not there is let go already");
  assert.equal(setFolderKept(store, STANDARD, "Downloads", true), "kept");
  assert.deepEqual(store.all("dockFolders"), [{ id: "downloads", position: 0, view: "grid" }]);
  assert.deepEqual(store.all("dockSettings").map(({ id }) => id), ["areFoldersArranged"]);
  const written = store.written.length;
  assert.equal(setFolderKept(store, STANDARD, "Downloads", true), "kept");
  assert.equal(store.written.length, written, "a second time writes nothing");
});

test("a folder that has two names in the dock goes with both", () => {
  const store = plainStore();
  setFolderKept(store, STANDARD, "Stuff", true);
  assert.deepEqual(named(store), ["downloads", "Stuff"]);
  // Downloads is set to it.
  const now = { ...STANDARD, downloads: "Stuff" };
  assert.equal(setFolderKept(store, now, "Stuff", true), "kept");
  assert.deepEqual(named(store), ["downloads", "Stuff"]);
  setFolderKept(store, now, "Stuff", false);
  assert.deepEqual(named(store), []);
});

test("of two standard folders at one path one is kept, and it goes with either", () => {
  const store = plainStore();
  const both = { documents: "Stuff", downloads: undefined, projects: "Stuff" };
  setFolderKept(store, both, "Stuff", true);
  setFolderKept(store, both, "Stuff", true);
  assert.deepEqual(named(store), ["downloads", "documents"], "Downloads stays, though it is nowhere now");
  setFolderKept(store, both, "Stuff", false);
  assert.deepEqual(named(store), ["downloads"]);
});

test("the dock holds so many folders, and one of a kind that is not known counts", () => {
  const store = plainStore();
  setFolderKept(store, STANDARD, "Papers", true);
  store.put("dockFolders", { id: "later:x", position: 2, view: "grid" });
  for (let i = 3; i < MAX_FOLDERS; i++) assert.equal(setFolderKept(store, STANDARD, `${i}`, true), "kept");
  const before = named(store);
  assert.equal(setFolderKept(store, STANDARD, "one more", true), "full");
  assert.equal(setFolderKept(store, STANDARD, "3", true), "kept", "one that is there is no more");
  assert.deepEqual(named(store), before);
  // The first ones count where nothing was written yet.
  const other = plainStore();
  for (let i = 1; i < MAX_FOLDERS; i++) other.put("dockFolders", { id: `later:${i}`, position: i, view: "grid" });
  assert.equal(setFolderKept(other, STANDARD, "one more", true), "full");
  assert.equal(other.all("dockFolders").length, MAX_FOLDERS);
  setFolderKept(store, STANDARD, "3", false);
  assert.equal(setFolderKept(store, STANDARD, "one more", true), "kept");
  assert.equal(named(store).at(-1), "one more");
});

test("the Trash is kept as a word and a count, from the first that Files says on", () => {
  const store = plainStore();
  const kept = () => [trashOf(store.all("dockSettings")), store.get("dockSettings", "trash")?.value];
  assert.deepEqual(kept(), [undefined, undefined]);
  // That Files has reported is kept, though it does not say how it is.
  setTrash(store, { state: "unavailable" });
  assert.deepEqual(kept(), [{ state: "unknown" }, "unknown"]);
  setTrash(store, { state: "full", count: 3 });
  assert.deepEqual(kept(), [{ state: "full" }, "full 3"]);
  setTrash(store, { state: "unknown" });
  assert.deepEqual(kept(), [{ state: "full" }, "full 3"], "what was known stays");
  setTrash(store, { state: "empty" });
  assert.deepEqual(kept(), [{ state: "empty" }, "empty"]);
  const written = store.written.length;
  setTrash(store, { state: "empty" });
  assert.equal(store.written.length, written, "the same again is not written");
});
