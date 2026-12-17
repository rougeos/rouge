// Reading task files (src/parse.ts): every field, and every way a file's fields cannot be read.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseTask, isTaskFileName, stampSeconds, dateSeconds } from "../src/parse.ts";

const NAME = "T012-scroll-bar-insets.md";
const file = (fields, body = "\n## Goal\n\nA goal.\n") => `---\n${fields.join("\n")}\n---\n${body}`;
const GOOD = [
  "id: T012", "title: Scroll bar insets", "status: in-progress", "owner: scrolling agent", "area: kit",
  "created: 2026-12-16", "updated: 2026-12-16T22:41Z",
];
const without = (k) => GOOD.filter((l) => !l.startsWith(`${k}:`));
const replace = (k, v) => GOOD.map((l) => (l.startsWith(`${k}:`) ? `${k}: ${v}` : l));

test("every field of a good file", () => {
  const p = parseTask(NAME, file([...GOOD, "blocked: waiting for the owner", "waiting: the owner", "parent: T009"]));
  assert.equal(p.ok, true);
  const t = p.task;
  assert.deepEqual(
    { id: t.id, num: t.num, title: t.title, status: t.status, owner: t.owner, area: t.area, created: t.created, updated: t.updated, blocked: t.blocked, waiting: t.waiting, parent: t.parent, doneAt: t.doneAt },
    { id: "T012", num: 12, title: "Scroll bar insets", status: "in-progress", owner: "scrolling agent", area: "kit", created: "2026-12-16", updated: "2026-12-16T22:41Z", blocked: "waiting for the owner", waiting: "the owner", parent: "T009", doneAt: null },
  );
  assert.equal(t.updatedAt, Date.parse("2026-12-16T22:41:00Z") / 1000);
  assert.equal(t.body, "\n## Goal\n\nA goal.\n");
});

test("optional fields and sections may be missing; unknown fields are kept out of the way", () => {
  const p = parseTask("T1.md", file(["id: T1", ...GOOD.slice(1), "color: red"], ""));
  assert.equal(p.ok, true);
  assert.equal(p.task.blocked, null);
  assert.equal(p.task.parent, null);
  assert.equal(p.task.body, "");
});

test("a title with a colon, CRLF line endings", () => {
  const p = parseTask(NAME, file(replace("title", "Choose: A or B")).replace(/\n/g, "\r\n"));
  assert.equal(p.ok, true);
  assert.equal(p.task.title, "Choose: A or B");
});

test("done: finished at its last done line, else when it was updated", () => {
  const body = "\n## Log\n\n- 2026-12-10T09:00Z done\n- 2026-12-11T10:00Z unblocked\n- 2026-12-12T08:30Z done\n";
  const p = parseTask(NAME, file(replace("status", "done"), body));
  assert.equal(p.task.doneAt, Date.parse("2026-12-12T08:30:00Z") / 1000);
  const q = parseTask(NAME, file(replace("status", "done")));
  assert.equal(q.task.doneAt, q.task.updatedAt);
});

test("every way the fields cannot be read is an error that says what is wrong", () => {
  const cases = [
    ["T12 notes.md", file(GOOD), /name/],
    [NAME, "no fields\n", /start with/],
    [NAME, "---\nid: T012\n", /closing/],
    [NAME, file([...GOOD, "just words"]), /not “key: value”/],
    [NAME, file([...GOOD, "owner: someone else"]), /twice/],
    ...["id", "title", "status", "owner", "area", "created", "updated"].map((k) => [NAME, file(without(k)), new RegExp(`“${k}” is missing`)]),
    [NAME, file(replace("title", "")), /“title” is empty/],
    [NAME, file(replace("id", "12")), /not T and a number/],
    [NAME, file(replace("id", "T013")), /does not match/],
    [NAME, file(replace("status", "doing")), /status “doing”/],
    [NAME, file(replace("created", "2026-02-30")), /created/],
    [NAME, file(replace("created", "16/12/2026")), /created/],
    [NAME, file(replace("updated", "2026-12-16 22:41")), /updated/],
    [NAME, file(replace("updated", "2026-12-16T24:10Z")), /updated/],
    [NAME, file([...GOOD, "parent: the big one"]), /parent/],
  ];
  for (const [name, text, re] of cases) {
    const p = parseTask(name, text);
    assert.equal(p.ok, false, `${name}: ${text}`);
    assert.match(p.error, re);
  }
});

test("which files a folder shows", () => {
  assert.equal(isTaskFileName("T001-a.md"), true);
  assert.equal(isTaskFileName("notes.md"), true); // shown, as a file that needs attention
  assert.equal(isTaskFileName("README.md"), false);
  assert.equal(isTaskFileName("areas.md"), false);
  assert.equal(isTaskFileName(".task-abc.tmp"), false);
  assert.equal(isTaskFileName(".T001-a.md.swp"), false);
  assert.equal(isTaskFileName("T001-a.md~"), false);
});

test("times", () => {
  assert.equal(stampSeconds("2026-12-16T00:00Z"), dateSeconds("2026-12-16"));
  assert.equal(stampSeconds("2026-12-16T23:59Z") - dateSeconds("2026-12-16"), 86340);
  assert.equal(dateSeconds("2025-02-29"), null);
});
