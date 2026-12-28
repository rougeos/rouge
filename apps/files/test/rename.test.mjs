import assert from "node:assert/strict";
import { test } from "node:test";
import { sourceOf } from "@rouge-kit/intl";
import { byteNames } from "../src/byteNames.ts";
import { folderIndex, folderRows, shortenedRows } from "../src/folderRows.ts";
import { extension, nameProblem, originalName, renameOptions, shownName } from "../src/rename.ts";

const file = name => ({ name, kind: "file" });

test("the list and editor shorten only single familiar endings of regular files", () => {
  const entries = [
    ...["Lake.jpg", "Garden.PDF", "Book list.txt", "Sketch.PnG", "Photo.jpeg", "Notes.md", "Setup.sh",
      "Report.pdf.sh", "Trail.png.jpg", "Sunset.edit.jpg", ".profile", ".hidden.txt", ".pdf", "Final."].map(file),
    { name: "Folder.pdf", kind: "directory" }, { name: "Link.png", kind: "symlink" }, { name: "Pipe.txt", kind: "other" },
  ];
  const folder = { entries };
  assert.deepEqual(entries.map(row => shownName(row, folder)), [
    "Lake", "Garden", "Book list", "Sketch", ...entries.slice(4).map(row => row.name),
  ]);
  assert.equal(shownName(entries[0], undefined), "Lake.jpg");
  assert.equal(shownName(entries[0], { entries, error: "EACCES" }), "Lake.jpg");
  for (const row of entries) {
    const initial = shownName(row, folder);
    assert.deepEqual(renameOptions(row, initial, initial), { proposed: row.name });
  }
});

test("the whole folder decides conflicts, even across search, sort and a reused row", () => {
  const picture = file("Map.jpg");
  const alone = { entries: [picture] };
  const initial = shownName(picture, alone);
  assert.equal(initial, "Map");
  const short = shortenedRows(alone);
  assert.equal(shortenedRows(alone), short);
  assert.notEqual(short.get("Map.jpg"), picture);
  assert.equal(short.get("Map.jpg").name, "Map.jpg");
  assert.equal(folderIndex(alone).get("Map.jpg"), picture);
  assert.equal(picture.label, undefined);

  const folder = { entries: [
    picture, file("MAP.pdf"), file("map.txt"), file("Café.jpg"), file("Cafe\u0301.png"),
    { name: "HOME", kind: "directory" }, file("Home.txt"), file("Index"), file("Index.pdf"),
  ] };
  assert.deepEqual(folder.entries.map(row => shownName(row, folder)), folder.entries.map(row => row.name));
  for (const direction of ["ascending", "descending"]) {
    const result = folderRows(folder, direction, "Map.jpg");
    assert.deepEqual(result.rows, [picture]);
    assert.equal(result.byName.get("Map.jpg"), picture);
    assert.equal(shownName(result.rows[0], folder), "Map.jpg");
    assert.equal(folderRows(alone, direction, ".jpg").byName.get("Map.jpg"), picture);
  }
  assert.equal(shownName(picture, alone), "Map");
  assert.deepEqual(renameOptions(picture, "Coast", initial), { proposed: "Coast.jpg" });
});

test("an ordinary edit retains a hidden ending, including its spelling", () => {
  const photo = file("Lake.JPG");
  const initial = shownName(photo, { entries: [photo] });
  for (const [draft, proposed] of [
    ["Shore", "Shore.JPG"], ["Lake.jpg", "Lake.jpg"], ["Sunset.edit", "Sunset.edit.JPG"],
    ["", ""], [".", "."], ["..", ".."],
  ]) {
    assert.deepEqual(renameOptions(photo, draft, initial), { proposed });
  }
});

test("a new known extension before the retained one offers both complete names", () => {
  const photo = file("Map.jpg");
  const choices = { proposed: "Map.png", both: "Map.png.jpg" };
  assert.deepEqual(renameOptions(photo, "Map.png", "Map"), choices);
  assert.deepEqual(renameOptions(photo, "Map.png.jpg", "Map"), choices);
  assert.deepEqual(renameOptions(photo, "Map.png.jpg", "Map.jpg"), choices);
  // Paste the entire proposed name over the selected stem, leaving the final .jpg in place.
  assert.deepEqual(renameOptions(photo, "Map.png.jpg.jpg", "Map.jpg"), choices);
  for (const suffix of ["PNG", "pdf", "txt", "md", "zip", "sh"]) {
    const proposed = "View." + suffix;
    assert.deepEqual(renameOptions(photo, proposed, "Map"), { proposed, both: proposed + ".jpg" });
  }
  assert.deepEqual(renameOptions(file("Trail.png.jpg"), "Track.png.jpg", "Trail.png.jpg"), { proposed: "Track.png.jpg" });
  assert.deepEqual(renameOptions(photo, "Map.jpg.jpg", "Map.jpg"), { proposed: "Map.jpg.jpg" });
});

test("changing or removing a visible ending proposes exactly the edited name", () => {
  const photo = file("Map.jpg");
  for (const [draft, ending] of [["Map.png", ".png"], ["Map.bin", ".bin"], ["Map", ""], [".profile", ""], ["Map.", ""]]) {
    const result = renameOptions(photo, draft, "Map.jpg");
    assert.deepEqual(result, { proposed: draft });
    assert.equal(extension(result.proposed), ending);
    assert.notEqual(extension(photo.name), ending);
  }
  assert.equal(extension("report.tar.gz"), ".gz");
  assert.equal(extension(".archive.tar"), ".tar");
  assert.deepEqual(renameOptions(file(".profile"), "Draft.png", ".profile"), { proposed: "Draft.png" });
  const folder = { name: "Work.pdf", kind: "directory" };
  assert.deepEqual(renameOptions(folder, "Plan.png.pdf", folder.name), { proposed: "Plan.png.pdf" });
});

test("each choice has its own exact-key conflict or byte-length error", () => {
  const picture = file("Lake.jpg");
  const names = folderIndex({ entries: [picture, file("Map.pdf"), file("Trail.png.jpg")] });
  const map = renameOptions(picture, "Map.pdf", "Lake");
  const trail = renameOptions(picture, "Trail.png", "Lake");
  assert.equal(sourceOf(nameProblem(names, map.proposed)), "An item with this name already exists.");
  assert.equal(nameProblem(names, map.both), undefined);
  assert.equal(nameProblem(names, trail.proposed), undefined);
  assert.equal(sourceOf(nameProblem(names, trail.both)), "An item with this name already exists.");
  const long = renameOptions(picture, "a".repeat(251) + ".png", "Lake");
  assert.equal(nameProblem(names, long.proposed), undefined);
  assert.equal(sourceOf(nameProblem(names, long.both)), "Choose a shorter name.");
  assert.equal(nameProblem(names, "Lake.jpg", picture.name), undefined);
  assert.equal(nameProblem(names, "lake.jpg", picture.name), undefined);
});

test("invalid names explain the problem before an operation is attempted", () => {
  const names = new Set(["Projects"]);
  for (const [draft, message] of [
    ["", "Enter a name."], [".", "Choose a name other than “.” or “..”."], ["..", "Choose a name other than “.” or “..”."],
    ["Lake/1", "A name can’t contain a slash (/)."], ["\0ff", "This name contains an invalid character."],
    ["x\ud800", "This name contains an invalid character."], ["\udfff", "This name contains an invalid character."],
    ["Projects", "An item with this name already exists."], ["😀".repeat(64), "Choose a shorter name."],
  ]) {
    assert.equal(sourceOf(nameProblem(names, draft)), message);
  }
  assert.equal(nameProblem(names, "😀".repeat(63) + "abc"), undefined);
});

test("escaped bytes keep their original key and visible label, even beside the literal spelling", () => {
  const rows = byteNames([
    { name: Buffer.from([255]) },
    { name: Buffer.from("\\xFF.pdf") },
    { name: Buffer.concat([Buffer.of(254), Buffer.from(".jpg")]) },
    { name: Buffer.from("\\xFE.jpg") },
  ]).map(row => ({ ...row, kind: "file" }));
  const snapshot = { entries: rows };
  assert.equal(shownName(rows[1], snapshot), "\\xFF.pdf");
  assert.equal(extension(originalName(rows[2])), ".jpg");
  assert.deepEqual(renameOptions(rows[2], "Lake.png.jpg", rows[2].label),
    { proposed: "Lake.png", both: "Lake.png.jpg" });
  for (const row of [rows[0], rows[2]]) {
    assert.ok(row.name.startsWith("\0"));
    const initial = shownName(row, snapshot);
    assert.equal(initial, row.label);
    assert.equal(folderIndex(snapshot).get(row.name), row);
    assert.equal(nameProblem(folderIndex(snapshot), initial, row.label), undefined);
    assert.deepEqual(renameOptions(row, initial, initial), { proposed: initial });
    assert.deepEqual(renameOptions(row, "Lake", initial), { proposed: "Lake" });
  }
});
