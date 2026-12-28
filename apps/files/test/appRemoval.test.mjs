import assert from "node:assert/strict";
import test from "node:test";
import { appsService, installationsOf } from "@rouge-kit/system";
import { unreadableImage } from "@rouge-kit/system/testing";
import { appRemoval } from "../src/appRemoval.ts";

const partial = unreadableImage.List;
const known = { ...partial, image_apps: "known" };
const record = { ...known.apps[0], installed: 1760000000, installation: "first", others: [] };

function listed(fields = {}, list = known) {
  const row = appsService.list.read({ ...list, apps: [{ ...record, ...fields }] }).apps[0];
  return { ...row, isInstalled: true, isSystemApp: false, publisher: "Studio", hasData: true };
}

const app = listed();
const unrecorded = listed({ installation: undefined, installation_missing: "not-recorded" });
const reinstalled = listed({ installation: "second" });
const updated = listed({ installed: record.installed - 1, commit: "b" });
const target = { id: app.id, source: app.source, place: app.place, installations: ["first"] };

function trial(selected, receive = async () => "completed", choices = "keepOrDelete") {
  const calls = [];
  const removal = appRemoval(choices, (target, choice) => {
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
        assert.equal(question.defaultChoice, "keep");
        assert.equal(question.canDeleteData, true);
        assert.equal(await question.confirm(), "choose");
        assert.equal(await question.confirm("remove"), "choose");
        assert.equal(await question.confirm(choice), "completed");
        assert.deepEqual(calls, [{ target, choice }]);
      }
    }
  }
});

test("known empty only permits keeping data", async () => {
  const { question, calls } = trial({ ...app, hasData: false });
  assert.equal(question.canDeleteData, false);
  assert.equal(await question.confirm("delete"), "choose");
  assert.deepEqual(calls, []);
  assert.equal(await question.confirm("keep"), "completed");
  assert.deepEqual(calls, [{ target, choice: "keep" }]);
});

test("a keep-only sender never offers deletion, even with known data", async () => {
  for (const size of [10, 0, undefined]) {
    const { question, calls } = trial({ ...app, size }, undefined, "keepOnly");
    assert.equal(question.defaultChoice, "keep");
    assert.equal(question.canDeleteData, false);
    assert.equal(await question.confirm(), "choose");
    assert.equal(await question.confirm("delete"), "refused");
    assert.equal(await question.confirm("keep"), "closed");
    assert.deepEqual(calls, []);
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
  { otherBranches: undefined }, { installation: undefined }, { installation: { kind: "value", value: "" } },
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
function receive(expected, current) {
  if (!current || current.isInImage !== false || current.id !== expected.id || current.source !== expected.source
    || current.place !== expected.place || current.isInstalled !== true || current.isSystemApp !== false) {
    return "changed";
  }
  if (!current.installation || !current.otherBranches) return "changed";
  const ids = installationsOf(current);
  return ids && ids.length === expected.installations.length
    && expected.installations.every(id => ids.includes(id)) ? "completed" : "changed";
}

test("an update can proceed but an unseen same-second reinstall or lost record cannot", async () => {
  for (const choice of ["keep", "delete"]) {
    for (const next of [updated, reinstalled, unrecorded, { ...app, source: "other" },
      { ...app, place: "image" }, { ...app, isInImage: true }, undefined]) {
      const gate = Promise.withResolvers();
      const { question, calls, removal } = trial(app, async expected =>
        receive(expected, await gate.promise));
      const pending = question.confirm(choice);
      gate.resolve(next);
      assert.equal(await pending, next === updated ? "completed" : "changed");
      assert.equal(await question.confirm(choice), "closed");
      removal.observe(next);
      assert.equal(removal.ask(), undefined);
      assert.deepEqual(calls, [{ target, choice }]);
    }
  }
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
  assert.equal(await removal.ask().confirm("keep"), "completed");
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

const beta = { branch: "beta", source: "studio", installation: "second" };
const alpha = { branch: "alpha", source: "studio", installation: "third" };
const several = listed({ others: [beta, alpha] });

test("different branch order retains both choices and sends the complete set once", async () => {
  const reordered = listed({ others: [alpha, beta] });
  for (const choice of ["keep", "delete"]) {
    const { removal, question, calls } = trial(several, async expected => receive(expected, reordered));
    removal.beginList()(reordered);
    assert.equal(await question.confirm(choice), "completed");
    assert.deepEqual(calls, [{ target: { ...target, installations: ["first", "second", "third"] }, choice }]);
  }
});

test("a branch added, removed or reinstalled invalidates the question and any pending delivery", async () => {
  for (const next of [
    listed({ others: [beta, alpha, { ...beta, branch: "dev", installation: "fourth" }] }),
    listed({ others: [alpha] }),
    listed({ others: [{ ...beta, installation: "fourth" }, alpha] }),
    listed({ installation: "fourth", others: [beta, alpha] }),
  ]) {
    for (const choice of ["keep", "delete"]) {
      const gate = Promise.withResolvers();
      const { removal, question, calls } = trial(several, async expected => receive(expected, await gate.promise));
      removal.observe(next);
      removal.observe(several);
      assert.equal(await question.confirm(choice), "closed");
      assert.deepEqual(calls, []);
      const pending = removal.ask().confirm(choice);
      gate.resolve(next);
      assert.equal(await pending, "changed");
      assert.equal(removal.ask(), undefined);
      removal.beginList()(next);
      const fresh = removal.ask();
      assert.equal(await fresh.confirm(), "choose");
      assert.equal(calls.length, 1);
      assert.equal(await fresh.confirm(choice), "completed");
      assert.equal(calls.length, 2);
    }
  }
});

test("an incomplete or older List cannot authorize either removal choice", async () => {
  const { image_apps, ...older } = partial;
  const repeated = appsService.list.read({ ...known, apps: [record, { ...record, installation: "second" }] });
  for (const next of [
    { ...app, ...repeated.apps[0] },
    listed({ others: [{ ...beta, installation: record.installation }] }),
    listed({ others: [beta, { ...alpha, installation: beta.installation }] }),
    listed({}, partial), listed({}, older), listed({ in_image: true }), listed({ place: "image", in_image: true }),
    unrecorded, listed({ installation: undefined }), listed({ others: undefined }),
    listed({ others: undefined, installation: undefined }),
    listed({ installation: "" }), listed({ others: [{ ...beta, installation: "" }] }),
    listed({ others: [alpha, { ...beta, installation: undefined }] }),
    listed({ others: [alpha, { ...beta, installation: undefined, installation_missing: "not-recorded" }] }),
  ]) {
    assert.equal(trial(next).question, undefined);
    for (const choice of ["keep", "delete"]) {
      let gate = Promise.withResolvers();
      const { removal, question, calls } = trial(app, async expected => receive(expected, await gate.promise));
      removal.beginList()(next);
      assert.equal(await question.confirm(choice), "closed");
      assert.deepEqual(calls, []);

      removal.beginList()(app);
      const pending = removal.ask().confirm(choice);
      const beforeReply = removal.beginList();
      gate.resolve(next);
      assert.equal(await pending, "changed");
      beforeReply(app);
      assert.equal(removal.ask(), undefined);
      const stale = removal.beginList();
      removal.beginList()(next);
      stale(app);
      assert.equal(removal.ask(), undefined);
      removal.beginList()(app);
      const fresh = removal.ask();
      assert.equal(fresh.isOpen, true);
      assert.equal(calls.length, 1);
      gate = Promise.withResolvers();
      const accepted = fresh.confirm(choice);
      gate.resolve(app);
      assert.equal(await accepted, "completed");
      assert.equal(calls.length, 2);
    }
  }
});

test("trial: broken on purpose (T2287)", () => { throw new Error("broken on purpose"); });
