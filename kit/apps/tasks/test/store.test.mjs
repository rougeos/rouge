// The database the window reads (src/store.ts), the folder watch (src/folder.ts), the fixture
// and the time format.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, writeFileSync, renameSync, unlinkSync, rmSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { DatabaseSync } from "node:sqlite";
import { listQuery, loadFiles, applyChanges, GROUPS, AREAS_SQL, COUNTS_SQL } from "../src/store.ts";
import { answerWith, createWith, FolderWatch, replyWith, thenRead } from "../src/folder.ts";
import { containsPattern, ago, fullTime, logTime } from "../src/format.ts";
import { FIXTURE_FILES } from "../src/fixture-files.ts";
import { moduleText } from "./fixture-module.mjs";

// The live database's write path without its live queries (live-query's source loads only in the
// app's build): the same SQL, one transaction per batch.
function fresh() {
  const d = new DatabaseSync(":memory:");
  const raw = {
    all: (s, p = []) => d.prepare(s).all(...p),
    get: (s, p = []) => d.prepare(s).get(...p),
    run: (s, p = []) => ({ changes: Number(d.prepare(s).run(...p).changes) }),
    exec: (s) => d.exec(s),
  };
  return {
    raw,
    run: (s, p) => raw.run(s, p),
    transaction: (fn) => {
      d.exec("BEGIN");
      try { const v = fn(); d.exec("COMMIT"); return v; } catch (e) { d.exec("ROLLBACK"); throw e; }
    },
  };
}
const rows = (db, folder, filter = "all", search = "", view = "all") => {
  const q = listQuery(folder, view, filter, search, containsPattern(search));
  return db.raw.all(q.sql, q.params);
};
// A row as `group:id`, with `?` after the group while the task waits on the owner.
const groups = (rs) => rs.map((r) => `${GROUPS[r.grp]}${r.waiting ? "?" : ""}:${r.tid ?? r.file}`);
const areas = (db, folder) => db.raw.all(AREAS_SQL, [folder]).map((a) => `${a.aid}=${a.name}/${a.open}`);
// tools/task sits outside kit/: a copy of kit/ alone names it with TASK_TOOL.
const TOOL = process.env.TASK_TOOL ?? new URL("../../../../tools/task", import.meta.url).pathname;

test("the fixture module is the fixture folder", () => {
  assert.equal(readFileSync(new URL("../src/fixture-files.ts", import.meta.url), "utf8"), moduleText());
});

test("the fixture: groups in order, newest first, done by when it was finished", () => {
  const db = fresh();
  loadFiles(db, "f", FIXTURE_FILES);
  assert.deepEqual(groups(rows(db, "f")), [
    "broken:T015-notes-from-the-review.md",
    "in-progress:T016", "in-progress:T004", "in-progress:T006", "in-progress:T008", "in-progress:T005",
    "queued:T013", "queued?:T010", "queued?:T009", "queued?:T012", "queued:T011", "queued:T007",
    "done:T014", "done:T002", "done:T003", "done:T001",
  ]);
});

test("filter by status (broken files always shown) and search by title, owner, id and body", () => {
  const db = fresh();
  loadFiles(db, "f", FIXTURE_FILES);
  assert.deepEqual(groups(rows(db, "f", "done")), ["broken:T015-notes-from-the-review.md", "done:T014", "done:T002", "done:T003", "done:T001"]);
  // A task waiting on the owner stays in its status group: the queued filter keeps it.
  assert.ok(groups(rows(db, "f", "queued")).includes("queued?:T009"));
  assert.deepEqual(groups(rows(db, "f", "all", "the open apps")), ["queued:T007"]);
  assert.deepEqual(groups(rows(db, "f", "all", "dock")), ["in-progress:T006", "queued:T007"]);
  // A file that cannot be read is found by its name.
  assert.deepEqual(groups(rows(db, "f", "all", "review")), ["broken:T015-notes-from-the-review.md"]);
  assert.deepEqual(groups(rows(db, "f", "all", "scrolling agent")), ["in-progress:T004"]);
  assert.deepEqual(groups(rows(db, "f", "all", "t012")), ["queued?:T012"]);
  assert.deepEqual(groups(rows(db, "f", "all", "bootc install")), ["queued?:T012"]);
  assert.deepEqual(groups(rows(db, "f", "all", "100%")), []);
  assert.deepEqual(groups(rows(db, "f", "all", "zebra")), []);
});

test("priority tasks stand first in their group and in the inbox, and move as the flag changes (T2285)", () => {
  const db = fresh();
  loadFiles(db, "f", FIXTURE_FILES);
  const groupsBefore = groups(rows(db, "f"));
  const inboxBefore = groups(rows(db, "f", "all", "", "inbox"));
  const flag = (start, isSet) => {
    const file = Object.keys(FIXTURE_FILES).find((f) => f.startsWith(start));
    const text = isSet ? FIXTURE_FILES[file].replace("\n---\n", "\npriority: high\n---\n") : FIXTURE_FILES[file];
    applyChanges(db, "f", [{ file, text }]);
  };
  // Two from the middle and end of those in progress, the newest question, and a done one.
  for (const t of ["T005", "T006", "T010", "T001"]) flag(t, true);
  assert.deepEqual(groups(rows(db, "f")), [
    "broken:T015-notes-from-the-review.md",
    "in-progress:T006", "in-progress:T005", "in-progress:T016", "in-progress:T004", "in-progress:T008",
    "queued?:T010", "queued:T013", "queued?:T009", "queued?:T012", "queued:T011", "queued:T007",
    "done:T014", "done:T002", "done:T003", "done:T001",
  ]);
  assert.equal(groups(rows(db, "f", "all", "", "inbox"))[0], "queued?:T010");
  assert.deepEqual(groups(rows(db, "f", "all", "", "area:kit")).filter((r) => r.startsWith("in-progress"))[0], "in-progress:T006");
  assert.deepEqual(rows(db, "f").filter((r) => r.priority).map((r) => r.tid), ["T006", "T005", "T010"]);
  for (const t of ["T005", "T006", "T010", "T001"]) flag(t, false);
  assert.deepEqual(groups(rows(db, "f")), groupsBefore);
  assert.deepEqual(groups(rows(db, "f", "all", "", "inbox")), inboxBefore);
});

test("the inbox, the areas and their counts (D78)", () => {
  const db = fresh();
  loadFiles(db, "f", FIXTURE_FILES);
  // The inbox: the tasks waiting on the owner across areas, oldest question first; T009 waits by
  // the form used before the `waiting` field.
  assert.deepEqual(groups(rows(db, "f", "all", "", "inbox")), ["queued?:T012", "queued?:T009", "queued?:T010"]);
  assert.deepEqual(groups(rows(db, "f", "all", "text size", "inbox")), ["queued?:T010"]);
  assert.deepEqual(groups(rows(db, "f", "done", "", "inbox")), []);
  // The areas in the file's order, each with its open tasks (an area no task names has none; a
  // task in an area not listed, T015's "specs", is in All Tasks only).
  assert.deepEqual(areas(db, "f"), ["os=OS/2", "kit=Kit/7", "apps=Apps/0", "design=Design/2"]);
  assert.deepEqual(groups(rows(db, "f", "all", "", "area:os")), ["in-progress:T005", "queued?:T012"]);
  assert.deepEqual(groups(rows(db, "f", "all", "", "area:design")), ["queued?:T010", "queued?:T009"]);
  assert.deepEqual(groups(rows(db, "f", "done", "", "area:kit")), ["done:T014", "done:T002", "done:T003", "done:T001"]);
  // The list of areas is not a task: sixteen task files.
  assert.deepEqual({ ...db.raw.all(COUNTS_SQL, ["f", "f"])[0] }, { waiting: 3, total: 16 });
  // A changed list of areas replaces the folder's: an area kept keeps its row; one gone goes.
  const kit = db.raw.all(AREAS_SQL, ["f"]).find((a) => a.aid === "kit");
  applyChanges(db, "f", [{ file: "areas.md", text: "- kit: The Kit; coordinator: x\n- os: OS; coordinator: y\n" }]);
  assert.deepEqual(areas(db, "f"), ["kit=The Kit/7", "os=OS/2"]);
  assert.equal(db.raw.all(AREAS_SQL, ["f"])[0].id, kit.id);
  applyChanges(db, "f", [{ file: "areas.md", text: null }]);
  assert.deepEqual(areas(db, "f"), []);
});

test("an update keeps the row's id; a delete removes it; folders are apart", () => {
  const db = fresh();
  loadFiles(db, "a", FIXTURE_FILES);
  loadFiles(db, "b", {});
  const before = rows(db, "a").find((r) => r.tid === "T013");
  const text = FIXTURE_FILES["T013-sound-settings-panel.md"].replace("status: queued", "status: done");
  applyChanges(db, "a", [{ file: "T013-sound-settings-panel.md", text }, { file: "T001-window-frame-drawn-by-the-framework.md", text: null }]);
  const after = rows(db, "a").find((r) => r.tid === "T013");
  assert.equal(after.id, before.id);
  assert.equal(GROUPS[after.grp], "done");
  assert.equal(rows(db, "a").some((r) => r.tid === "T001"), false);
  assert.equal(rows(db, "b").length, 0);
});

test("times in the list and the details", () => {
  const now = new Date("2026-12-16T18:00:00Z");
  const s = (iso) => Date.parse(iso) / 1000;
  assert.equal(ago(s("2026-12-16T17:59:30Z"), now), "Just now");
  assert.equal(ago(s("2026-12-16T17:57:00Z"), now), "3 min ago");
  assert.equal(ago(s("2026-12-16T14:05:00Z"), now), "2:05 PM");
  assert.equal(ago(s("2026-12-15T23:00:00Z"), now), "Yesterday");
  assert.equal(ago(s("2026-12-12T10:00:00Z"), now), "Saturday");
  assert.equal(ago(s("2026-12-01T10:00:00Z"), now), "12/1/26");
  // In a zone two hours east, 23:00 UTC yesterday is today at 1:00 AM.
  assert.equal(ago(s("2026-12-15T23:00:00Z"), now, 120), "1:00 AM");
  assert.equal(fullTime(s("2026-12-16T14:05:00Z"), now), "Today at 2:05 PM");
  assert.equal(fullTime(s("2026-12-04T16:20:00Z"), now), "Dec 4, 2026 at 4:20 PM");
  // A log line's time: always with the clock, in the reader's zone.
  assert.equal(logTime(s("2026-12-16T15:41:00Z"), now), "Today 3:41 PM");
  assert.equal(logTime(s("2026-12-15T09:03:00Z"), now), "Yesterday 9:03 AM");
  assert.equal(logTime(s("2026-12-11T16:30:00Z"), now), "Dec 11 4:30 PM");
  assert.equal(logTime(s("2025-12-11T16:30:00Z"), now), "Dec 11, 2025 4:30 PM");
  assert.equal(logTime(s("2026-12-15T23:30:00Z"), now, 120), "Today 1:30 AM");
  assert.equal(logTime(s("2026-12-16T15:41:00Z"), now, -300), "Today 10:41 AM");
});

// ------------------------------------------------------------------ the watch

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function until(pred, ms = 3000) {
  const end = Date.now() + ms;
  while (Date.now() < end) { if (pred()) return true; await sleep(20); }
  return pred();
}
const task = (args, dir) => execFileSync("python3", [TOOL, "--dir", dir, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

// The watch tests run tools/task: a tool that is not there is a clear failure of its own, first.
test("tools/task is there (TASK_TOOL names it when kit/ is a copy)", () => {
  assert.ok(existsSync(TOOL), `no tools/task at ${TOOL}: set TASK_TOOL to the repository's tools/task`);
});

test("the watch follows tools/task, a rename, a delete, and never shows a file written in two halves as broken", async () => {
  const dir = mkdtempSync(join(tmpdir(), "tasks-watch-"));
  // Stopped whatever happens: a watcher left running keeps the test process alive after a failure.
  let w = null;
  try {
    const db = fresh();
    const seen = [];
    w = new FolderWatch(db, dir, { rescanMs: 500, onApplied: () => seen.push(groups(rows(db, dir))) }).loadSync().start();
    assert.deepEqual(rows(db, dir), []);
    task(["new", "First one", "--owner", "tester", "--area", "kit", "--goal", "g"], dir);
    assert.ok(await until(() => groups(rows(db, dir)).join() === "queued:T001"));
    task(["start", "T001"], dir);
    assert.ok(await until(() => groups(rows(db, dir)).join() === "in-progress:T001"));
    task(["block", "T001", "waiting"], dir);
    task(["start", "T001", "--owner", "the owner"], dir);
    assert.ok(await until(() => groups(rows(db, dir)).join() === "in-progress?:T001"));
    // The tool's way (D78): a question sets `waiting: the owner` and keeps the owner; the answer
    // takes the task out of the inbox.
    task(["unblock", "T001"], dir);
    task(["start", "T001", "--owner", "tester"], dir);
    assert.ok(await until(() => groups(rows(db, dir)).join() === "in-progress:T001"));
    task(["ask", "T001", "Which one?", "--option", "a", "--option", "b"], dir);
    assert.ok(await until(() => groups(rows(db, dir, "all", "", "inbox")).join() === "in-progress?:T001"));
    assert.equal(rows(db, dir)[0].owner, "tester");
    task(["answer", "T001", "--option", "2"], dir);
    assert.ok(await until(() => groups(rows(db, dir)).join() === "in-progress:T001"));
    assert.deepEqual(rows(db, dir, "all", "", "inbox"), []);
    // The list of areas is read and followed too.
    writeFileSync(join(dir, "areas.md"), "- kit: Kit; coordinator: kit coordinator\n");
    assert.ok(await until(() => areas(db, dir).join() === "kit=Kit/1"));
    task(["done", "T001", "--by", "coordinator"], dir);
    assert.ok(await until(() => areas(db, dir).join() === "kit=Kit/0"));
    assert.ok(await until(() => groups(rows(db, dir)).join() === "done:T001"));
    unlinkSync(join(dir, "areas.md"));
    assert.ok(await until(() => areas(db, dir).length === 0));
    const [file] = readdirSync(dir);
    renameSync(join(dir, file), join(dir, "T001-renamed.md"));
    assert.ok(await until(() => rows(db, dir).map((r) => r.file).join() === "T001-renamed.md"));
    // An editor writing in two halves, 50 ms apart.
    const text = readFileSync(join(dir, "T001-renamed.md"), "utf8").replace("title: First one", "title: Second title");
    writeFileSync(join(dir, "T001-renamed.md"), text.slice(0, 30));
    await sleep(50);
    writeFileSync(join(dir, "T001-renamed.md"), text);
    assert.ok(await until(() => rows(db, dir)[0]?.title === "Second title"));
    unlinkSync(join(dir, "T001-renamed.md"));
    assert.ok(await until(() => rows(db, dir).length === 0));
    assert.equal(seen.flat().some((g) => g.startsWith("broken")), false, JSON.stringify(seen));
  } finally {
    w?.stop();
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a folder removed and made again is followed, the re-scan being a minute away", async () => {
  const top = mkdtempSync(join(tmpdir(), "tasks-again-"));
  const dir = join(top, "tasks");
  const file = (id) => writeFileSync(join(dir, `${id}-x.md`), `---\nid: ${id}\ntitle: ${id}\nstatus: queued\narea: kit\ncreated: 2026-12-23\nupdated: 2026-12-23T10:00Z\n---\n`);
  const shown = () => rows(db, dir).map((r) => r.file).join();
  const db = fresh();
  mkdirSync(dir);
  file("T001");
  const w = new FolderWatch(db, dir).loadSync().start();
  try {
    assert.equal(shown(), "T001-x.md");
    rmSync(dir, { recursive: true });
    assert.ok(await until(() => shown() === ""), "the folder removed");
    mkdirSync(dir);
    file("T002");
    assert.ok(await until(() => shown() === "T002-x.md"), "a folder in its place");
    file("T003");
    assert.ok(await until(() => shown().includes("T003-x.md")), "a file made in it");
  } finally {
    w.stop();
    rmSync(top, { recursive: true, force: true });
  }
});

test("the re-scan finds what the events missed, and a broken file is shown after the second read", async () => {
  const dir = mkdtempSync(join(tmpdir(), "tasks-scan-"));
  let w = null;
  try {
    const db = fresh();
    w = new FolderWatch(db, dir, { rescanMs: 100, retryMs: 50 }).loadSync();
    // Not started: no events, only the re-scan, run by hand.
    writeFileSync(join(dir, "T003-x.md"), "---\nid: T003\nnot a field\n---\n");
    w.rescan();
    await sleep(40);
    assert.equal(rows(db, dir).length, 0, "held back after the first read");
    await sleep(150);
    assert.equal(rows(db, dir).length, 1);
    assert.match(rows(db, dir)[0].error, /not “key: value”/);
  } finally {
    w?.stop();
    rmSync(dir, { recursive: true, force: true });
  }
});

test("what the owner sends is shown once it is written, with no event from the system", async () => {
  const top = mkdtempSync(join(tmpdir(), "tasks-own-"));
  const dir = join(top, "tasks");
  // A window that nothing tells of a change: its watch is not started.
  const inDeafWindow = async (does) => {
    const db = fresh();
    const w = new FolderWatch(db, dir).loadSync();
    const isShown = (file, what) => until(() => what.test(db.raw.get("SELECT title || body AS text FROM tasks WHERE file = ?", [file])?.text ?? ""), 1000);
    try { await does(w, isShown); } finally { w.stop(); }
  };
  try {
    task(["new", "A choice", "--owner", "an agent", "--area", "kit", "--goal", "g"], dir);
    task(["ask", "T001", "Which one?", "--option", "This", "--option", "That", "--lean", "1"], dir);
    await inDeafWindow(async (w, isShown) => {
      await thenRead(w, answerWith(dir, TOOL))("T001", { option: 2, text: "calmer" });
      assert.ok(await isShown("T001-a-choice.md", /option 2: That; calmer/), "an answer");
    });
    await inDeafWindow(async (w, isShown) => {
      await thenRead(w, replyWith(dir, TOOL))("T001", "a calmer clock");
      assert.ok(await isShown("T001-a-choice.md", /owner: a calmer clock/), "a message");
    });
    await inDeafWindow(async (w, isShown) => {
      assert.equal(await thenRead(w, createWith(dir, TOOL))({ title: "Another", area: "kit", goal: "" }), "T002");
      assert.ok(await isShown("T002-another.md", /^Another/), "a new task");
    });
    await inDeafWindow(async (w, isShown) => {
      task(["log", "T002", "written by another"], dir);
      await assert.rejects(thenRead(w, replyWith(dir, TOOL))("T009", "x"), /no task T009/);
      assert.ok(await isShown("T002-another.md", /written by another/), "after a write that failed");
    });
  } finally {
    rmSync(top, { recursive: true, force: true });
  }
});
