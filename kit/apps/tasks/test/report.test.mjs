// The coordinators' reports (reports/README.md): a file read (src/report.ts), the rows the
// window reads (src/store.ts), the reports folder watched (src/folder.ts), a task id drawn as a
// link (src/markdown.ts) and a day as a person reads it (src/format.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, renameSync, rmSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { parseReport, reportPlace } from "../src/report.ts";
import { applyReports, createSchema, REPORT_DAYS_SQL, REPORTS_SQL } from "../src/store.ts";
import { ReportsWatch, reportsFolder } from "../src/folder.ts";
import { parseMarkdown, withTaskLinks } from "../src/markdown.ts";
import { dayTitle } from "../src/format.ts";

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

const report = (date, area, body = "## Done\n\n- Things.\n", coordinator = "kit coordinator") =>
  `---\ndate: ${date}\narea: ${area}\ncoordinator: ${coordinator}\n---\n\n# ${area}, ${date}\n\n${body}`;
const days = (db, folder) => db.raw.all(REPORT_DAYS_SQL, [folder]).map((d) => `${d.day}:${d.areas.split(" ").sort().join(",")}`);
const ofDay = (db, folder, day) => db.raw.all(REPORTS_SQL, [folder, day]);

test("a report's place: a day's folder and an area's file, nothing else", () => {
  assert.deepEqual(reportPlace("2026-12-21/kit.md"), { day: "2026-12-21", area: "kit" });
  assert.deepEqual(reportPlace("2026-12-21/hardware-apple.md"), { day: "2026-12-21", area: "hardware-apple" });
  for (const p of ["README.md", "2026-12-21/.kit.md.swp", "2026-12-21/kit.md~", "2026-12-21/Kit.md", "2026-12-21/kit.txt",
    "2026-13-40/kit.md", "21-12-2026/kit.md", "2026-12-21/notes/kit.md", "kit.md"]) {
    assert.equal(reportPlace(p), null, p);
  }
});

test("a report as written: its fields, the Markdown after them, its first heading left out", () => {
  const r = parseReport("2026-12-21", "kit", report("2026-12-21", "kit", "## Done\n\n- The list.\n"));
  assert.deepEqual(r, { day: "2026-12-21", area: "kit", coordinator: "kit coordinator", body: "\n## Done\n\n- The list.\n", problem: null });
  // Windows line ends; a field with no value; an extra field; no heading.
  const w = parseReport("2026-12-21", "os", "---\r\ndate: 2026-12-21\r\narea: os\r\ncoordinator:\r\nmood: good\r\n---\r\n## Done\r\n");
  assert.deepEqual([w.coordinator, w.body, w.problem], [null, "## Done\n", null]);
  // Only a first line's level-one heading goes: a later one, or a second level, stays.
  assert.equal(parseReport("2026-12-21", "kit", report("2026-12-21", "kit", "# Kept\n")).body, "\n# Kept\n");
  assert.equal(parseReport("2026-12-21", "kit", "---\ndate: 2026-12-21\narea: kit\n---\n## Day\n").body, "## Day\n");
});

test("a report whose fields are missing or wrong: shown as written, with what is wrong", () => {
  const p = (text, day = "2026-12-21", area = "kit") => parseReport(day, area, text);
  const none = p("# Kit\n\nNo fields at all.\n");
  assert.deepEqual([none.coordinator, none.body, none.problem], [null, "\nNo fields at all.\n", "The report has no block of fields at the top."]);
  const open = p("---\ndate: 2026-12-21\narea: kit\n\nThe rest.\n");
  assert.equal(open.problem, "The block of fields has no closing “---” line.");
  assert.match(open.body, /The rest\./);
  assert.equal(p("---\ndate: 2026-12-21\nnot a field\narea: kit\n---\nx\n").problem, "Line 3 is not “key: value”.");
  assert.equal(p("---\narea: kit\n---\nx\n").problem, "The field “date” is missing.");
  assert.equal(p(report("2026-12-20", "kit")).problem, "Its date, 2026-12-20, is not the day of its folder.");
  assert.equal(p("---\ndate: 2026-12-21\n---\nx\n").problem, "The field “area” is missing.");
  assert.equal(p(report("2026-12-21", "os")).problem, "Its area, os, is not the area of its file’s name.");
  // The wrong fields do not move the report: it stays the day and the area of its place.
  const moved = p(report("2026-12-20", "os"));
  assert.deepEqual([moved.day, moved.area, moved.coordinator], ["2026-12-21", "kit", "kit coordinator"]);
  // Empty, or not text a person wrote: still a report, with nothing in it.
  assert.equal(p("").problem, "The report has no block of fields at the top.");
  assert.equal(p("---").problem, "The block of fields has no closing “---” line.");
});

test("the rows: the days newest first with their areas, a day's reports, a file gone", () => {
  const db = fresh();
  createSchema(db);
  applyReports(db, "f", [
    { file: "2026-12-20/kit.md", text: report("2026-12-20", "kit") },
    { file: "2026-12-21/os.md", text: report("2026-12-21", "os") },
    { file: "2026-12-21/kit.md", text: report("2026-12-21", "kit") },
    { file: "README.md", text: "# Reports\n" },
    { file: "2026-12-21/notes.txt", text: "x" },
  ]);
  applyReports(db, "g", [{ file: "2026-12-19/kit.md", text: report("2026-12-19", "kit") }]);
  assert.deepEqual(days(db, "f"), ["2026-12-21:kit,os", "2026-12-20:kit"]);
  assert.deepEqual(ofDay(db, "f", "2026-12-21").map((r) => r.area), ["kit", "os"]);
  // Changed, then gone.
  applyReports(db, "f", [{ file: "2026-12-21/kit.md", text: report("2026-12-20", "kit", "Changed.\n") }]);
  const kit = ofDay(db, "f", "2026-12-21").find((r) => r.area === "kit");
  assert.deepEqual([kit.body, kit.problem], ["\nChanged.\n", "Its date, 2026-12-20, is not the day of its folder."]);
  applyReports(db, "f", [{ file: "2026-12-20/kit.md", text: null }]);
  assert.deepEqual(days(db, "f"), ["2026-12-21:kit,os"]);
  assert.deepEqual(days(db, "g"), ["2026-12-19:kit"]);
});

test("the reports folder: beside the task folder, or REPORTS_DIR", () => {
  const was = process.env.REPORTS_DIR;
  try {
    delete process.env.REPORTS_DIR;
    assert.equal(reportsFolder("/r/tasks"), "/r/reports");
    process.env.REPORTS_DIR = "/elsewhere/reports";
    assert.equal(reportsFolder("/r/tasks"), "/elsewhere/reports");
  } finally {
    if (was == null) delete process.env.REPORTS_DIR;
    else process.env.REPORTS_DIR = was;
  }
});

const until = async (what, ok, ms = 3000) => {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (ok()) return;
    await new Promise((r) => setTimeout(r, 20));
  }
  assert.fail(`${what}: not within ${ms} ms`);
};

test("the folder watched: a report written, a day's folder made, a report changed and removed", async () => {
  const dir = mkdtempSync(join(tmpdir(), "tasks-reports-"));
  const db = fresh();
  try {
    mkdirSync(join(dir, "2026-12-20"));
    writeFileSync(join(dir, "2026-12-20", "kit.md"), report("2026-12-20", "kit"));
    writeFileSync(join(dir, "README.md"), "# Reports\n");
    // The rows of a file gone while the app was closed go too.
    createSchema(db);
    applyReports(db, "f", [{ file: "2026-12-18/os.md", text: report("2026-12-18", "os") }]);
    // A long re-scan: what shows in time is the file events' doing.
    const w = new ReportsWatch(db, "f", dir, { rescanMs: 60_000 }).loadSync().start();
    try {
      assert.deepEqual(days(db, "f"), ["2026-12-20:kit"]);
      // Into the day's folder, the way an editor or tools write: a temporary file renamed.
      writeFileSync(join(dir, "2026-12-20", ".os.md.tmp"), report("2026-12-20", "os"));
      renameSync(join(dir, "2026-12-20", ".os.md.tmp"), join(dir, "2026-12-20", "os.md"));
      await until("a report written", () => days(db, "f")[0] === "2026-12-20:kit,os");
      // A new day: its folder is made, then its file.
      mkdirSync(join(dir, "2026-12-21"));
      writeFileSync(join(dir, "2026-12-21", "kit.md"), report("2026-12-21", "kit"));
      await until("a new day's report", () => days(db, "f")[0] === "2026-12-21:kit");
      writeFileSync(join(dir, "2026-12-21", "kit.md"), report("2026-12-21", "kit", "Later.\n"));
      await until("a report changed", () => ofDay(db, "f", "2026-12-21")[0]?.body === "\nLater.\n");
      unlinkSync(join(dir, "2026-12-20", "os.md"));
      await until("a report removed", () => days(db, "f")[1] === "2026-12-20:kit");
      rmSync(join(dir, "2026-12-21"), { recursive: true });
      await until("a day's folder removed", () => days(db, "f").join() === "2026-12-20:kit");
    } finally {
      w.stop();
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the folder watched with no events: the re-scan finds every change; no folder at all is no report", async () => {
  const dir = mkdtempSync(join(tmpdir(), "tasks-reports-"));
  const db = fresh();
  const missing = join(dir, "reports");
  try {
    const w = new ReportsWatch(db, "f", missing, { rescanMs: 50 }).loadSync();
    assert.deepEqual(days(db, "f"), []);
    w.start();
    try {
      // The folder made after the app opened.
      mkdirSync(join(missing, "2026-12-21"), { recursive: true });
      writeFileSync(join(missing, "2026-12-21", "kit.md"), report("2026-12-21", "kit"));
      await until("a report in a folder made later", () => days(db, "f")[0] === "2026-12-21:kit");
      rmSync(missing, { recursive: true });
      await until("the folder removed", () => days(db, "f").length === 0);
    } finally {
      w.stop();
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a task id in a report's text is a link when the board has the task; never in code", () => {
  const blocks = parseMarkdown("T447 landed, T999 not on the board, `T448` in code.\n\n- After T447.\n\n```\nT447\n```\n");
  const out = withTaskLinks(blocks, (id) => id === "T447" || id === "T448");
  assert.deepEqual(out[0].runs, [
    { text: "T447", task: "T447" },
    { text: " landed, T999 not on the board, " },
    { text: "T448", code: true },
    { text: " in code." },
  ]);
  assert.deepEqual(out[1].runs, [{ text: "After " }, { text: "T447", task: "T447" }, { text: "." }]);
  assert.deepEqual(out[2], blocks[2]);
  // Not inside a longer word or number.
  assert.deepEqual(withTaskLinks(parseMarkdown("AT447 T447x T44\n"), () => true)[0].runs, [{ text: "AT447 T447x T44" }]);
});

test("a day as a person reads it: the weekday, the month, the year when it is not this one", () => {
  const now = new Date("2026-12-21T18:00:00Z");
  assert.equal(dayTitle("2026-12-21", now), "Monday, December 21");
  assert.equal(dayTitle("2026-01-04", now), "Sunday, January 4");
  assert.equal(dayTitle("2025-12-31", now), "Wednesday, December 31, 2025");
  // The year is the reader's: just after midnight on New Year's Day, ahead of UTC.
  assert.equal(dayTitle("2026-12-31", new Date("2026-12-31T23:30:00Z"), 3600), "Thursday, December 31, 2026");
});
