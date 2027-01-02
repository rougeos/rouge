// By which rules the desktop's notices and the apps' come and go (src/rules.ts), over a real database
// and a made-up clock. Run with Node's type stripping.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { BANNERS_AT_ONCE, createNotices, groupsOf, KEPT_AN_APP, KEPT_IN_ALL, KEPT_MS, NOTICE_TABLES, settingsPageOf, focusAfter, placesAfter } from "../src/rules.ts";
import { sqlite, store } from "../../shell-db/test/sqlite.mjs";
import { startFakeDisks } from "../../../../kit/packages/system/src/testing.ts";
import { BUILT_SETTINGS_PAGES } from "../../../../kit/packages/apps/src/settingsLink.ts";
import { noticeView } from "../src/noticeView.ts";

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
/** How far the receiver's are stored, where a test does not ask. */
const LAST = { run: "1-2", stored: 1 };
/** An app's notice, `id` its own id for it; and one it takes back. */
const said = (id, changed = {}) => {
  const { app = "org.example.Chat", ...notice } = changed;
  return { app, id, notice: { title: `title ${id}`, body: "", posted: 0, isTransient: false, isQuiet: false, ...notice } };
};
const takenBack = (id, app = "org.example.Chat") => ({ app, id, notice: undefined });

/** The notices over a new file, or over `at`, with a clock that the test moves. */
async function make(at = path(), clock = { now: 1_000_000_000_000 }) {
  const made = await store(at, { tables: NOTICE_TABLES });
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
  notices.storage(disk(10e9));
  assert.deepEqual(kinds(), [], "the line is under 10 GB");
  notices.storage(disk(9.66e9));
  assert.deepEqual(banners(), ["spaceLow"]);
  assert.equal(JSON.parse(rows()[0].data).bytes, 96e8);
  notices.storage(disk(8.5e9));
  assert.equal(JSON.parse(rows()[0].data).bytes, 85e8, "the figure follows");
  notices.storage(disk(GIB));
  assert.deepEqual(kinds(), ["spaceOut"]);
  assert.deepEqual(banners(), ["spaceOut"]);
  notices.storage(disk(2.1 * GIB));
  assert.deepEqual(kinds(), ["spaceOut"], "not free again at the line itself");
  notices.storage(disk(3 * GIB));
  assert.deepEqual(kinds(), ["spaceLow"]);
  assert.deepEqual(banners(), [], "getting better is no news");
  notices.storage(disk(10.9e9));
  assert.deepEqual(kinds(), ["spaceLow"]);
  notices.storage(disk(11.1e9));
  assert.deepEqual(kinds(), []);
});

test("little space is told once: not again at a new start, nor as it goes back and forth", async () => {
  const { notices, store, rows, clock } = await make();
  notices.storage(disk(9e9));
  notices.clear([rows()[0].id]);
  const again = createNotices(store, () => clock.now);
  for (const usable of [9e9, 10.2e9, 9.9e9, 10.9e9, 8e9]) {
    again.storage(disk(usable));
  }
  assert.deepEqual(rows(), []);
  assert.deepEqual(again.banners(), []);
  // Room again (a tenth above the line), and then little: news.
  again.storage(disk(12e9));
  again.storage(disk(9e9));
  assert.equal(again.banners().length, 1);
});

test("the notice of little space says what is left and what follows, and opens Storage only where Settings has it", async () => {  const { notices, rows } = await make();
  notices.storage(disk(7.4e9));
  const view = names => noticeView(rows()[0], names, new Map(), 0);
  const settings = new Map([["com.rougeos.Settings", "Settings"]]);
  assert.equal(String(view(settings).title), "Disk space is low");
  assert.equal(String(view(settings).body), "7.4 GB is left. Once it is used up, apps may not be able to save your work.");
  assert.equal(view(settings).isOpenable, false, "Settings has no Storage page yet");
  const built = BUILT_SETTINGS_PAGES;
  built.push("storage");
  try {
    assert.equal(view(settings).isOpenable, true);
    assert.equal(view(new Map()).isOpenable, false, "a computer without Settings");
    assert.equal(settingsPageOf("spaceOut", built), "storage");
    assert.equal(settingsPageOf("battery", built), undefined);
  } finally {
    built.pop();
  }
});

test("a small disk has the same line for little space, and a part of it for almost none", async () => {
  const { notices, kinds } = await make();
  notices.storage(disk(10e9, 20 * GIB));
  assert.deepEqual(kinds(), []);
  notices.storage(disk(3 * GIB, 20 * GIB));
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

test("a critical one that comes behind the lock waits for its end, also with the column open; none covers an open column", async () => {
  const { notices, banners, rows } = await make();
  notices.setColumnOpen(true);
  notices.setLocked(true);
  notices.battery(battery());
  assert.deepEqual(banners(), []);
  notices.setColumnOpen(false);
  assert.equal(rows()[0].isSeen, 0);
  notices.setLocked(false);
  assert.deepEqual(banners(), ["battery"]);

  const open = await make();
  open.notices.setLocked(true);
  open.notices.battery(battery());
  open.notices.setColumnOpen(true);
  open.notices.setLocked(false);
  assert.deepEqual([open.banners(), open.rows().length], [[], 1], "it is in the column, which is open");
  open.notices.setColumnOpen(false);
  assert.deepEqual([open.banners(), open.rows()[0].isSeen], [[], 1]);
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

  // The apps': many of one, and many apps. The desktop's own is older than all of them, and stays.
  first.notices.battery(battery());
  const send = (count, of) => {
    for (let i = 0; i < count; i++) {
      first.clock.now += 1;
      first.notices.fromApps([said(`${i}`, { posted: first.clock.now, ...of(i) })], LAST, anyApp);
    }
  };
  const fromApps = () => first.rows().filter(row => row.kind === null);
  send(KEPT_AN_APP + 2, () => ({ app: "many" }));
  assert.deepEqual([fromApps().length, fromApps().some(row => row.appKey === "1"), fromApps().some(row => row.appKey === "2")], [KEPT_AN_APP, false, true]);
  send(KEPT_IN_ALL, i => ({ app: `app${i}` }));
  assert.equal(fromApps().length, KEPT_IN_ALL);
  assert.equal(first.rows().length, KEPT_IN_ALL + 1);
  assert.ok(first.kinds().includes("battery"), "none of the desktop's own goes for an app's");
  assert.equal((await make(at, first.clock)).rows().length, KEPT_IN_ALL + 1);
});

test("an app that is at its own limit takes no other app's place", async () => {
  const { notices, rows, clock } = await make();
  const send = (count, name, app) => notices.fromApps([...Array(count).keys()].map(i => said(`${name}${i}`, { app: app(i), posted: clock.now })), LAST, anyApp);
  send(KEPT_IN_ALL - KEPT_AN_APP, "old", i => `app${i}`);
  clock.now += 1;
  send(KEPT_AN_APP, "first", () => "many");
  clock.now += 1;
  send(20, "then", () => "many");
  const [many, others] = [rows().filter(row => row.app === "many"), rows().filter(row => row.app !== "many")];
  assert.deepEqual([many.length, others.length], [KEPT_AN_APP, KEPT_IN_ALL - KEPT_AN_APP]);
  assert.equal(many.filter(row => row.appKey.startsWith("then")).length, 20);
});

test("after a clock was set back, what comes now is still newer than what is there", async () => {
  const { notices, rows, clock } = await make();
  notices.fromApps([...Array(KEPT_AN_APP).keys()].map(i => said(`old${i}`, { posted: clock.now + i - KEPT_AN_APP })), LAST, anyApp);
  clock.now -= 3_600_000;
  notices.fromApps([said("new", { posted: clock.now })], LAST, anyApp);
  assert.deepEqual([rows().length, rows().some(row => row.appKey === "new"), rows().some(row => row.appKey === "old0")], [KEPT_AN_APP, true, false]);
  assert.equal(rows().find(row => row.id === notices.banners()[0]).appKey, "new");
});

test("a batch does not read the whole table to give out its ids", async () => {
  const { notices, shown } = await make();
  let readings = 0;
  const { all } = shown;
  shown.all = (sql, params) => {
    readings += sql === "SELECT * FROM notices" ? 1 : 0;
    return all(sql, params);
  };
  notices.fromApps([...Array(20).keys()].map(i => said(`${i}`)), LAST, anyApp);
  assert.ok(readings <= 41, `${readings} readings: one that looks for each, one for each banner, one for the limits`);
});

test("an app's notice: its words in a row with no kind, a banner, and one not installed is not shown", async () => {
  const { notices, rows, clock } = await make();
  notices.fromApps([said("a", { body: "body", posted: 5 }), said("b", { app: "org.example.Gone" })], LAST, id => id === "org.example.Chat");
  const [row] = rows();
  assert.equal(rows().length, 1);
  assert.deepEqual([row.kind, row.app, row.appKey, row.title, row.body, row.posted, row.isSeen], [null, "org.example.Chat", "a", "title a", "body", 5, 0]);
  assert.deepEqual(notices.banners(), [row.id]);
  notices.fromApps([said("future", { posted: clock.now + 1e9 })], LAST, anyApp);
  assert.equal(rows().find(r => r.appKey === "future").posted, clock.now, "none is from later than now");
});

test("many rows that change at once are written once, and told once", async () => {
  const { notices, rows, clock, counts } = await make();
  let told = 0;
  notices.subscribe(() => {
    told += 1;
  });
  /** What `run` cost, and how many rows it left. */
  const cost = run => {
    const before = { ...counts };
    run();
    return [counts.written - before.written, counts.told - before.told, rows().length];
  };
  const many = [...Array(KEPT_IN_ALL).keys()].map(i => said(`${i}`, { app: `app${i % 10}` }));
  assert.deepEqual(cost(() => notices.fromApps(many, LAST, anyApp)), [1, 1, 500], "they come");
  assert.deepEqual([told, notices.banners().length], [1, BANNERS_AT_ONCE]);
  assert.deepEqual(cost(() => notices.setColumnOpen(true)), [0, 0, 500]);
  assert.deepEqual(cost(() => notices.setColumnOpen(false)), [1, 1, 500], "they are seen");
  assert.ok(rows().every(row => row.isSeen === 1));
  assert.deepEqual(cost(() => notices.installed(id => id !== "app0")), [1, 1, 450], "their app is removed");
  assert.deepEqual(cost(() => notices.clear(rows().slice(0, 200).map(row => row.id))), [1, 1, 250], "they are cleared");
  clock.now += KEPT_MS;
  assert.deepEqual(cost(() => notices.setColumnOpen(true)), [1, 1, 0], "they are old");
});

test("where one of the apps' notices cannot be stored, none that came with it is, nor its banner", async () => {
  const { notices, rows, shown, at } = await make();
  notices.fromApps([said("passes", { title: "SECRET", isTransient: true })], LAST, anyApp);
  const before = [rows(), notices.banners(), notices.storedOfApps()];
  let told = 0;
  notices.subscribe(() => {
    told += 1;
  });
  const { run } = shown;
  shown.run = (sql, params) => {
    if (params.includes("BAD")) {
      throw new Error("no");
    }
    return run(sql, params);
  };
  const batch = [said("a", { app: "org.example.Mail" }), said("passes", { title: "kept now" }), said("b", { title: "BAD" })];
  assert.throws(() => notices.fromApps(batch, { run: "1-2", stored: 4 }, anyApp), /no/);
  assert.deepEqual([rows(), notices.banners(), notices.storedOfApps(), told], [...before, 0]);
  notices.battery(battery());
  const file = sqlite(at);
  assert.deepEqual(file.all("SELECT kind, title FROM notices").map(row => ({ ...row })), [{ kind: "battery", title: null }], "nor is one written that is in memory alone again");
  file.close();
  notices.battery(battery({ state: "charging" }));
  notices.expire(notices.banners()[0]);
  assert.deepEqual(rows(), [], "one that was to be kept nowhere still goes with its banner");
  notices.fromApps(batch.slice(0, 2), undefined, anyApp);
  assert.ok(!rows().some(row => row.data !== "{}"), "and what is kept now passes no more");
  assert.deepEqual([rows().length, notices.storedOfApps()], [2, LAST], "without a number, what is stored is not said");
});

test("how far the apps' notices are stored is there with them after a start", async () => {
  const { notices, store, at } = await make();
  assert.equal(notices.storedOfApps(), undefined);
  notices.fromApps([said("a")], { run: "12-1798332437053", stored: 7 }, anyApp);
  const file = sqlite(at);
  assert.equal(file.all("SELECT count(*) AS n FROM notices").at(0).n, 1);
  assert.equal(file.all("SELECT value FROM told WHERE id = 'appsStored'").at(0)?.value, "7 12-1798332437053", "written with them, not after them");
  file.close();
  notices.fromApps([said("b", { app: "org.example.Gone" })], { run: "12-1798332437053", stored: 8 }, id => id === "org.example.Chat");
  const next = await make(at);
  assert.equal(next.rows().length, 1);
  assert.deepEqual(next.notices.storedOfApps(), { run: "12-1798332437053", stored: 8 }, "also of what is not shown");
  store.put("told", { id: "appsStored", value: "nonsense" });
  assert.equal(notices.storedOfApps(), undefined);
});

test("an app that names itself after a kind of ours is no kind of ours", async () => {
  const { notices, rows } = await make();
  notices.setDoNotDisturb(true);
  notices.fromApps([said("battery", { app: "battery", title: "Battery is low" })], LAST, anyApp);
  assert.deepEqual(notices.banners(), [], "as any app's");
  notices.battery(battery());
  assert.equal(rows().length, 2, "and ours is beside it");
  notices.battery(battery({ state: "charging" }));
  assert.deepEqual(rows().map(row => row.kind), [null]);
});

test("one with the app's same id takes the first one's place, with a new banner only after it was seen", async () => {
  const { notices, rows } = await make();
  notices.fromApps([said("a"), said("a", { app: "org.example.Mail" })], LAST, anyApp);
  assert.equal(rows().length, 2, "another app's id is another");
  const { id } = rows().find(row => row.app === "org.example.Chat");
  for (let i = 0; i < 1000; i++) {
    notices.fromApps([said("a", { title: `${i}` })], LAST, anyApp);
  }
  assert.deepEqual(rows().filter(row => row.app === "org.example.Chat").map(row => [row.id, row.title]), [[id, "999"]]);
  assert.equal(notices.banners().length, 2, "in place, while its banner stands");
  notices.expire(id);
  notices.fromApps([said("a", { title: "again" })], LAST, anyApp);
  assert.ok(!notices.banners().includes(id), "unseen: replaced quietly");
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  notices.fromApps([said("a", { title: "new" })], LAST, anyApp);
  assert.deepEqual([notices.banners(), rows().find(row => row.id === id).isSeen], [[id], 0]);
});

test("one that its app takes back goes, and its banner; one that is not there is nothing", async () => {
  const { notices, rows } = await make();
  notices.runs([fault("org.example.Chat")], anyApp);
  notices.fromApps([said("a"), said("b", { app: "org.example.Mail" }), takenBack("a"), takenBack("b"), takenBack("")], LAST, anyApp);
  assert.deepEqual(rows().map(row => row.kind ?? row.app), ["appQuit", "org.example.Mail"], "only its own, and never ours about it");
  assert.equal(notices.banners().length, 2);
});

test("an app has one banner, its newest; the desktop's own about it is another", async () => {
  const { notices, rows } = await make();
  notices.runs([fault("org.example.Chat")], anyApp);
  notices.fromApps([said("a"), said("b"), said("c", { app: "org.example.Mail" })], LAST, anyApp);
  const shown = () => notices.banners().map(id => rows().find(row => row.id === id)).map(row => row.kind ?? row.appKey);
  assert.deepEqual(shown(), ["c", "b", "appQuit"]);
  assert.equal(rows().length, 4, "the one before is in the column");
  notices.battery(battery());
  notices.session({ lastChangesLost: true, stamp: "1" });
  notices.storage(disk(GIB));
  notices.fromApps([said("d")], LAST, anyApp);
  assert.deepEqual(shown(), ["spaceOut", "changesLost", "battery"], "none of an app's in the place of one that waits to be answered");
});

test("one that asks for no banner has none, and is in the column", async () => {
  const { notices, rows } = await make();
  notices.fromApps([said("a", { isQuiet: true })], LAST, anyApp);
  assert.deepEqual([notices.banners(), rows().map(row => row.isSeen)], [[], [0]]);
});

test("one that is to be kept nowhere is a banner, gone with it, and never in the file", async () => {
  const { notices, rows, at } = await make();
  const passes = (changed = {}) => said("p", { title: "SECRET", isTransient: true, ...changed });
  notices.fromApps([passes()], LAST, anyApp);
  const [id] = notices.banners();
  assert.deepEqual(rows().map(row => [row.id, row.isSeen]), [[id, 1]], "nothing says that there is something new");
  notices.fromApps([passes({ title: "SECRET 2" })], LAST, anyApp);
  assert.deepEqual([notices.banners(), rows().map(row => row.title)], [[id], ["SECRET 2"]], "in place");
  notices.expire(id);
  assert.deepEqual(rows(), []);
  // Where there can be no banner, there is nothing.
  for (const [off, on] of [["setLocked", true], ["setColumnOpen", true], ["setDoNotDisturb", true]].map(([name, is]) => [() => notices[name](!is), () => notices[name](is)])) {
    notices.fromApps([passes()], LAST, anyApp);
    assert.equal(rows().length, 1);
    on();
    assert.deepEqual([rows(), notices.banners()], [[], []], "it goes with its banner");
    notices.fromApps([passes(), passes({ isQuiet: true })], LAST, anyApp);
    assert.deepEqual([rows(), notices.banners()], [[], []]);
    off();
  }
  notices.fromApps([passes({ isQuiet: true })], LAST, anyApp);
  assert.deepEqual(rows(), []);
  // In the place of one that was kept, and one that is kept in its place.
  notices.fromApps([said("p", { title: "kept" })], LAST, anyApp);
  const [kept] = notices.banners();
  notices.fromApps([passes()], LAST, anyApp);
  assert.deepEqual([rows().map(row => row.title), notices.banners().includes(kept)], [["SECRET"], false]);
  const files = () => readdirSync(dirname(at)).map(file => readFileSync(join(dirname(at), file), "latin1")).join("");
  assert.ok(files().includes("kept") && !files().includes("SECRET"));
  notices.fromApps([said("p", { title: "kept again" })], LAST, anyApp);
  notices.expire(notices.banners()[0]);
  assert.deepEqual(rows().map(row => [row.title, row.isSeen]), [["kept again", 0]]);
  assert.ok(files().includes("kept again"));
});

test("an app's notice while the screen is locked, and with Do Not Disturb, is in the column alone", async () => {
  const { notices, rows } = await make();
  notices.setLocked(true);
  notices.fromApps([said("a")], LAST, anyApp);
  notices.setLocked(false);
  assert.deepEqual([notices.banners(), rows().map(row => row.isSeen)], [[], [0]], "and has no banner after");
  notices.setDoNotDisturb(true);
  notices.fromApps([said("b")], LAST, anyApp);
  assert.deepEqual([notices.banners(), rows().length], [[], 2]);
});

test("the notices of an app that was removed go, and what the desktop says of it", async () => {
  const { notices, rows, kinds } = await make();
  notices.runs([fault("org.example.Chat")], anyApp);
  notices.battery(battery());
  notices.fromApps([said("a"), said("b", { app: "org.example.Mail" })], LAST, anyApp);
  notices.installed(anyApp);
  assert.equal(rows().length, 4);
  notices.installed(id => id === "org.example.Mail");
  assert.deepEqual([kinds(), notices.banners().length], [["battery", null], 2]);
});

test("the column's groups: by the app, else each kind, the newest first", () => {
  const row = (id, app, kind, posted) => ({ id, app, kind, posted });
  const groups = groupsOf([row(1, "", "battery", 1), row(2, "x", null, 2), row(3, "", "spaceOut", 3), row(4, "x", null, 4)]);
  assert.deepEqual(groups.map(group => group.map(r => r.id)), [[4, 2], [3], [1]]);
  assert.equal(groupsOf([row(1, "", "battery", 1), row(2, "battery", null, 2)]).length, 2, "an app may have the name of a kind as its id");
});

test("the file that a person has from before the desktop's database is read as it is, and not changed", async () => {
  const at = path();
  const file = sqlite(at);
  // As the notices made it by themselves (T1781), letter for letter.
  file.exec(`
    CREATE TABLE IF NOT EXISTS notices (
      id INTEGER PRIMARY KEY, kind TEXT, app TEXT NOT NULL, appKey TEXT NOT NULL, title TEXT, body TEXT,
      actions TEXT, picture BLOB, data TEXT NOT NULL, posted INTEGER NOT NULL, isSeen INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS told (id TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS settings (id TEXT PRIMARY KEY, value TEXT NOT NULL);
    PRAGMA user_version = 1;
    INSERT INTO notices VALUES (7, NULL, 'org.example.Chat', 'k', 'a title', 'a body', NULL, NULL, '{}', 5, 1);
    INSERT INTO told VALUES ('a', 'b');
    INSERT INTO settings VALUES ('doNotDisturb', '1');
  `);
  const layout = () => file.all("SELECT name, sql FROM sqlite_schema ORDER BY name");
  const before = layout();
  const made = await store(at, { tables: NOTICE_TABLES });
  assert.deepEqual(
    [made.store.get("notices", 7).title, made.store.get("told", "a").value, made.store.get("settings", "doNotDisturb").value, made.logged],
    ["a title", "b", "1", []],
  );
  made.store.put("notices", { ...made.store.get("notices", 7), isSeen: 0 });
  assert.deepEqual([layout(), file.all("SELECT isSeen FROM notices")[0].isSeen], [before, 0]);
  made.file.close();
  file.close();
});

test("a join that failed is a banner that is kept nowhere, and waits for an open column to close", async () => {
  const { notices, rows, banners, at } = await make();
  const inFile = () => readdirSync(dirname(at)).map(name => readFileSync(join(dirname(at), name)).includes("Studio")).includes(true);
  notices.joinFailed("Studio");
  notices.joinFailed("Studio 2");
  assert.deepEqual(banners(), ["joinFailed"], "the last one alone");
  assert.equal(inFile(), false, "no network's name in the file");
  notices.expire(notices.banners()[0]);
  assert.deepEqual(rows(), []);

  notices.setColumnOpen(true);
  notices.joinFailed("Studio");
  assert.deepEqual(rows(), [], "not in the column's list");
  notices.setColumnOpen(false);
  assert.deepEqual(banners(), ["joinFailed"]);
  assert.equal(inFile(), false);
  notices.setLocked(true);
  assert.deepEqual(rows(), [], "nothing of it behind the lock");

  notices.joinFailed("Studio");
  notices.setLocked(false);
  assert.deepEqual(rows(), [], "nor after it");
  notices.setDoNotDisturb(true);
  notices.joinFailed("Studio");
  assert.deepEqual(rows(), []);
});

// While a game has game mode (T1961).

/** Four apps' notices, one after the other; what their banners say. */
async function inGame(at) {
  const made = await make(at);
  const from = (app, id, changed) => {
    made.clock.now += 1000;
    made.notices.fromApps([said(id, { app, posted: made.clock.now, ...changed })], LAST, anyApp);
  };
  const titles = () => made.notices.banners().map(id => made.rows().find(row => row.id === id)?.title);
  return { ...made, from, titles, four: () => ["a", "b", "c", "d"].forEach(id => from(`org.example.${id}`, id)) };
}

test("while a game has game mode only the critical have a banner; as it ends the newest three come, each once", async () => {
  const { notices, rows, kinds, banners, from, titles, four } = await inGame();
  notices.setLocked(false);
  notices.setGameMode(true);
  four();
  notices.runs([fault("org.example.Editor")], anyApp);
  assert.deepEqual(banners(), []);
  assert.equal(rows().filter(row => row.isSeen === 0).length, 5, "all in the list, and new there");
  notices.battery(battery());
  assert.deepEqual(banners(), ["battery"], "a critical one comes over the game");
  notices.battery(battery({ state: "charging" }));
  from("org.example.d", "d", { title: "d again" });

  notices.setGameMode(false);
  assert.deepEqual(banners(), ["appQuit", null, null]);
  assert.deepEqual(titles(), [null, "d again", "title c"]);
  assert.deepEqual(kinds(), [null, null, null, null, "appQuit"].sort());
  notices.banners().forEach(notices.expire);
  notices.setGameMode(true);
  notices.setGameMode(false);
  assert.deepEqual(banners(), [], "none comes a second time");
});

test("a program that starts again during a game or as it ended neither loses nor repeats a banner", async () => {
  const first = await inGame();
  first.notices.setLocked(false);
  first.notices.setGameMode(true);
  first.four();

  // The game is there still: that is said before the lock is.
  const second = await inGame(first.at);
  second.notices.setLocked(true);
  second.notices.setGameMode(true);
  second.notices.setLocked(false);
  assert.deepEqual(second.titles(), []);

  // It has ended meanwhile.
  const third = await inGame(first.at);
  third.notices.setLocked(true);
  assert.deepEqual(third.titles(), [], "not before the lock is known");
  third.notices.setLocked(false);
  assert.deepEqual(third.titles(), ["title d", "title c", "title b"]);

  const fourth = await inGame(first.at);
  fourth.notices.setLocked(false);
  assert.deepEqual(fourth.titles(), []);
});

test("after a game no banner comes of a notice that was cleared, seen or behind the lock, nor with Do Not Disturb", async () => {
  const { notices, rows, clock, titles, four } = await inGame();
  const again = () => {
    notices.clear(rows().map(row => row.id));
    clock.now += 60_000;
    notices.setGameMode(true);
    four();
  };
  notices.setLocked(false);
  again();
  notices.clear([rows().find(row => row.title === "title d").id]);
  notices.fromApps([takenBack("c", "org.example.c")], LAST, anyApp);
  notices.setGameMode(false);
  assert.deepEqual(titles(), ["title b", "title a"]);

  again();
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  notices.setGameMode(false);
  assert.deepEqual(titles(), []);

  again();
  notices.setLocked(true);
  notices.setGameMode(false);
  notices.setLocked(false);
  assert.deepEqual(titles(), []);
  assert.equal(rows().filter(row => row.isSeen === 0).length, 4, "they are in the list, and new");

  again();
  notices.setDoNotDisturb(true);
  notices.setGameMode(false);
  notices.setDoNotDisturb(false);
  assert.deepEqual(titles(), []);
});

test("during a game one that is to be kept nowhere is dropped, and a join that failed is told after it", async () => {
  const { notices, rows, banners, from } = await inGame();
  notices.setLocked(false);
  notices.setGameMode(true);
  from("org.example.a", "a", { isTransient: true });
  assert.deepEqual(rows(), []);
  notices.joinFailed("Studio");
  assert.deepEqual(rows(), []);
  notices.setGameMode(false);
  assert.deepEqual(banners(), ["joinFailed"]);
});

// The offer of the apps the person had open (T1806).

const here = id => id !== "removed";
const offerOf = rows => rows().filter(row => row.kind === "appsLeft");
const counts = rows => offerOf(rows).map(row => JSON.parse(row.data));

async function offering() {
  const at = path();
  const answers = [];
  const made = await make(at);
  const notices = createNotices(made.store, () => made.clock.now, word => answers.push(word));
  /** Whether anything of the offer is in the file, or beside it. */
  const inFile = () => readdirSync(dirname(at)).some(name => readFileSync(join(dirname(at), name)).includes("appsLeft"));
  const banners = () => notices.banners().map(id => made.rows().find(row => row.id === id)?.kind);
  return { ...made, notices, banners, answers, inFile };
}

test("the offer is one notice with two counts, no app's id, and nothing in the file", async () => {
  const { notices, rows, banners, inFile } = await offering();
  notices.offer(["org.example.Mail", "removed", "org.example.Notes"], here);
  assert.deepEqual(counts(rows), [{ apps: 2, gone: 1 }]);
  assert.equal(JSON.stringify(rows()).includes("org.example"), false);
  assert.deepEqual(banners(), ["appsLeft"]);
  notices.offer(["org.example.Mail", "removed"], here);
  assert.equal(offerOf(rows).length, 1);
  assert.deepEqual(counts(rows), [{ apps: 1, gone: 1 }]);
  notices.expire(notices.banners()[0]);
  assert.equal(offerOf(rows).length, 1, "the banner goes, the notice stays");
  notices.setColumnOpen(true);
  notices.setColumnOpen(false);
  assert.equal(offerOf(rows)[0].isSeen, 1);
  assert.equal(inFile(), false, "nothing of the offer in the file, also once it was seen");
});

test("Open takes the offer once, however often it is pressed", async () => {
  const { notices, rows, answers } = await offering();
  notices.offer(["a", "removed"], here);
  const [{ id }] = offerOf(rows);
  notices.openOffer(id);
  notices.openOffer(id);
  assert.deepEqual(answers, ["open"]);
  assert.deepEqual(offerOf(rows), []);
  // A line that was on its way still names it.
  notices.offer(["a"], here);
  assert.deepEqual(offerOf(rows), []);
  // It is gone, and later there is one again.
  notices.offer([], here);
  notices.offer(["a"], here);
  assert.equal(offerOf(rows).length, 1);
});

test("Not Now, and a clear, say no to the offer; the desktop's own removal says nothing", async () => {
  const { notices, rows, answers } = await offering();
  notices.offer(["a"], here);
  notices.clear([offerOf(rows)[0].id]);
  assert.deepEqual(answers, ["dismiss"]);
  notices.offer(["a"], here);
  assert.deepEqual(offerOf(rows), []);
  notices.offer([], here);
  notices.offer(["a"], here);
  notices.offer(["removed"], here);
  assert.deepEqual(offerOf(rows), [], "none that could still be opened");
  notices.offer(["a"], here);
  notices.offer([], here);
  assert.deepEqual(offerOf(rows), []);
  notices.runs([fault("a")], anyApp);
  notices.clear(rows().map(row => row.id));
  assert.deepEqual(answers, ["dismiss"], "another notice's clear is none of the offer's");
});

test("behind the lock there is no banner of the offer; it comes at the unlock, unless Do Not Disturb is on", async () => {
  const { notices, banners } = await offering();
  notices.setLocked(true);
  notices.offer(["a"], here);
  assert.deepEqual(banners(), []);
  notices.setLocked(false);
  assert.deepEqual(banners(), ["appsLeft"]);
  notices.setLocked(true);
  notices.setLocked(false);
  assert.deepEqual(banners(), ["appsLeft"], "a banner that the lock took comes back");

  const quiet = await offering();
  quiet.notices.setDoNotDisturb(true);
  quiet.notices.setLocked(true);
  quiet.notices.offer(["a"], here);
  quiet.notices.setLocked(false);
  assert.deepEqual(quiet.banners(), []);
  assert.equal(offerOf(quiet.rows).length, 1);
});

//
// External disks (T2580).
//

const former = (changed = {}) => ({ attachment: "b-1", name: { text: "Atlas" }, kind: "stick", size: 16e9, number: 1, volumes: [], ...changed });
const volume = (state, changed = {}) => ({ volume: "b-1-p1", state, opening: state === "open" ? 7 : undefined, readOnly: undefined, ...changed });
const disksNow = ({ attached = [], ejected = [], vanished = [] }) => ({ disks: attached, ejected, vanished });
const failed = (eject, isAfterSleep = false) => former({ eject, end: "failed", isAfterSleep });
const gone = (vanished, wasWriting) => former({ vanished, wasOpen: true, wasWriting, isDuringSleep: false });
const words = rows => rows().map(row => {
  const { title, body } = noticeView(row, new Map(), new Map(), row.posted);
  return `${title} | ${body}`.replace(/[\u2066-\u2069]/g, "");
});

test("a volume that stopped taking writes is one notice; read-only for another reason is none", async () => {
  const { notices, rows, banners } = await make();
  notices.disks(disksNow({ attached: [former({ volumes: [volume("open", { readOnly: "switch" })] })] }));
  assert.deepEqual(rows(), []);
  const state = disksNow({ attached: [former({ volumes: [volume("open", { readOnly: "fault" })] })] });
  notices.disks(state);
  notices.disks(state);
  assert.deepEqual(words(rows), ["Couldn’t write to “Atlas” | The drive reported a problem. The latest changes may be missing."]);
  assert.deepEqual(banners(), ["disk"]);
});

test("a disk that vanished is told where something was written or may have been", async () => {
  for (const wasWriting of ["yes", "notKnown", "no"]) {
    const { notices, rows } = await make();
    notices.disks(disksNow({ vanished: [gone(3, wasWriting)] }));
    assert.deepEqual(words(rows), wasWriting === "no" ? [] : ["“Atlas” was disconnected | The latest changes may be missing."], wasWriting);
  }
});

test("one notice a disk, told once: not again by a program started again, also once it was cleared", async () => {
  const first = await make();
  first.notices.disks(disksNow({ ejected: [failed(2)] }));
  assert.deepEqual(words(first.rows), ["Couldn’t eject “Atlas” | Not everything may have been written to it. Check your latest changes."]);
  const after = disksNow({ ejected: [failed(2)], vanished: [gone(3, "notKnown")] });
  first.notices.disks(after);
  assert.deepEqual(words(first.rows), ["“Atlas” was disconnected | The latest changes may be missing."]);
  const second = await make(first.at, first.clock);
  second.notices.disks(after);
  assert.equal(second.rows().length, 1);
  assert.deepEqual(second.notices.banners(), []);
  second.notices.clear(second.rows().map(row => row.id));
  const third = await make(first.at, first.clock);
  third.notices.disks(after);
  assert.deepEqual(third.rows(), []);
});

test("after a sleep the advice to eject again goes once the disk is opened again, and a late success adds nothing", async () => {
  const closed = disksNow({ attached: [former({ volumes: [volume("closed")] })], ejected: [failed(2, true)] });
  const { notices, rows } = await make();
  notices.disks(closed);
  assert.deepEqual(words(rows), ["Couldn’t eject “Atlas” after sleep | Changes may be missing. If it is still connected, open it and eject it again."]);
  notices.disks(disksNow({ attached: [former({ volumes: [volume("open")] })], ejected: [failed(2, true)] }));
  assert.deepEqual(words(rows), ["Couldn’t eject “Atlas” after sleep | The latest changes may be missing."]);
  notices.disks(disksNow({ ejected: [former({ eject: 4, end: "done", isAfterSleep: false })] }));
  assert.deepEqual(words(rows), ["Couldn’t eject “Atlas” after sleep | The latest changes may be missing."]);

  // Its success is the first that is read of the disk since.
  const late = await make();
  late.notices.disks(closed);
  late.notices.disks(disksNow({ ejected: [former({ eject: 4, end: "done", isAfterSleep: false })] }));
  assert.deepEqual(words(late.rows), ["Couldn’t eject “Atlas” after sleep | The latest changes may be missing."]);
  const never = await make();
  never.notices.disks(disksNow({ ejected: [former({ eject: 4, end: "done", isAfterSleep: false })] }));
  assert.deepEqual(never.rows(), []);
});

test("an eject that two windows ask for and that fails is one notice", async () => {
  const service = await startFakeDisks();
  const { notices, rows, banners } = await make();
  let seen;
  const stop = service.disks.state.observe(state => {
    seen = state;
    notices.disks(state);
  }, () => {}, () => {});
  try {
    const attachment = service.plugIn({ name: "Atlas" });
    service.failNextEject();
    const held = service.holdEject();
    const windows = [service.disks.eject(attachment), service.disks.eject(attachment)];
    for (let i = 0; i < 100 && service.calls.length < 2; i++) {
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    held.finish();
    const ends = await Promise.all(windows);
    assert.deepEqual(ends.map(end => end.kind), ["failed", "failed"]);
    for (let i = 0; i < 100 && !seen?.ejected.length; i++) {
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    assert.equal(rows().length, 1);
    assert.deepEqual(banners(), ["disk"]);
  } finally {
    stop();
    await service.stop();
  }
});

// A file dialog for another app that failed (T2804).
const dialogFailed = (number, app = "org.example.Chat", changed = {}) => ({ run: "r", number, app, case: "open", ...changed });
const dialogs = rows => rows().filter(row => row.kind === "fileDialog").map(row => [row.app, JSON.parse(row.data).dialog]);

test("a failed file dialog is one notice of the app, with a banner; read again it is told once", async () => {
  const { notices, rows, banners, clock } = await make();
  notices.fileDialog(dialogFailed(1), undefined);
  assert.deepEqual(rows(), [], "not while the installed apps are not known");
  notices.fileDialog(dialogFailed(1), anyApp);
  assert.deepEqual(dialogs(rows), [["org.example.Chat", "open"]]);
  assert.deepEqual(banners(), ["fileDialog"]);
  notices.clear([rows()[0].id]);
  clock.now += 10 * 60_000;
  notices.fileDialog(dialogFailed(1), anyApp);
  assert.deepEqual(rows(), []);
});

test("an app that is not installed, or has no name here, is not said", async () => {
  const { notices, rows } = await make();
  notices.fileDialog(dialogFailed(1, "org.example.Gone"), () => false);
  assert.deepEqual(rows(), []);
});

test("no second notice about the same app within a minute, also after a start of the program", async () => {
  const first = await make();
  first.notices.fileDialog(dialogFailed(1), anyApp);
  const { notices, rows, banners, clock } = await make(first.at, first.clock);
  notices.clear(rows().map(row => row.id));
  clock.now += 59_999;
  notices.fileDialog(dialogFailed(2), anyApp);
  assert.deepEqual(rows(), []);
  clock.now += 1;
  notices.fileDialog(dialogFailed(3, "org.example.Chat", { case: "save" }), anyApp);
  assert.deepEqual(dialogs(rows), [["org.example.Chat", "save"]]);
  assert.deepEqual(banners(), ["fileDialog"]);
  clock.now -= 3_600_000;
  notices.fileDialog(dialogFailed(4, "org.example.Chat", { case: "choice" }), anyApp);
  assert.deepEqual(dialogs(rows), [["org.example.Chat", "choice"]], "a clock set back keeps nothing away");
});

test("there is one at a time: another app's takes its place", async () => {
  const { notices, rows, banners } = await make();
  notices.fileDialog(dialogFailed(1), anyApp);
  notices.fileDialog(dialogFailed(2, "org.example.Mail"), anyApp);
  assert.deepEqual(dialogs(rows), [["org.example.Mail", "open"]]);
  assert.equal(banners().length, 1);
});

test("the words name the app as its entry does, and nothing of the request", () => {
  const view = dialog => noticeView(
    { id: 1, kind: "fileDialog", app: "org.example.Chat", appKey: "", title: null, body: null, data: JSON.stringify({ dialog }), posted: 0, isSeen: 0 },
    new Map([["org.example.Chat", "Chat"]]), new Map(), 0,
  );
  assert.deepEqual(["open", "save", "choice"].map(dialog => [String(view(dialog).title), String(view(dialog).body)]), [
    ["Chat asked for a file, but Files is not responding.", "Try again."],
    ["Chat wanted to save a file, but Files is not responding.", "Try again."],
    ["Chat did not get the file you chose.", "Try again."],
  ]);
});

test("the next notice takes the keyboard", () => {
  assert.equal(focusAfter([1, 2, 3], [1, 3], 2), 3);
  assert.equal(focusAfter([1, 2, 3], [2, 3], 1), 2);
});

test("the one before where it was the last", () => {
  assert.equal(focusAfter([1, 2, 3], [1, 2], 3), 2);
});

test("nothing moves where it is still shown, was not there, or nothing is left", () => {
  assert.equal(focusAfter([1, 2], [2, 1], 1), undefined);
  assert.equal(focusAfter([1, 2], [1], 7), undefined);
  assert.equal(focusAfter([1], [], 1), undefined);
});

test("a newer one in the group takes the place of the one that had it", () => {
  assert.equal(focusAfter([1, 2], [9, 2], 1), 9);
});

const app = (id, name) => ({ id, app: name, kind: "app" });
const turns = places => places.map(place => `${place.key} ${place.turn}`);

test("a group whose newest goes and that belongs lower is drawn anew", () => {
  const first = placesAfter([], [[app(3, "a"), app(1, "a")], [app(2, "b")]]);
  assert.deepEqual(turns(placesAfter(first, [[app(2, "b")], [app(1, "a")]])), ["app b 0", "app a 1"]);
});

test("a group that a new notice brings up is drawn anew, and the ones it passes are not", () => {
  const first = placesAfter([], [[app(3, "a")], [app(2, "b")], [app(1, "c")]]);
  assert.deepEqual(turns(placesAfter(first, [[app(4, "c"), app(1, "c")], [app(3, "a")], [app(2, "b")]])), ["app c 1", "app a 0", "app b 0"]);
});

test("a group that stays at its place keeps its turn", () => {
  const first = placesAfter([], [[app(4, "a"), app(3, "a")], [app(2, "b")]]);
  assert.deepEqual(turns(placesAfter(first, [[app(3, "a")], [app(2, "b")]])), ["app a 0", "app b 0"]);
  assert.deepEqual(turns(placesAfter(first, [[app(5, "a"), app(4, "a")], [app(2, "b")]])), ["app a 0", "app b 0"]);
});

test("the places are the same object while nothing differs", () => {
  const groups = [[app(2, "a")], [app(1, "b")]];
  const first = placesAfter([], groups);
  assert.equal(placesAfter(first, groups.map(group => [...group])), first);
});
