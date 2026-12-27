// What the desktop says by itself (src/rules.ts), over a real database and a made-up clock. Run
// with Node's type stripping.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BANNERS_AT_ONCE, createNotices, groupsOf, KEPT_AN_APP, KEPT_IN_ALL, KEPT_MS } from "../src/rules.ts";
import { store } from "./sqlite.mjs";

const folders = [];
after(() => folders.forEach(folder => rmSync(folder, { recursive: true, force: true })));
const path = () => {
  folders.push(mkdtempSync(join(tmpdir(), "t1781-")));
  return join(folders.at(-1), "notices.db");
};

const GIB = 1024 ** 3;
const MIB = 1024 ** 2;
const whole = bytes => ({ kind: "whole", bytes });
const disk = (usable, capacity = 500 * GIB) => ({ capacity: whole(capacity), free: whole(usable), shared: whole(0) });
const battery = (changed = {}) => ({ isPresent: true, state: "discharging", warning: "critical", percentage: 4.4, ...changed });
const fault = (id, start = `${id}-1`) => ({ id, start, how: "fault", status: 11 });
const anyApp = () => true;

/** The notices over a new file, or over `at`, with a clock that the test moves. */
async function make(at = path(), clock = { now: 1_000_000_000_000 }) {
  const made = await store(at);
  const notices = createNotices(made.store, () => clock.now);
  const rows = () => made.store.all("notices");
  const kinds = () => rows().map(row => row.kind).sort();
  const banners = () => notices.banners().map(id => rows().find(row => row.id === id)?.kind);
  return { ...made, notices, rows, kinds, banners, clock, at };
}

test("an end by a fault is a notice, one an app; no other end is", async () => {
  const { notices, rows, banners } = await make();
  notices.runs([{ id: "a", start: "1", how: "exited", status: 1 }, fault("unknown")], id => id === "a");
  assert.deepEqual(rows(), []);
  notices.runs([fault("a")], undefined);
  assert.deepEqual(rows(), [], "not while the installed apps are not known");
  notices.runs([fault("a"), fault("b")], anyApp);
  assert.deepEqual(rows().map(row => [row.kind, row.app]), [["appQuit", "a"], ["appQuit", "b"]]);
  assert.equal(banners().length, 2);
});

test("an app that fails again and again has one notice, and a new banner only after it was seen", async () => {
  const { notices, rows, clock } = await make();
  notices.runs([fault("a", "1")], anyApp);
  const [first] = rows();
  notices.expire(first.id);
  for (let i = 2; i <= 20; i++) {
    clock.now += 1000;
    notices.runs([fault("a", `${i}`)], anyApp);
  }
  assert.equal(rows().length, 1);
  assert.equal(rows()[0].posted, clock.now);
  assert.deepEqual(notices.banners(), [], "unseen: replaced quietly");
  const last = clock.now;
  clock.now += 1000;
  notices.runs([fault("a", "20")], anyApp);
  assert.equal(rows()[0].posted, last, "the same end again is none");
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  assert.equal(rows()[0].isSeen, 1);
  notices.runs([fault("a", "21")], anyApp);
  assert.deepEqual(notices.banners(), [first.id]);
  assert.equal(rows()[0].isSeen, 0);
});

test("a program that starts again does not tell an app's end again", async () => {
  const { notices, store, rows, clock } = await make();
  notices.runs([fault("a", "1")], anyApp);
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  const again = createNotices(store, () => clock.now);
  again.runs([fault("a", "1")], anyApp);
  assert.deepEqual(again.banners(), []);
  assert.equal(rows()[0].isSeen, 1);
});

test("little space, almost none, and free again", async () => {
  const { notices, rows, kinds, banners } = await make();
  notices.storage(disk(11 * GIB));
  assert.deepEqual(kinds(), []);
  notices.storage(disk(9 * GIB));
  assert.deepEqual(banners(), ["spaceLow"]);
  assert.equal(JSON.parse(rows()[0].data).bytes, 96e8);
  notices.storage(disk(8 * GIB));
  assert.equal(JSON.parse(rows()[0].data).bytes, 85e8, "the figure follows");
  notices.storage(disk(GIB));
  assert.deepEqual(kinds(), ["spaceOut"]);
  assert.deepEqual(banners(), ["spaceOut"]);
  notices.storage(disk(2.1 * GIB));
  assert.deepEqual(kinds(), ["spaceOut"], "not free again at the line itself");
  notices.storage(disk(3 * GIB));
  assert.deepEqual(kinds(), ["spaceLow"]);
  assert.deepEqual(banners(), [], "getting better is no news");
  notices.storage(disk(10.5 * GIB));
  assert.deepEqual(kinds(), ["spaceLow"]);
  notices.storage(disk(12 * GIB));
  assert.deepEqual(kinds(), []);
});

test("on a small disk the lines are parts of it", async () => {
  const { notices, kinds } = await make();
  notices.storage(disk(3 * GIB, 20 * GIB));
  assert.deepEqual(kinds(), []);
  notices.storage(disk(1.5 * GIB, 20 * GIB));
  assert.deepEqual(kinds(), ["spaceLow"]);
  notices.storage(disk(0.9 * GIB, 20 * GIB));
  assert.deepEqual(kinds(), ["spaceOut"]);
});

test("under 512 MiB is told again to one who cleared the notice, and a cleared one stays cleared", async () => {
  const { notices, rows, kinds, banners } = await make();
  notices.storage(disk(GIB));
  notices.clear([rows()[0].id]);
  notices.storage(disk(1.5 * GIB));
  assert.deepEqual(kinds(), []);
  notices.storage(disk(400 * MIB));
  assert.deepEqual(banners(), ["spaceOut"]);
  notices.clear([rows()[0].id]);
  notices.storage(disk(300 * MIB));
  notices.storage(disk(GIB));
  notices.storage(disk(300 * MIB));
  assert.deepEqual(kinds(), []);
});

test("a reading that is not whole changes nothing", async () => {
  const { notices, kinds } = await make();
  notices.storage(disk(GIB));
  for (const figure of ["capacity", "free", "shared"]) {
    notices.storage({ ...disk(100 * GIB), [figure]: { kind: "partial", bytes: 100 * GIB, reason: "busy" } });
    notices.storage({ ...disk(100 * GIB), [figure]: { kind: "missing", reason: "busy" } });
  }
  assert.deepEqual(kinds(), ["spaceOut"]);
});

test("the battery, by the power service's own word", async () => {
  const { notices, rows, kinds, banners } = await make();
  for (const warning of ["none", "low", undefined]) {
    notices.battery(battery({ warning }));
  }
  assert.deepEqual(kinds(), []);
  notices.battery(battery());
  assert.deepEqual(banners(), ["battery"]);
  const [row] = rows();
  notices.expire(row.id);
  notices.battery(battery({ percentage: 3 }));
  assert.deepEqual(notices.banners(), [], "no new banner for a percent");
  assert.equal(JSON.parse(rows()[0].data).percent, 3);
  notices.battery(battery({ state: undefined, warning: "none" }));
  assert.deepEqual(kinds(), ["battery"], "not known is not gone");
  notices.battery(battery({ state: "charging" }));
  assert.deepEqual(kinds(), [], "the charger is in");
  notices.battery(battery({ warning: "action" }));
  assert.deepEqual(banners(), ["battery"]);
  notices.battery(battery({ warning: "none" }));
  assert.deepEqual(kinds(), [], "the level is back");
  notices.battery(battery());
  notices.battery(battery({ isPresent: false }));
  assert.deepEqual(kinds(), []);
});

test("a power cut is told once a session, also to a program that starts again", async () => {
  const at = path();
  const first = await make(at);
  first.notices.session({ lastChangesLost: true, stamp: "1" });
  assert.deepEqual(first.banners(), ["changesLost"]);
  first.notices.clear([first.rows()[0].id]);
  const again = await make(at);
  again.notices.session({ lastChangesLost: true, stamp: "1" });
  assert.deepEqual(again.kinds(), []);
  again.notices.session({ lastChangesLost: true, stamp: "2" });
  assert.deepEqual(again.kinds(), ["changesLost"], "another session's word");
  again.notices.session({ lastChangesLost: false, stamp: "3" });
  assert.deepEqual(again.kinds(), [], "a later session lost nothing");
});

test("a start of the program keeps the notices and what was seen, and tells nothing twice", async () => {
  const at = path();
  const first = await make(at);
  first.notices.storage(disk(GIB));
  first.notices.setDoNotDisturb(true);
  const again = await make(at);
  again.notices.storage(disk(GIB));
  assert.deepEqual(again.kinds(), ["spaceOut"]);
  assert.deepEqual(again.notices.banners(), []);
  assert.equal(again.notices.isDoNotDisturb(), true);
  assert.deepEqual(again.rows().map(row => row.isSeen), [0]);
});

test("Do Not Disturb holds back all but the critical", async () => {
  const { notices, kinds, banners } = await make();
  notices.runs([fault("a")], anyApp);
  notices.battery(battery());
  notices.setDoNotDisturb(true);
  assert.deepEqual(banners(), ["battery"], "one that stands goes to the column");
  notices.runs([fault("b")], anyApp);
  notices.session({ lastChangesLost: true, stamp: "1" });
  assert.deepEqual(banners(), ["changesLost", "battery"]);
  assert.equal(kinds().length, 4);
  notices.setDoNotDisturb(false);
  notices.runs([fault("c")], anyApp);
  assert.equal(banners()[0], "appQuit");
});

test("locked: no banner while it is, and nothing is seen; the critical ones come after", async () => {
  const { notices, rows } = await make();
  notices.runs([fault("a")], anyApp);
  notices.setLocked(true);
  assert.deepEqual(notices.banners(), []);
  notices.battery(battery());
  assert.deepEqual(notices.banners(), [], "what comes while locked has none");
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  assert.deepEqual(rows().map(row => row.isSeen), [0, 0]);
  notices.setLocked(false);
  assert.deepEqual(notices.banners(), [rows().find(row => row.kind === "battery").id]);
  assert.equal(rows().length, 2);
});

test("a critical banner that the lock took comes back, one that was closed does not", async () => {
  const { notices, banners } = await make();
  notices.battery(battery());
  notices.session({ lastChangesLost: true, stamp: "1.0" });
  notices.expire(notices.banners()[0]);
  notices.setLocked(true);
  notices.setLocked(false);
  assert.deepEqual(banners(), ["battery"]);
});

test("no id is used twice, also by a program that starts again", async () => {
  const { notices, store, rows, clock } = await make();
  notices.runs([fault("a")], anyApp);
  const [{ id }] = rows();
  notices.clear([id]);
  const again = createNotices(store, () => clock.now);
  again.runs([fault("b")], anyApp);
  assert.ok(rows()[0].id > id);
});

test("with the column open a notice goes into the list alone", async () => {
  const { notices, rows } = await make();
  notices.runs([fault("a")], anyApp);
  notices.setColumnOpen(true);
  assert.deepEqual(notices.banners(), []);
  notices.battery(battery());
  assert.deepEqual(notices.banners(), []);
  assert.deepEqual(rows().map(row => row.isSeen), [0, 0], "the dots show while it is open");
  notices.setColumnOpen(false);
  assert.deepEqual(rows().map(row => row.isSeen), [1, 1]);
});

test("three banners at once: the oldest that may go goes to the column", async () => {
  const { notices, rows, banners, clock } = await make();
  notices.battery(battery());
  for (const id of ["a", "b", "c"]) {
    clock.now += 1;
    notices.runs([fault(id)], anyApp);
  }
  assert.equal(notices.banners().length, BANNERS_AT_ONCE);
  assert.deepEqual(banners(), ["appQuit", "appQuit", "battery"], "the critical one waits to be answered");
  assert.equal(rows().length, 4);
});

test("a notice goes with age and past the limits, the oldest first", async () => {
  const at = path();
  const first = await make(at);
  first.notices.runs([fault("a")], anyApp);
  first.clock.now += KEPT_MS - 1;
  first.notices.runs([fault("b")], anyApp);
  assert.equal(first.rows().length, 2);
  first.clock.now += 1;
  first.notices.setColumnOpen(true);
  assert.equal(first.rows().length, 2, "what nobody saw does not age, whatever the clock says");
  first.notices.setColumnOpen(false);
  first.clock.now += KEPT_MS;
  first.notices.setColumnOpen(true);
  assert.deepEqual(first.rows(), []);

  // Rows such as an app's will be: many of one app, and many apps.
  const put = (id, app) => first.store.put("notices", { id, kind: null, app, appKey: `${id}`, data: "{}", posted: first.clock.now + id, isSeen: 0 });
  for (let i = 100; i < 100 + KEPT_AN_APP + 2; i++) {
    put(i, "many");
  }
  const again = await make(at, first.clock);
  const ids = again.rows().filter(row => row.app === "many").map(row => row.id);
  assert.equal(ids.length, KEPT_AN_APP);
  assert.equal(Math.min(...ids), 102);
  for (let i = 1000; i < 1000 + KEPT_IN_ALL; i++) {
    put(i, `app${i}`);
  }
  assert.equal((await make(at, first.clock)).rows().length, KEPT_IN_ALL);
});

test("the column's groups: by the app, else each kind, the newest first", () => {
  const row = (id, app, kind, posted) => ({ id, app, kind, posted });
  const groups = groupsOf([row(1, "", "battery", 1), row(2, "x", null, 2), row(3, "", "spaceOut", 3), row(4, "x", null, 4)]);
  assert.deepEqual(groups.map(group => group.map(r => r.id)), [[4, 2], [3], [1]]);
});
