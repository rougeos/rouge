import assert from "node:assert/strict";
import test from "node:test";
import { appsService } from "@rouge-kit/system";
import { unreadableImage } from "@rouge-kit/system/testing";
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
  if (!current || current.isInImage !== false || current.id !== expected.id || current.source !== expected.source
    || current.place !== expected.place || current.isInstalled !== true || current.isSystemApp !== false) {
    return "changed";
  }
  const record = current.installation;
  if (expected.installation === undefined) {
    if (record?.kind !== "missing" || record.reason !== "not-recorded" || "value" in record) return "changed";
    return choice === "keep" ? "accepted" : "refused";
  }
  return record?.kind === "value" && record.value === expected.installation && !("reason" in record)
    ? "accepted" : "changed";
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
  assert.equal(receive(absent, "keep", unrecorded), "accepted");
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

test("missing installation evidence never means a confirmed unrecorded installation", () => {
  const absent = { ...target, installation: undefined };
  for (const installation of [undefined, { kind: "missing", reason: "not-known" },
    { kind: "value" }, { ...unrecorded.installation, value: "first" }]) {
    const row = { ...app, installation };
    for (const expected of [target, absent]) {
      for (const choice of ["keep", "delete"]) assert.equal(receive(expected, choice, row), "changed");
    }
  }
});

test("an incomplete or older List at delivery cannot authorize either removal choice", async () => {
  const partial = unreadableImage.List;
  const { image_apps, ...older } = partial;
  const known = { ...partial, image_apps: "known" };
  const account = appsService.list.read(known).apps[0];
  assert.equal(account.isInImage, false);
  // The service does not supply an installation yet. Only this trial adds one.
  assert.equal(trial({ ...account, isInstalled: true, isSystemApp: false }).question, undefined);
  const ready = { ...app, ...account };
  for (const reply of [partial, older,
    { ...known, apps: [{ ...known.apps[0], in_image: true }] },
    { ...known, apps: [{ ...known.apps[0], place: "image", in_image: true }] }]) {
    const list = appsService.list.read(reply);
    const next = { ...app, ...list.apps[0] };
    assert.equal(list.imageApps, reply === partial || reply === older ? "not-known" : "known");
    assert.equal(next.isInImage, list.imageApps === "known" ? true : undefined);
    assert.equal(trial(next).question, undefined);
    for (const choice of ["keep", "delete"]) {
      let gate = Promise.withResolvers();
      const { removal, question, calls } = trial(ready, async (target, answer) =>
        receive(target, answer, await gate.promise));
      removal.beginList()(next);
      assert.equal(await question.confirm(choice), "closed");
      assert.deepEqual(calls, []);

      removal.beginList()(ready);
      const pending = removal.ask().confirm(choice);
      const beforeReply = removal.beginList();
      gate.resolve(next);
      assert.equal(await pending, "changed");
      beforeReply(ready);
      assert.equal(removal.ask(), undefined);
      const stale = removal.beginList();
      removal.beginList()(next);
      stale(ready);
      assert.equal(removal.ask(), undefined);
      removal.beginList()(ready);
      const fresh = removal.ask();
      assert.equal(fresh.isOpen, true);
      assert.equal(calls.length, 1);
      gate = Promise.withResolvers();
      const accepted = fresh.confirm(choice);
      gate.resolve(ready);
      assert.equal(await accepted, "accepted");
      assert.equal(calls.length, 2);
    }
  }
});
