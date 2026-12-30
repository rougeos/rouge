// F14 only. Run the bundle as the disposable TEST account, with automatic
// updates off. The guest supplies both expected commits from its repository.
// Nothing here runs the installed app or changes permissions.
import assert from "node:assert/strict";
import { setTimeout as pause } from "node:timers/promises";
import { createElement, useLayoutEffect } from "react";
import { render } from "@rouge-kit/react";
import { appsService, callService, followService, installationsOf } from "@rouge-kit/system";
import { useStoreActions } from "../src/useStoreActions.ts";
import { useStoreInventory } from "../src/useStoreInventory.ts";
import { storeJobs, useStoreJobs } from "../src/useStoreJobs.ts";

const id = "org.rouge.Test.Jobs.Store";
const source = "rouge-test";
const selection = { id, offer: { source } };
const counts = { install: 0, update: 0, remove: 0 };
const jobs = new Map();
const unrelated = new Set();
let phase = "arguments";
let view, installation, expected, printed;
const first = process.argv[3];

function finish(result) {
  if (printed) return;
  printed = true;
  const ok = result === "matched";
  const row = { result, phase: ok ? undefined : phase, ...counts, jobs: jobs.size };
  process.stdout.write(JSON.stringify(row) + "\n", () => process.exit(ok ? 0 : 1));
}
process.once("uncaughtException", () => finish("error"));
process.once("unhandledRejection", () => finish("error"));
setTimeout(() => finish("timeout"), 120_000);

// No second spelling of a refused method, nor any writes beyond one
// invocation of the action just requested, with exactly its reviewed target.
function here(method) {
  const { formerInterface, ...service } = method.service;
  assert.equal(service.interface, "com.rougeos.Apps");
  assert.deepEqual(service.socket, { perPerson: "rouge-apps/apps" });
  return { ...method, service };
}

function call(method, args, options) {
  if (method === appsService.list || method === appsService.watch) assert.deepEqual(args, {});
  else if (method === appsService.look) assert.deepEqual(args, { id, source });
  else if (method === appsService.access) assert.deepEqual(args, { id });
  else {
    assert(expected && method === appsService[expected] && !counts[expected]);
    assert.deepEqual(args, expected === "install" ? { id, source, commit: first } : { id, installations: [installation] });
    counts[expected]++;
  }
  return callService(here(method), args, options);
}

let followed = false, refreshed = false;
function follow(method, args, options) {
  if (method === appsService.refresh) {
    assert(phase === "refresh" && !refreshed);
    refreshed = true;
    assert.deepEqual(args, { source });
    return followService(here(method), args, options);
  }
  assert(method === appsService.watch && !followed);
  followed = true;
  assert.deepEqual(args, {});
  return followService(here(method), args, {
    ...options,
    onProgress(snapshot) {
      assert.equal(snapshot.updates.value, "off");
      assert.equal(new Set(snapshot.jobs.map(item => item.job)).size, snapshot.jobs.length);
      for (const job of snapshot.jobs) {
        if (job.appId.value !== id) {
          assert(!jobs.has(job.job));
          unrelated.add(job.job);
          continue;
        }
        assert(!unrelated.has(job.job));
        assert(job.job && job.by === "person" && job.source === source);
        if (!jobs.has(job.job)) {
          assert(expected && job.kind === expected && counts[expected] === 1);
          assert(![...jobs.values()].includes(job.kind));
          jobs.set(job.job, job.kind);
        }
        assert.equal(jobs.get(job.job), job.kind);
      }
      options.onProgress(snapshot);
    },
  });
}

const stream = storeJobs(follow);
function Probe() {
  const store = useStoreInventory("manage", selection, call, follow);
  const { snapshot } = useStoreJobs(stream);
  const actions = useStoreActions(store, stream, call);
  useLayoutEffect(() => { view = { store, snapshot, actions }; });
  return null;
}

// Wait for commits to the mounted reader. Never repeat an operation to poll.
async function until(ready) {
  while (true) {
    assert(!stream.interruptions && !view?.store.failure);
    if (view?.snapshot.kind === "value" && ready()) return;
    await pause(10);
  }
}

async function reading(previous, commit, offer) {
  await until(() => {
    const { page, inventory } = view.store;
    if (inventory === previous || !page?.isCurrent()) return false;
    assert.equal(inventory.imageApps, "known");
    assert(page.source?.isOn && inventory.sources.filter(entry => entry.name === source).length === 1);
    assert.equal(page.installed?.commit, commit);
    if (commit) {
      const app = page.installed;
      assert(app.place === "account" && app.source === source && app.isInImage === false);
      const keys = installationsOf(app);
      assert(keys?.length === 1 && keys[0]);
      installation ??= keys[0];
      assert.equal(keys[0], installation);
      if (page.access?.kind === "loading") return false;
      assert.equal(page.access?.kind, "done");
      assert.equal(page.access.value.branch, "stable");
    }
    if (offer) {
      if (page.offered?.kind === "loading") return false;
      assert.equal(page.offered?.kind, "done");
      const found = page.offered.value;
      assert(found.branch === "stable" && found.commit === offer);
      assert.equal(found.can, commit ? "AlreadyInstalled" : "yes");
      if (commit) {
        // After Refresh, List can see the new catalog before Watch does.
        assert.equal(page.installed.hasUpdate.value, true);
        return view.actions.catalogs.isCurrent() && view.actions.update !== undefined;
      }
    }
    return true;
  });
}

async function act(kind, after) {
  phase = kind;
  const previous = view.store.inventory;
  expected = kind;
  view.actions[kind]();
  assert.equal(counts[kind], 1);
  await until(() => {
    const { request, job } = view.actions;
    if (request?.kind !== kind || request.reply.kind === "sending") return false;
    assert.equal(request.reply.kind, "done");
    if (!job) {
      assert(request.isPending);
      return false;
    }
    assert.equal(jobs.get(request.reply.value.job), kind);
    assert.equal(job.job, request.reply.value.job);
    if (["waiting", "preparing", "downloading", "installing", "removing"].includes(job.step)) return false;
    assert(job.step === "done" && job.hasChanged && !job.needsRestart);
    return !request.isPending;
  });
  expected = undefined;
  phase = kind + "-inventory";
  await reading(previous, after);
}

async function nextBuild() {
  phase = "publish";
  process.stdout.write("ready-for-second-build\n");
  let line = "";
  for await (const part of process.stdin.setEncoding("utf8")) {
    line += part;
    assert(line.length <= 68);
    if (line.includes("\n")) {
      assert(/^go [0-9a-f]{64}\n$/.test(line));
      const second = line.slice(3, -1);
      assert.notEqual(first, second);
      return second;
    }
  }
  assert.fail();
}

async function run() {
  assert(process.argv.length === 4 && process.argv[2] === "--f14-disposable");
  assert(/^[0-9a-f]{64}$/.test(first) && process.env.XDG_RUNTIME_DIR?.startsWith("/"));
  phase = "offer";
  // Kit's React root without a window or native module.
  globalThis.__kitHost = { connect() {}, request: () => "null", apply() {}, dropBytes() {}, closingDone() {} };
  render(createElement(Probe));
  await reading(undefined, undefined, first);
  await act("install", first);
  const second = await nextBuild();

  // Look identifies the offered commit. Only List after a successful Refresh
  // tells the Store that the installed copy can be updated.
  phase = "refresh";
  const before = view.store.inventory;
  view.store.refresh(source);
  await until(() => {
    const status = view.store.refreshState?.status;
    if (!status || status.kind === "following") return false;
    assert.equal(status.kind, "done");
    return true;
  });
  await reading(before, first);
  assert.equal(view.store.page.installed.hasUpdate.value, true);
  phase = "second-offer";
  const refreshedList = view.store.inventory;
  view.store.reload();
  await reading(refreshedList, first, second);
  await act("update", second);
  assert.equal(view.store.page.installed.hasUpdate.value, false);
  await act("remove", undefined);
  assert.equal(jobs.size, 3);
  render(null);
}
run().then(() => finish("matched"), () => finish("refused"));
