import assert from "node:assert/strict";
import test from "node:test";
import { appRemoval } from "../src/appRemoval.ts";

const app = {
  id: "org.example.Draw", source: "studio", place: "account", isInImage: false,
  isInstalled: true, isSystemApp: false, publisher: "Studio", hasData: true,
  installation: { kind: "value", value: "first" }, installed: 1760000000, commit: "a",
};
const unrecorded = { ...app, installation: { kind: "missing", reason: "not-recorded" } };
const reinstalled = { ...app, installation: { kind: "value", value: "second" } };
const updated = { ...app, installed: app.installed - 1, commit: "b" };
const target = { id: app.id, source: app.source, place: app.place, installation: "first" };

function trial(selected, receive = async () => "accepted") {
  const calls = [];
  const removal = appRemoval((target, choice) => {
    calls.push({ target, choice });
    return receive(target, choice);
  });
  removal.observe(selected);
  return { removal, calls, question: removal.ask() };
}

test("require a choice even at unknown or zero size, and deliver only that choice", async () => {
  for (const choice of ["keep", "delete"]) {
    for (const hasData of [true, undefined]) {
      for (const size of [10, 0, undefined]) {
        const { question, calls } = trial({ ...app, hasData, size });
        assert.equal(question.canDeleteData, true);
        assert.equal(await question.confirm(), "choose");
        assert.equal(await question.confirm("remove"), "choose");
        assert.equal(await question.confirm(choice), "accepted");
        assert.deepEqual(calls, [{ target, choice }]);
      }
    }
  }
});

test("known empty or explicitly unrecorded only permits keeping data", async () => {
  for (const row of [{ ...app, hasData: false }, unrecorded]) {
    const { question, calls } = trial(row);
    assert.equal(question.canDeleteData, false);
    assert.equal(await question.confirm("delete"), row === unrecorded ? "refused" : "choose");
    assert.deepEqual(calls, []);
    assert.equal(await question.confirm("keep"), "accepted");
    assert.deepEqual(calls, [{ target: { ...target, installation: row.installation.value }, choice: "keep" }]);
  }
});

test("Cancel changes nothing and cancelled callbacks cannot act on a fresh question", async () => {
  const row = structuredClone(app);
  const { question, removal, calls } = trial(row);
  assert.equal(removal.ask(), undefined);
  question.cancel();
  const fresh = removal.ask();
  question.cancel();
  assert.equal(await question.confirm("delete"), "closed");
  assert.equal(fresh.isOpen, true);
  assert.deepEqual(row, app);
  assert.deepEqual(calls, []);
});

const barred = [
  { isInstalled: false }, { isSystemApp: true }, { place: "image" }, { isInImage: true },
  { isInImage: undefined }, { id: "" }, { source: undefined }, { place: undefined },
  { installation: undefined }, { installation: { kind: "value", value: "" } },
  { installation: { kind: "missing", reason: "not-known" } },
  { installation: { kind: "value", value: 17 } },
  { installation: { ...app.installation, reason: "not-recorded" } },
  { installation: { ...unrecorded.installation, value: "first" } },
];

test("removed, system, override and missing or contradictory evidence never start removal", () => {
  assert.equal(trial(undefined).question, undefined);
  for (const patch of barred) assert.equal(trial({ ...app, ...patch }).question, undefined);
});

test("a changed selection, identity or data invalidates both choices even after returning", async () => {
  for (const patch of [...barred, { id: "other" }, { source: "elsewhere" }, { publisher: "Other" },
    { hasData: false }, { hasData: undefined }, reinstalled, unrecorded, undefined]) {
    const { question, removal, calls } = trial(app);
    removal.observe(patch && { ...app, ...patch });
    removal.observe(app);
    assert.equal(question.isOpen, false);
    assert.equal(await question.confirm("delete"), "closed");
    assert.equal(await question.confirm("keep"), "closed");
    assert.deepEqual(calls, []);
  }
});

test("capture scalars across in-place changes, ignoring date, size and build", async () => {
  const row = structuredClone(app);
  const { question, removal, calls } = trial(row);
  Object.assign(row, { ...updated, installation: row.installation, size: 20 });
  removal.beginList()(row);
  assert.equal(question.isOpen, true);
  row.installation.value = "second";
  removal.observe(row);
  assert.equal(await question.confirm("keep"), "closed");
  assert.deepEqual(calls, []);
});

// Simulate the recipient checking the installation at delivery, after the
// question was answered but before Files has received another inventory.
function receive(expected, choice, current) {
  if (!current || current.isInImage || current.id !== expected.id || current.source !== expected.source
    || current.place !== expected.place || current.installation.value !== expected.installation) {
    return "changed";
  }
  return choice === "delete" && !current.installation.value ? "refused" : "accepted";
}

test("an update can proceed but an unseen same-second reinstall or lost record cannot", async () => {
  for (const choice of ["keep", "delete"]) {
    for (const next of [updated, reinstalled, unrecorded, { ...app, source: "other" },
      { ...app, place: "image" }, { ...app, isInImage: true }, undefined]) {
      const gate = Promise.withResolvers();
      const { question, calls, removal } = trial(app, async (expected, choice) =>
        receive(expected, choice, await gate.promise));
      const pending = question.confirm(choice);
      gate.resolve(next);
      assert.equal(await pending, next === updated ? "accepted" : "changed");
      assert.equal(await question.confirm(choice), "closed");
      removal.observe(next);
      assert.equal(removal.ask(), undefined);
      assert.deepEqual(calls, [{ target, choice }]);
    }
  }
  const absent = { ...target, installation: undefined };
  assert.equal(receive(absent, "delete", unrecorded), "refused");
  assert.equal(receive(absent, "keep", reinstalled), "changed");
});

test("rapid repeats, a late cancel and a lost reply require a fresh list and another choice", async () => {
  const gate = Promise.withResolvers();
  const { question, calls, removal } = trial(app, () => gate.promise);
  const earlier = removal.beginList();
  const pending = question.confirm("keep");
  assert.equal(await question.confirm("delete"), "closed");
  question.cancel();
  earlier(app);
  assert.equal(removal.ask(), undefined);
  const concurrent = removal.beginList();
  gate.reject(new Error("lost reply"));
  assert.equal(await pending, "unknown");
  concurrent(app);
  removal.observe(app);
  assert.equal(await question.confirm("keep"), "closed");
  assert.equal(removal.ask(), undefined);
  const late = removal.beginList();
  const latest = removal.beginList();
  late(app);
  assert.equal(removal.ask(), undefined);
  latest(reinstalled);
  const fresh = removal.ask();
  latest(app);
  assert.equal(fresh.isOpen, true);
  assert.equal(await fresh.confirm(), "choose");
  assert.deepEqual(calls, [{ target, choice: "keep" }]);
});

test("a List started for an older selection cannot restore it or unlock another removal", async () => {
  const mail = { ...app, id: "org.example.Mail" };
  const { removal, question, calls } = trial(app);
  const old = removal.beginList();
  removal.observe(mail);
  old(app);
  assert.equal(question.isOpen, false);
  assert.equal(await removal.ask().confirm("keep"), "accepted");
  assert.deepEqual(calls, [{ target: { ...target, id: mail.id }, choice: "keep" }]);

  const stale = removal.beginList();
  removal.observe(app);
  removal.observe(mail);
  stale(mail);
  assert.equal(removal.ask(), undefined);
  const fresh = removal.beginList();
  removal.observe({ ...mail, commit: "new build" });
  fresh(mail);
  assert.equal(removal.ask().isOpen, true);
});
