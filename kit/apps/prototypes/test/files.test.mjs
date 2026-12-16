// The Files prototype's data: the fixture disk and how sizes, dates and counts are written.
import { test } from "node:test";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { buildFixture, CAMERA_ROLL, CAMERA_ROLL_COUNT, DROP_BOX, FIXTURE, NOW, PLACES } from "../files/fixture.ts";
import { containsPattern, formatCount, formatDate, formatSize, untitledName } from "../files/format.ts";

const open = () => {
  const db = new DatabaseSync(":memory:");
  db.exec(FIXTURE);
  return db;
};

test("the fixture: a few hundred files in nested folders and a folder of 10,000", () => {
  const db = open();
  const total = db.prepare("SELECT count(*) AS n FROM files").get().n;
  const roll = db.prepare("SELECT count(*) AS n FROM files WHERE parent = ?").get(CAMERA_ROLL).n;
  assert.equal(roll, CAMERA_ROLL_COUNT);
  assert.ok(total - roll > 300 && total - roll < 700, `${total - roll} files besides the camera roll`);
  // Every file's parent is a folder; the depth reaches at least five below the disk.
  assert.equal(db.prepare("SELECT count(*) AS n FROM files f LEFT JOIN files p ON p.id = f.parent WHERE f.parent IS NOT NULL AND (p.id IS NULL OR p.folder = 0)").get().n, 0);
  const depth = db.prepare(`WITH RECURSIVE d(id, n) AS (SELECT id, 0 FROM files WHERE parent IS NULL UNION ALL SELECT f.id, d.n + 1 FROM files f JOIN d ON f.parent = d.id) SELECT max(n) AS n FROM d`).get().n;
  assert.ok(depth >= 5, `depth ${depth}`);
  assert.equal(db.prepare("SELECT count(*) AS n FROM files WHERE parent = ?").get(DROP_BOX).n, 0);
  assert.equal(db.prepare("SELECT name FROM files WHERE id = ?").get(PLACES.documents).name, "Documents");
  // Unique names within a folder, as on a disk.
  assert.equal(db.prepare("SELECT count(*) AS n FROM (SELECT parent, name FROM files GROUP BY parent, name HAVING count(*) > 1)").get().n, 0);
});

test("the fixture is the same every time", () => {
  assert.equal(buildFixture().sql, FIXTURE);
});

test("sizes as Finder writes them", () => {
  assert.equal(formatSize(null), "--");
  assert.equal(formatSize(0), "Zero bytes");
  assert.equal(formatSize(512), "512 bytes");
  assert.equal(formatSize(12_345), "12 KB");
  assert.equal(formatSize(1_234_567), "1.2 MB");
  assert.equal(formatSize(2_130_000_000), "2.13 GB");
});

test("dates: today, yesterday, then the date", () => {
  const now = new Date(NOW); // 4:40 PM UTC
  const s = now.getTime() / 1000;
  assert.equal(formatDate(s - 600, now), "Today at 4:30 PM");
  assert.equal(formatDate(s - 86400, now), "Yesterday at 4:40 PM");
  assert.equal(formatDate(s - 86400 * 20 - 3600 * 16, now), "Dec 26, 2025 at 12:40 AM");
});

test("counts and the selection", () => {
  assert.equal(formatCount(1, 0), "1 item");
  assert.equal(formatCount(212, 0), "212 items");
  assert.equal(formatCount(212, 3), "3 of 212 selected");
  assert.equal(formatCount(10_000, 0), "10,000 items");
});

test("new folder names", () => {
  assert.equal(untitledName(["Budget.ods"]), "untitled folder");
  assert.equal(untitledName(["untitled folder", "untitled folder 2"]), "untitled folder 3");
});

test("search patterns escape LIKE's wildcards", () => {
  const db = open();
  const q = db.prepare("SELECT count(*) AS n FROM files WHERE name LIKE ? ESCAPE '\\'");
  assert.equal(q.get(containsPattern("%")).n, 0);
  assert.equal(q.get(containsPattern("IMG_00")).n, 99);
  assert.ok(q.get(containsPattern("recipe")).n >= 1);
});
