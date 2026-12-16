// The Messages prototype's data: the fixture conversations and how times and the thread's rows
// are written.
import { test } from "node:test";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { FIXTURE, LONG, LONG_COUNT, NOW, PEOPLE, UNREAD, buildFixture } from "../messages/fixture.ts";
import { initials, listTime, stampTime, threadRecords } from "../messages/format.ts";

const open = () => {
  const db = new DatabaseSync(":memory:");
  db.exec(FIXTURE);
  return db;
};
const now = new Date(NOW);
const s = (iso) => Date.parse(iso) / 1000;

test("the fixture: sixteen conversations, a long one, unread messages at the end of three", () => {
  const db = open();
  assert.equal(db.prepare("SELECT count(*) AS n FROM conversations").get().n, PEOPLE.length);
  assert.equal(db.prepare("SELECT count(*) AS n FROM messages WHERE conversation = ?").get(LONG).n, LONG_COUNT);
  for (const [c, n] of Object.entries(UNREAD)) {
    const last = db.prepare("SELECT mine, read FROM messages WHERE conversation = ? ORDER BY at DESC, id DESC LIMIT ?").all(Number(c), n);
    assert.ok(last.every((m) => m.mine === 0 && m.read === 0), `conversation ${c}: its last ${n} are theirs and unread`);
    assert.equal(db.prepare("SELECT count(*) AS n FROM messages WHERE conversation = ? AND read = 0").get(Number(c)).n, n);
  }
  // Nothing is in the future; times only go forward within a conversation.
  assert.equal(db.prepare("SELECT count(*) AS n FROM messages WHERE at > ?").get(s(NOW)).n, 0);
  assert.equal(db.prepare(`SELECT count(*) AS n FROM messages a JOIN messages b ON a.conversation = b.conversation AND b.id = a.id + 1 WHERE b.at < a.at`).get().n, 0);
  db.close();
});

test("the fixture is the same on every build", () => {
  assert.equal(buildFixture(), FIXTURE);
});

test("times in the list: the clock today, Yesterday, the weekday, then the date", () => {
  assert.equal(listTime(s("2026-01-15T16:39:00Z"), now), "4:39 PM");
  assert.equal(listTime(s("2026-01-15T00:05:00Z"), now), "12:05 AM");
  assert.equal(listTime(s("2026-01-14T23:59:00Z"), now), "Yesterday");
  assert.equal(listTime(s("2026-01-12T10:00:00Z"), now), "Monday");
  assert.equal(listTime(s("2026-01-08T10:00:00Z"), now), "1/8/26");
  assert.equal(listTime(s("2025-12-25T10:00:00Z"), now), "12/25/25");
});

test("times in the thread", () => {
  assert.equal(stampTime(s("2026-01-15T09:03:00Z"), now), "Today 9:03 AM");
  assert.equal(stampTime(s("2026-01-14T21:10:00Z"), now), "Yesterday 9:10 PM");
  assert.equal(stampTime(s("2026-01-10T12:00:00Z"), now), "Saturday 12:00 PM");
  assert.equal(stampTime(s("2026-01-03T08:30:00Z"), now), "Sat, Jan 3 at 8:30 AM");
  assert.equal(stampTime(s("2025-11-20T08:30:00Z"), now), "Thu, Nov 20, 2025 at 8:30 AM");
});

test("the thread's rows: a time after an hour's gap, more room where the side changes", () => {
  const t0 = s("2026-01-15T10:00:00Z");
  const rows = threadRecords([
    { id: 1, mine: 0, body: "a", at: t0 },
    { id: 2, mine: 0, body: "b", at: t0 + 60 },
    { id: 3, mine: 1, body: "c", at: t0 + 120 },
    { id: 4, mine: 1, body: "d", at: t0 + 120 + 3601 },
  ], now, "Maya Okafor", "You");
  assert.deepEqual(rows.map((r) => [r.hasStamp, r.gap, r.mine]), [[true, "turn", "no"], [false, "same", "no"], [false, "turn", "yes"], [true, "turn", "yes"]]);
  assert.equal(rows[0].stamp, "Today 10:00 AM");
  assert.equal(rows[2].label, "You: c");
  assert.equal(rows[0].label, "Maya Okafor: a");
});

test("initials", () => {
  assert.equal(initials("Maya Okafor"), "MO");
  assert.equal(initials("cher"), "C");
  assert.equal(initials("Ana  Maria Lopez"), "AM");
});
