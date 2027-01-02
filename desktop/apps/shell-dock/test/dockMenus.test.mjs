// What an app's menu in the dock offers, by how the app is (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { appMenu, appStateText, dockMenu, folderList, folderMenu, ITEM_VALUE, trashMenu } from "../src/dockMenus.ts";

const values = (condition, isKept = true, windows = [], isSystem = true) => appMenu({ name: "Notes", isKept, isSystem, windows }, condition).flatMap(e => ("value" in e ? [e.value] : []));

test("one that opens or hangs offers Force Quit and not Open; one that ended by a fault Dismiss too", () => {
  assert.deepEqual(["closed", "running", "starting", "late", "stuck"].map(c => values(c)), [["open", "keep"], ["open", "keep"], ["quitByForce", "keep"], ["quitByForce", "keep"], ["quitByForce", "keep"]]);
  assert.deepEqual(["ended", "unopened", "unasked", "changed"].map(c => values(c)), Array(4).fill(["open", "dismiss", "keep"]));
});

test("the first line of such a one says how it is, and Keep in Dock is checked while it is kept", () => {
  assert.equal(appMenu({ name: "Notes", isKept: true, windows: [] }, "stuck")[0].group, "Notes is not answering");
  assert.deepEqual(["ended", "unopened", "unasked", "changed"].map(c => appMenu({ name: "Notes", isKept: true, windows: [] }, c)[0].group),
    ["Notes quit unexpectedly", "Notes could not open", "Notes could not ask what it may do", "Notes changed while you were asked about it"]);
  assert.deepEqual([true, false].map(isKept => appMenu({ name: "Notes", isKept, windows: [] }, "closed").at(-1).isChecked), [true, false]);
});

test("one that runs offers its windows in place of Open, the one in front checked; one that hangs does not (T2390)", () => {
  const windows = [{ window: 12, title: "Plans", isInFront: true }, { window: 4, title: " ", isInFront: false, isMinimized: true }, { window: 9, title: "\u{1f600}".repeat(61), isInFront: false }];
  assert.deepEqual(values("running", true, windows), ["window:12", "window:4", "window:9", "move", "keep", "quit"]);
  assert.deepEqual(values("stuck", true, windows), ["move", "quitByForce", "keep"]);
  const lines = appMenu({ name: "Notes", isKept: true, windows }, "running").slice(0, 3);
  assert.deepEqual(lines.map(l => l.isChecked), [true, false, false]);
  // One with no title goes by the app's name, a minimized one says so, and a long one is cut between characters.
  assert.deepEqual(lines.map(l => l.label.message ?? l.label), ["Plans", "{$_0} (minimized)", `${"\u{1f600}".repeat(59)}…`]);
});

test("Move Window is there while the app has a window that can be moved, also as it hangs (T2456)", () => {
  const window = (number, more) => ({ window: number, title: "Plans", isInFront: false, isMinimized: false, isFullscreen: false, ...more });
  const away = [window(1, { isMinimized: true }), window(2, { isFullscreen: true })];
  const has = (condition, windows) => values(condition, true, windows).includes("move");
  assert.deepEqual(["running", "late", "stuck"].map(c => [has(c, away), has(c, [...away, window(3)]), has(c, [])]), Array(3).fill([false, true, false]));
});

test("Quit is the last line of one that runs, but for a part of the system with no window (T2501)", () => {
  const window = { window: 1, title: "Plans", isInFront: true, isMinimized: true, isFullscreen: false };
  assert.deepEqual([values("running", true, [window], true), values("running", true, [window], false)], Array(2).fill(["window:1", "keep", "quit"]));
  assert.deepEqual([values("running", true, [], true), values("running", true, [], false)], [["open", "keep"], ["open", "keep", "quit"]]);
  const others = ["closed", "starting", "late", "stuck", "ended", "unopened", "unasked", "changed"];
  assert.deepEqual(others.filter(c => values(c, true, [window], false).includes("quit")), []);
});

test("nothing is said of one that does not run", () => {
  assert.equal(appStateText("Notes", "closed"), undefined);
  assert.notEqual(appStateText("Notes", "running"), undefined);
});

test("the dock's own menu says whether it hides", () => {
  assert.deepEqual([true, false].map(isHiding => dockMenu(isHiding).map(({ value, isChecked }) => [value, isChecked])), [[["hide", true]], [["hide", false]]]);
});

test("a folder's menu says how it opens", () => {
  const checked = view => folderMenu(view).filter(({ isChecked }) => isChecked).map(({ value }) => value);
  assert.deepEqual([checked("grid"), checked("list")], [["grid"], ["list"]]);
  assert.deepEqual(folderMenu("grid").flatMap(({ value }) => value ?? []), ["files", "grid", "list", "remove"]);
  assert.equal(folderMenu("list").at(-1).label.message, "Remove from Dock");
});

test("a folder as a list has its newest files, the count of all, and itself", () => {
  const items = Array.from({ length: 20 }, (_, i) => ({ id: `${i}`, label: `file ${i}`, name: `file ${i}`, kind: "pdf", picture: undefined }));
  const rows = folderList({ kind: "read", count: 57, items }, kind => kind);
  assert.equal(rows[0].group, "57 items");
  assert.deepEqual(rows.flatMap(({ value }) => value ?? []), [...items.slice(0, 11).map(({ id }) => `${ITEM_VALUE}${id}`), "files"]);
  assert.equal(rows[1].icon, "pdf");
});

test("a folder that has nothing to list says why, and nothing before it is read", () => {
  const said = folder => folderList(folder, kind => kind)[0].group;
  assert.equal(said({ kind: "read", count: 0, items: [] }), "This folder is empty");
  assert.equal(said({ kind: "missing" }), "This folder is missing");
  assert.equal(said({ kind: "unreadable" }), "This folder cannot be read");
  assert.equal(said({ kind: "pending" }), undefined);
});

test("a long name is cut in its middle, by whole characters", () => {
  const [, row] = folderList({ kind: "read", count: 1, items: [{ id: "1", label: `${"a".repeat(80)}😀.pdf`, name: "", kind: "pdf", picture: undefined }] }, kind => kind);
  assert.equal(Array.from(row.label).length, 60);
  assert.ok(row.label.startsWith("aaa") && row.label.endsWith("a😀.pdf") && row.label.includes("…"));
});

test("Quit has Force Quit as its alternate (T2541)", () => {
  const quit = appMenu({ name: "Notes", isKept: true, isSystem: false, windows: [] }, "running").at(-1);
  assert.equal(quit.value, "quit");
  assert.equal(quit.alternate.value, "quitByForce");
  assert.equal(quit.alternate.isDestructive, true);
});

test("Force Quit on an entry of a package names the package, which it ends (T2549)", () => {
  const label = packageName => appMenu({ name: "LibreOffice Calc", packageName, isKept: false, isSystem: false, windows: [] }, "stuck").find(e => e.value === "quitByForce").label;
  assert.equal(label(undefined).message, "Force Quit");
  // (Run with no transform, the name is under a number.)
  assert.deepEqual([label("LibreOffice").message, label("LibreOffice").values], ["Force Quit {$_0}", { _0: "LibreOffice" }]);
});

test("the Trash offers to empty it while it is full, and only to open it while what is in it is not known", () => {
  const offered = (isFull, isUnknown) => trashMenu(isFull, isUnknown).map(({ value, isDisabled = false }) => [value, isDisabled]);
  assert.deepEqual(offered(true, false), [["open", false], ["empty", false]]);
  assert.deepEqual(offered(false, false), [["open", false], ["empty", true]]);
  assert.deepEqual(offered(true, true), [["open", false]]);
  assert.deepEqual(offered(false, true), [["open", false]]);
});
