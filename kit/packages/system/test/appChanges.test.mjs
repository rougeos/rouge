// Which readings a change retires (src/appChanges.ts, T1331), against the package's fake apps service: a reinstall of the same build, which no desktop entry and
// no commit shows, told before a read's answer and after it. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { followAppChanges } from "../src/appChanges.ts";
import { appsService } from "../src/appsService.ts";
import { callService } from "../src/serviceCall.ts";
import { startFakeService } from "../src/testing.ts";

const ID = "org.gnome.Maps", OTHER = "org.example.Other";
const APP = {
  id: ID, name: "Maps", version: "49.2", source: "flathub", commit: "5c1f", disk: 1, place: "account",
  in_image: false, running: false, installation: "i-1", others: [], open: [],
};
const SEEN = { image_apps: "known", kept_apps: "known", open_mark: "5e1f" };

/** The apps service at the place an app looks for it, until the test ends. */
async function service(t, onCall) {
  const fake = await startFakeService(appsService.list.service, onCall);
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  t.after(async () => {
    process.env.XDG_RUNTIME_DIR = before;
    await fake.stop();
  });
  return fake;
}

const job = (name, kind, step, more) => ({ job: name, kind, id: ID, source: "flathub", by: "person", step, ...more });

/** A follower, with what it was called with, and a fake whose Watch the test answers by hand. */
async function followed(t) {
  const watches = [];
  const reads = [];
  const fake = await service(t, (call) => (call.method === "Watch" ? watches : reads).push(call));
  const heard = [];
  let wake = () => {};
  const changes = followAppChanges((id) => {
    heard.push(id);
    wake();
  });
  t.after(() => changes.stop());
  const until = async (is) => {
    const end = performance.now() + 5000;
    while (!is()) {
      assert.ok(performance.now() < end, "waited too long");
      await new Promise((resolve) => {
        wake = resolve;
        setTimeout(resolve, 5);
      });
    }
  };
  await until(() => watches.length === 1);
  /** Sends the jobs, then waits until they have been taken: the last of them is about an app of its
   *  own, which is told after the others. */
  let turn = 0;
  const tell = async (...jobs) => {
    const last = `org.example.Turn${turn++}`;
    watches.at(-1).progress({ jobs: [...jobs, { ...job(`turn-${turn}`, "remove", "done", { changed: true, restart: false }), id: last }], updates: "on" });
    await until(() => heard.includes(last));
    return heard.splice(0).filter((id) => !id?.startsWith("org.example.Turn"));
  };
  const begin = async () => {
    watches.at(-1).progress({ jobs: [], updates: "on" });
    await until(() => heard.length > 0);
    assert.deepEqual(heard.splice(0), [undefined]);
  };
  return { fake, changes, watches, reads, heard, until, tell, begin };
}

const REMOVED = job("1", "remove", "done", { changed: true, restart: false });
const INSTALLED_AGAIN = job("2", "install", "done", { changed: true, restart: false });

test("the same build removed and put back, told before the answer of a read and after it", async (t) => {
  const { changes, reads, until, tell, begin } = await followed(t);
  await begin();

  // Told while the read is on its way: its answer is of the old installation.
  const early = changes.mark();
  const reading = callService(appsService.read, { id: ID });
  await until(() => reads.length === 1);
  assert.deepEqual(await tell(REMOVED, INSTALLED_AGAIN), [ID, ID]);
  reads[0].answer({ app: APP, ...SEEN });
  assert.equal((await reading).value.app.installation.value, "i-1");
  assert.deepEqual([early(ID), early(OTHER)], [false, true], "the other app stays usable");

  // The answer first: it holds until the change is told.
  const late = changes.mark();
  const again = callService(appsService.read, { id: ID });
  await until(() => reads.length === 2);
  reads[1].answer({ app: APP, ...SEEN });
  await again;
  assert.equal(late(ID), true);
  assert.deepEqual(await tell(job("3", "remove", "removing")), [ID]);
  assert.deepEqual([late(ID), late(OTHER)], [false, true]);
  assert.equal(changes.mark()(ID), true, "a read begun after it holds");
});

test("what retires a reading: a job that has written, once for each of its steps", async (t) => {
  const { changes, tell, begin } = await followed(t);
  await begin();
  const since = changes.mark();
  const downloading = (percent) => job("1", "install", "downloading", { percent });
  assert.deepEqual(await tell(job("1", "install", "waiting")), []);
  assert.deepEqual(await tell(job("1", "install", "preparing")), []);
  assert.deepEqual(await tell(downloading(1)), []);
  assert.equal(since(ID), true, "nothing is written yet");
  assert.deepEqual(await tell(job("1", "install", "installing")), [ID]);
  assert.deepEqual(await tell(job("1", "install", "installing")), [], "the same answer again");
  assert.deepEqual(await tell(INSTALLED_AGAIN, job("1", "install", "failed", { error: "Failed" })), [ID, ID]);
  assert.deepEqual(await tell(job("4", "remove", "cancelled"), job("5", "move", "checking")), [ID, ID]);
  // A job about no one app says nothing of any: each part has a job of its own.
  const { id, ...all } = job("6", "update_all", "done", { changed: true, restart: false });
  assert.deepEqual(await tell({ ...all, id_missing: "many" }), []);
});

test("without the service nothing holds, and everything is told again when it is back", async (t) => {
  const { changes, watches, heard, until, begin } = await followed(t);
  const before = changes.mark();
  assert.equal(before(ID), false, "no answer yet");
  await begin();
  assert.equal(before(ID), false, "read before the service was heard");
  const since = changes.mark();
  assert.equal(since(ID), true);
  watches[0].close();
  await until(() => heard.length > 0);
  assert.deepEqual(heard.splice(0), [undefined]);
  assert.deepEqual([since(ID), changes.mark()(ID)], [false, false]);
  await until(() => watches.length === 2);
  await begin();
  assert.deepEqual([since(ID), changes.mark()(ID)], [false, true]);
});

test("one Watch for all who follow, and a mark does not outlive its follower", async (t) => {
  const { fake, changes, watches, heard, begin, tell } = await followed(t);
  const second = [];
  const other = followAppChanges((id) => second.push(id));
  await begin();
  // Time for a second Watch to arrive, were one asked for.
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual([fake.calls, watches.length, second], [["Watch"], 1, [undefined]]);
  const since = other.mark();
  other.stop();
  assert.deepEqual([since(ID), changes.mark()(ID), heard], [false, true, []]);
  assert.deepEqual(await tell(REMOVED), [ID], "the other follower is still told");
  const last = changes.mark();
  changes.stop();
  assert.equal(last(ID), false);
});
