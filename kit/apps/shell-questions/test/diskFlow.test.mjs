// The rules of the dialog of a disk that cannot be ejected (diskFlow.ts), with a made-up file, look,
// compositor and clock.
//
//     node --test apps/shell-questions/test/diskFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, LET_GO, LOOK_AGAIN, diskFlow } from "../src/diskFlow.ts";

const PHOTOS = "org.example.Photos";
const app = (id) => ({ who: { app: id } });
const program = (name) => ({ who: { program: name } });
const settled = () => new Promise((resolve) => setImmediate(resolve));

const ejected = (eject, partial = {}) => ({
  attachment: "a", eject, askedBy: "person", askedByOther: undefined, end: "busy", heldBy: [], ...partial,
});
const state = (entries, disks = ["a", "b"]) => ({ disks: disks.map((attachment) => ({ attachment })), ejected: entries, vanished: [] });

/** The program's surroundings: what it asked of them, and a clock. */
function desktop() {
  const d = { calls: [], clock: 1000, timers: new Set(), held: { a: [], b: [] }, isNotWhole: false, ejects: [] };
  const on = {};
  d.flow = diskFlow({
    watchDisks: (listener) => (on.disks = listener),
    watchWindows: (listener) => (on.windows = listener),
    watchLocked: (listener) => (on.locked = listener),
    look: async (attachment) => {
      d.calls.push(`look ${attachment}`);
      if (d.fails) throw new Error("no look");
      return { holders: d.held[attachment], isNotWhole: d.isNotWhole };
    },
    eject: (attachment) => new Promise((resolve) => (d.calls.push(`eject ${attachment}`), d.ejects.push(resolve))),
    quitWindows: (ids) => (d.calls.push(`quit [${ids.join(" ")}]`), ids.slice(0, d.fits)),
    stop: (id) => d.calls.push(`stop ${id}`),
    after: (ms, then) => {
      const timer = { at: d.clock + ms, then };
      d.timers.add(timer);
      return () => d.timers.delete(timer);
    },
    now: () => d.clock,
    log: () => {},
  });
  d.tell = async (what, value) => (on[what](value), await settled());
  /** Time goes by, and what waited for it happens. */
  d.pass = async (ms) => {
    const until = d.clock + ms;
    for (;;) {
      const next = [...d.timers].filter((timer) => timer.at <= until).sort((a, b) => a.at - b.at)[0];
      if (!next) break;
      d.timers.delete(next);
      d.clock = next.at;
      next.then();
      await settled();
    }
    d.clock = until;
  };
  d.kind = () => d.flow.view()?.stage.kind;
  d.asked = (what) => d.calls.filter((call) => call.startsWith(what));
  /** The dialog is drawn and in sight long enough, and pressed. */
  d.press = async (button) => {
    d.flow.drawn(d.flow.view().drawing);
    d.clock += IN_SIGHT;
    d.flow[button]({ at: d.clock, isRepeat: false });
    await settled();
  };
  d.answer = async (result) => (d.ejects.shift()(result), await settled());
  return d;
}

/** A dialog over a disk that `holders` hold. */
async function asking(holders, windows = new Map([[PHOTOS, 1]]), entry = {}) {
  const d = desktop();
  d.held.a = holders;
  await d.tell("windows", windows);
  await d.tell("disks", state([]));
  await d.tell("disks", state([ejected(5, entry)]));
  return d;
}

test("what the file held at the start is not said again, and a new busy end of one's own is", async () => {
  const d = desktop();
  d.held.a = [app(PHOTOS)];
  await d.tell("disks", state([ejected(5)]));
  assert.equal(d.flow.view(), undefined);
  await d.tell("disks", state([ejected(6)]));
  assert.equal(d.kind(), "asking");
});

test("an end of somebody else's, of a sign-out, or that is not busy opens nothing", async () => {
  for (const entry of [{ askedByOther: { text: "ann" } }, { askedBy: "signOut" }, { end: "failed" }]) {
    const d = await asking([app(PHOTOS)], undefined, entry);
    assert.equal(d.flow.view(), undefined, JSON.stringify(entry));
    assert.deepEqual(d.calls, [], JSON.stringify(entry));
  }
});

test("a press before the dialog was in sight half a second, or a held key, does nothing", async () => {
  const d = await asking([app(PHOTOS)]);
  d.flow.quitAndEject({ at: d.clock, isRepeat: false });
  d.flow.drawn(d.flow.view().drawing);
  d.flow.quitAndEject({ at: d.clock + IN_SIGHT - 1, isRepeat: false });
  d.flow.quitAndEject({ at: d.clock + IN_SIGHT, isRepeat: true });
  d.flow.quitAndEject(undefined);
  assert.deepEqual(d.asked("quit"), []);
  d.flow.quitAndEject({ at: d.clock + IN_SIGHT, isRepeat: false });
  assert.deepEqual(d.asked("quit"), [`quit [${PHOTOS}]`]);
});

test("Quit and Eject asks, waits for the windows to go, and ejects once", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.press("quitAndEject");
  assert.deepEqual(d.flow.view().stage, { kind: "waiting", appIds: [PHOTOS] });
  await d.pass(60_000);
  assert.deepEqual(d.asked("eject"), [], "not while it has a window");
  d.held.a = [];
  await d.tell("windows", new Map());
  assert.deepEqual(d.asked("eject"), ["eject a"]);
  assert.deepEqual(d.asked("quit"), [`quit [${PHOTOS}]`, "quit []"]);
  await d.answer({ kind: "done" });
  assert.equal(d.flow.view(), undefined);
});

test("an app with no window is stopped, and nothing is asked of the compositor for it", async () => {
  const d = await asking([app(PHOTOS)], new Map());
  await d.press("quitAndEject");
  assert.deepEqual(d.asked("stop"), [`stop ${PHOTOS}`]);
  assert.deepEqual(d.asked("quit"), []);
  d.held.a = [];
  await d.pass(LOOK_AGAIN);
  assert.deepEqual(d.asked("eject"), ["eject a"]);
});

test("an app that still holds the disk after its windows went is still open, with no eject", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.press("quitAndEject");
  await d.tell("windows", new Map());
  await d.pass(LET_GO + LOOK_AGAIN);
  assert.equal(d.kind(), "stillOpen");
  assert.deepEqual(d.asked("eject"), []);
});

test("Cancel takes the order back and ejects nothing, then or later", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.press("quitAndEject");
  d.flow.cancel();
  d.held.a = [];
  await d.tell("windows", new Map());
  await d.pass(60_000);
  assert.deepEqual(d.asked("eject"), []);
  assert.deepEqual(d.asked("quit"), [`quit [${PHOTOS}]`, "quit []"]);
  assert.equal(d.flow.view(), undefined);
});

test("holders that let go by themselves have the disk ejected, once", async () => {
  const d = await asking([app(PHOTOS)]);
  d.held.a = [];
  await d.pass(LOOK_AGAIN);
  assert.deepEqual(d.asked("eject"), ["eject a"]);
  await d.answer({ kind: "busy", heldBy: [] });
  d.held.a = [program("rsync")];
  await d.pass(LOOK_AGAIN);
  d.held.a = [];
  await d.pass(LOOK_AGAIN);
  assert.deepEqual(d.asked("eject"), ["eject a"], "no second one by itself");
});

test("a look that saw nothing, or not all of it, ejects nothing by itself", async () => {
  const unknown = await asking([]);
  await unknown.pass(3 * LOOK_AGAIN);
  assert.deepEqual(unknown.asked("eject"), []);
  const partly = await asking([app(PHOTOS)]);
  partly.held.a = [];
  partly.isNotWhole = true;
  await partly.pass(3 * LOOK_AGAIN);
  assert.deepEqual(partly.asked("eject"), []);
});

test("another person's hold keeps the eject back though one's own apps have let go", async () => {
  const d = await asking([app(PHOTOS)], undefined, { heldBy: [{ text: "ann" }] });
  d.held.a = [];
  await d.pass(3 * LOOK_AGAIN);
  assert.deepEqual(d.asked("eject"), []);
  assert.deepEqual(d.flow.view().item.heldBy, ["ann"]);
});

test("behind the lock nothing is looked at, and a wait for apps is over", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.tell("locked", true);
  const looks = d.asked("look").length;
  await d.pass(60_000);
  assert.equal(d.asked("look").length, looks);
  await d.tell("locked", false);
  assert.equal(d.asked("look").length, looks + 1);
  await d.press("quitAndEject");
  await d.tell("locked", true);
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.asked("quit"), [`quit [${PHOTOS}]`, "quit []"]);
});

test("the disk pulled out takes the dialog with it", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.tell("disks", state([ejected(5)], ["b"]));
  assert.equal(d.flow.view(), undefined);
  await d.pass(60_000);
  assert.deepEqual(d.asked("eject"), []);
});

test("one dialog at a time: a second disk's waits, and another eject of the same disk keeps the dialog", async () => {
  const d = await asking([app(PHOTOS)]);
  d.held.b = [program("ffmpeg")];
  await d.tell("disks", state([ejected(5), ejected(6, { attachment: "b" })]));
  await d.tell("disks", state([ejected(7), ejected(6, { attachment: "b" })]));
  assert.equal(d.flow.view().item.attachment, "a");
  d.flow.cancel();
  await settled();
  assert.equal(d.flow.view().item.attachment, "b");
});

test("an eject from elsewhere that ends well takes the dialog with it", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.tell("disks", state([ejected(6, { end: "done" })]));
  assert.equal(d.flow.view(), undefined);
});

test("an eject from elsewhere that ends well while the holders are still looked at opens nothing", async () => {
  const d = desktop();
  d.held.a = [app(PHOTOS)];
  await d.tell("disks", state([]));
  // Both are read before the look comes back.
  const first = d.tell("disks", state([ejected(5)]));
  const second = d.tell("disks", state([ejected(6, { end: "done" })]));
  await Promise.all([first, second]);
  assert.equal(d.flow.view(), undefined);
});

test("a look that fails after the windows went ends in still open, with no eject", async () => {
  const d = await asking([app(PHOTOS)]);
  await d.press("quitAndEject");
  d.fails = true;
  await d.tell("windows", new Map());
  await d.pass(LET_GO + LOOK_AGAIN);
  assert.equal(d.kind(), "stillOpen");
  assert.deepEqual(d.asked("eject"), []);
});

test("apps that do not fit in one order are not waited for", async () => {
  const other = "org.example.Film";
  const d = await asking([app(PHOTOS), app(other)], new Map([[PHOTOS, 1], [other, 1]]));
  d.fits = 1;
  await d.press("quitAndEject");
  assert.deepEqual(d.flow.view().stage, { kind: "waiting", appIds: [PHOTOS] });
  d.held.a = [app(other)];
  await d.tell("windows", new Map([[other, 1]]));
  assert.deepEqual(d.asked("eject"), ["eject a"]);
});
