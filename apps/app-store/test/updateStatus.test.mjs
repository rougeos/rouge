import assert from "node:assert/strict";
import { test } from "node:test";
import { bundleControllers } from "./bundleControllers.mjs";

const { controllers: { appsService, updateStatus } } = await bundleControllers("update-status", `
  export { appsService } from "@rouge-kit/system";
  export { updateStatus } from "./src/updateStatus.ts";
`);

const id = "org.example.Editor";
const source = "store";
const supplier = { name: source, title: "Store", ours: true, state: "on" };
const copy = {
  id, source, commit: "same", version: "1", place: "account", installation: "first", installed: 16,
  disk: 10, in_image: false, running: true, update: false, restart: false, others: [],
};
const list = { apps: [copy], sources: [supplier], image_apps: "known", open_mark: "open", sources_mark: "sources" };
const job = { id, source, job: "one", kind: "update", by: "itself", step: "downloading", percent: 42 };
const done = { id, source, job: "one", kind: "update", by: "itself", step: "done", changed: true, restart: true };
const group = { job: "round", kind: "update_all", id_missing: "many", by: "itself", step: "downloading", percent: 81 };
const marks = { open_mark: "open", sources_mark: "sources" };

function status(jobs, inventory = list, observation = marks, isStale = false) {
  const store = { inventory: appsService.list.read(inventory), isStale };
  return updateStatus(store, { kind: "value", value: appsService.watch.read({ jobs, updates: "on", ...observation }) });
}

test("an app keeps its own measured share across handoff and clears it on every other step", () => {
  const active = status([job, group]);
  assert.deepEqual(active.group, { job: "round", isAutomatic: true });
  assert.deepEqual(active.jobs, [{ id, source, job: "one", kind: "update", stage: "downloading", isAutomatic: true, downloadPercent: 42 }]);
  const manual = status([{ ...job, by: "person" }, { ...group, by: "person" }]);
  assert.deepEqual(manual.group, { job: "round", isAutomatic: false });
  assert.equal(manual.jobs[0].isAutomatic, false);
  assert.equal(manual.jobs[0].downloadPercent, 42);
  for (const step of ["waiting", "preparing", "installing", "removing"]) {
    const view = status([{ ...job, kind: step === "removing" ? "remove" : "install", step }]);
    assert.equal(view.jobs[0].stage, step);
    assert.equal(view.jobs[0].downloadPercent, undefined);
    assert.deepEqual(view.recent, []);
  }
  for (const percent of [100, 0, 19]) {
    const view = status([{ ...job, percent }]);
    assert.equal(view.jobs[0].downloadPercent, percent);
    assert.deepEqual(view.recent, []);
  }
});

test("shared work and group progress do not invent a job or a percentage for an app", () => {
  const shared = { kind: "update", id_missing: "shared", job: "shared", by: "itself", step: "downloading", percent: 8 };
  const automatic = status([shared, group]);
  assert.deepEqual(automatic.jobs, []);
  assert.equal(automatic.group.isAutomatic, true);
  const personal = { ...job, by: "person", source: "another" };
  assert.equal(status([personal, group]).jobs[0].source, "another");
  assert.equal(status([personal, group]).jobs[0].isAutomatic, false);
  assert.equal(status([job]).group, undefined);
  assert.equal(status([group, { ...group, job: "two" }]).group, undefined);
  assert.equal(status([group, { ...job, job: group.job }]).group, undefined);
  assert.equal(status([{ ...group, id_missing: "shared" }]).group, undefined);
  assert.deepEqual(status([{ ...job, source: undefined }]).jobs, []);
});

test("a successful round does not count failures, cancellations, no-ops, installs or shared changes", () => {
  const jobs = [
    { ...job, step: "failed", error: "Offline" },
    { ...job, job: "two", step: "cancelled" },
    { ...done, job: "three", changed: false },
    { ...done, job: "four", kind: "install" },
    { ...done, job: "five", id: undefined, source: undefined, id_missing: "shared" },
    { ...group, step: "done", changed: true, restart: false },
  ];
  const result = status(jobs);
  assert.deepEqual(result.jobs, []);
  assert.deepEqual(result.recent, []);
  assert.equal(result.group, undefined);
  assert.deepEqual(status([done, ...jobs.slice(4)]).recent, [{ id, source, job: "one" }]);
  for (const result of jobs.slice(0, 2)) {
    assert.deepEqual(status([{ ...result, kind: "install" }]).recent, []);
  }
});

test("retained changes follow Watch order once per app and expire with it, without inferred dates", () => {
  const second = { ...copy, id: "org.example.Player", installation: "second", installed: 1000 };
  const inventory = { ...list, apps: [second, copy] };
  const jobs = [
    { ...done, job: "newer", changed: false },
    done,
    { ...done, job: "other", id: second.id },
    { ...done, job: "old" },
  ];
  assert.deepEqual(status(jobs, inventory).recent, [{ id, source, job: "one" }, { id: second.id, source, job: "other" }]);
  assert.deepEqual(status([], inventory).recent, []);
  assert.deepEqual(status([done, done]).recent, []);
  assert.deepEqual(status([done], inventory, marks, true).recent, []);
  assert.deepEqual(status([done], inventory, { ...marks, sources_mark: "changed" }).recent, []);
});

test("a replacement from the same source and build cannot inherit a prior result after removal", () => {
  const replacement = { ...list, apps: [{ ...copy, installation: "replacement" }] };
  const removed = { ...done, kind: "remove", job: "removed" };
  const installed = { ...done, kind: "install", job: "reinstalled" };
  for (const boundary of [removed, installed, { ...removed, source: undefined, changed: false }]) {
    assert.deepEqual(status([boundary, done], replacement).recent, []);
  }
  assert.deepEqual(status([installed, removed, done], replacement).recent, []);
  assert.deepEqual(status([{ ...done, job: "elsewhere", source: "another" }, done], replacement).recent, []);
  assert.deepEqual(status([{ ...done, job: "later" }, installed, removed, done], replacement).recent, [{ id, source, job: "later" }]);
  for (const apps of [[], [{ ...copy, source: "another" }], [{ ...copy, place: "image" }], [{ ...copy, installation: undefined }]]) {
    assert.deepEqual(status([done], { ...list, apps }).recent, []);
  }
});

test("an install stays visible while the first inventory is pending, without attributing another job to it", () => {
  const snapshot = { kind: "value", value: appsService.watch.read({ jobs: [
    { ...job, kind: "install", job: "pending" }, done,
  ], ...marks }) };
  const pending = updateStatus({ inventory: undefined, isStale: false }, snapshot);
  assert.deepEqual(pending.jobs.map(row => row.job), ["pending"]);
  assert.equal(pending.stateOf(id, source), undefined);
  assert.equal(pending.needsRestart(id, source), undefined);
  assert.deepEqual(pending.recent, []);
});

test("an available update needs the account copy, known branches and all their enabled sources", () => {
  const branch = { source: "another", installation: "beta", branch: "beta" };
  const update = { ...copy, update: true, others: [branch] };
  const inventory = { ...list, apps: [update], sources: [supplier, { ...supplier, name: "another" }] };
  const current = status([], inventory);
  assert.equal(current.stateOf(id, source), "new");
  assert.equal(current.stateOf(id, "another"), undefined);
  assert.equal(current.stateOf(id, undefined), undefined);
  assert.equal(current.stateOf("unknown", source), undefined);
  for (const change of [
    { apps: [{ ...update, place: "image" }] }, { apps: [{ ...update, others: undefined }] },
    { apps: [{ ...update, installation: branch.installation }] }, { apps: [{ ...update, update: undefined }] },
    { image_apps: "not-known" }, { sources: [supplier] }, { sources: [{ ...supplier, state: "off" }, inventory.sources[1]] },
  ]) {
    assert.equal(status([], { ...inventory, ...change }).stateOf(id, source), "installed");
  }
  assert.equal(status([], inventory, { ...marks, sources_mark: "changed" }).stateOf(id, source), "installed");
  assert.equal(status([], inventory, marks, true).stateOf(id, source), "installed");
});

test("only current matching open marks and the installed flag can ask for a restart", () => {
  assert.equal(status([done]).needsRestart(id, source), false);
  const staged = { ...list, apps: [{ ...copy, restart: true }] };
  const fresh = status([], staged);
  assert.equal(fresh.stateOf(id, source), "ready");
  assert.equal(fresh.needsRestart(id, source), true);
  assert.equal(fresh.needsRestart(id, "another"), undefined);
  const next = status([], { ...list, apps: [{ ...copy, restart: true, update: true }] });
  assert.equal(next.stateOf(id, source), "new");
  assert.equal(next.needsRestart(id, source), true);
  for (const result of [
    status([done], staged, marks, true), status([done], staged, { open_mark: "other" }), status([done], staged, {}),
    status([done], { ...staged, open_mark: undefined }), status([done], { ...list, apps: [{ ...copy, restart: undefined }] }),
  ]) {
    assert.equal(result.needsRestart(id, source), undefined);
    assert.equal(result.stateOf(id, source), "installed");
  }
});

test("no Watch gives no current progress, history, update offer or restart advice", () => {
  const inventory = appsService.list.read({ ...list, apps: [{ ...copy, update: true, restart: true }] });
  for (const kind of ["unknown", "noService"]) {
    const result = updateStatus({ inventory, isStale: false }, { kind });
    assert.deepEqual(result.jobs, []);
    assert.deepEqual(result.recent, []);
    assert.equal(result.group, undefined);
    assert.equal(result.stateOf(id, source), "installed");
    assert.equal(result.needsRestart(id, source), undefined);
  }
});
