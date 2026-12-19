// The app grid's data and keyboard rules (app-grid/apps.ts, app-grid/gridNavigation.ts; T204), and
// the combined launcher's search of the grid's apps (app-grid/combinedApps.ts; T219).
import { test } from "node:test";
import assert from "node:assert/strict";
import { APP_SETS, filterApps, itemsFor, itemName } from "../app-grid/apps.ts";
import { moveInGrid, pageCount, pageOf } from "../app-grid/gridNavigation.ts";
import { gridAppOf, searchAppsOf } from "../app-grid/combinedApps.ts";
import { appSection } from "../launcher/search.ts";

test("the three sets: 12, 42 and 148 apps, unique ids, the Utilities group from six utilities up", () => {
  assert.deepEqual(Object.values(APP_SETS).map(s => s.apps.length), [12, 42, 148]);
  for (const s of Object.values(APP_SETS)) {
    assert.equal(new Set(s.apps.map(a => a.id)).size, s.apps.length, s.id);
    const inGrid = s.items.flatMap(i => (i.kind === "app" ? [i.app.id] : i.folder.apps.map(a => a.id)));
    assert.deepEqual([...inGrid].sort(), s.apps.map(a => a.id).sort(), `${s.id}: every app once in the grid`);
  }
  assert.equal(APP_SETS.new.items.some(i => i.kind === "folder"), false);
  assert.equal(APP_SETS.everyday.items.length, 34);
  assert.equal(itemName(APP_SETS.everyday.items[33]), "Utilities");
  assert.equal(APP_SETS.loaded.items.length, 140);
  assert.deepEqual(APP_SETS.everyday.items.slice(0, 3).map(itemName), ["Files", "Settings", "Browser"]);
});

test("the filter: the start of a name first, then the start of any word; case and accents ignored", () => {
  const apps = APP_SETS.everyday.apps;
  assert.deepEqual(filterApps(apps, "ma").map(a => a.name), ["Mail", "Maps"]);
  assert.deepEqual(filterApps(apps, "MON").map(a => a.name), ["System Monitor"]);
  assert.deepEqual(filterApps(apps, "zzq"), []);
  assert.equal(filterApps(apps, "  ").length, 42);
  assert.equal(itemsFor(APP_SETS.everyday, "").length, 34);
  // While filtering, a group's apps are found and the group is not shown.
  assert.deepEqual(itemsFor(APP_SETS.everyday, "fon").map(itemName), ["Fonts"]);
});

test("the keys over a 7 by 5 page: across rows, down columns, a short last row, pages", () => {
  const g = { columns: 7, rows: 5, count: 34 };
  assert.equal(moveInGrid(0, "ArrowRight", g), 1);
  assert.equal(moveInGrid(6, "ArrowRight", g), 7);
  assert.equal(moveInGrid(7, "ArrowLeft", g), 6);
  assert.equal(moveInGrid(0, "ArrowLeft", g), 0);
  assert.equal(moveInGrid(1, "ArrowDown", g), 8);
  assert.equal(moveInGrid(8, "ArrowUp", g), 1);
  assert.equal(moveInGrid(3, "ArrowUp", g), 3);
  // Row 3's last column has nothing under it on the short last row: its last cell.
  assert.equal(moveInGrid(27, "ArrowDown", g), 33);
  assert.equal(moveInGrid(30, "ArrowDown", g), 30);
  assert.equal(moveInGrid(5, "End", g), 33);
  assert.equal(moveInGrid(20, "Home", g), 0);
  assert.equal(moveInGrid(0, "ArrowDown", { columns: 7, rows: 5, count: 0 }), -1);
  const big = { columns: 7, rows: 5, count: 140 };
  assert.equal(pageCount(big), 4);
  assert.equal(moveInGrid(34, "ArrowRight", big), 35);
  assert.equal(pageOf(35, big), 1);
  assert.equal(moveInGrid(9, "PageDown", big), 44);
  assert.equal(moveInGrid(44, "PageUp", big), 9);
  assert.equal(moveInGrid(130, "PageDown", big), 139);
  // Down stops at a page's last row; it does not turn the page.
  assert.equal(moveInGrid(30, "ArrowDown", big), 30);
});

test("the combined launcher searches the grid's apps with the quick launcher's ranking (T219)", () => {
  const apps = searchAppsOf(APP_SETS.everyday);
  assert.equal(apps.length, 42);
  // One object per app and set: the results list tells unchanged rows by identity.
  assert.equal(searchAppsOf(APP_SETS.everyday), apps);
  assert.deepEqual(appSection("ma", apps).items.slice(0, 2).map(a => a.title), ["Mail", "Maps"]);
  assert.equal(appSection("ma", apps).items[0], apps.find(a => a.title === "Mail"));
  assert.equal(gridAppOf(APP_SETS.everyday, "app-maps").name, "Maps");
  // The launcher's own catalog is still the default.
  assert.equal(appSection("browser").items[0].title, "Web");
});
