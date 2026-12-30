// What a terminal's handle promises an app: every write settles, and nothing is answered to a call
// that a reset or the view's going has taken back.
import assert from "node:assert/strict";
import { test } from "node:test";
import { makeTerminalSession } from "../src/terminal-session.ts";

/** The native module, taking nothing by itself. */
function standIn() {
  const calls = [];
  let tell;
  let next = 0;
  let resets = 0;
  let latest = 0;
  const host = {
    terminalOpen: (_source, onNews) => ((tell = onNews), calls.push("open"), 1),
    // As the native module: no view until one is said, and `left` after all that was told.
    terminalShown: (_id, isShown) => (calls.push(isShown ? "shown" : "hidden"), latest),
    terminalWrite: () => ++next,
    terminalReset: () => (calls.push("reset"), ++resets),
    terminalGoLive: () => calls.push("live"),
    terminalSetSize: () => {},
    terminalAnswered: (_id, ticket, took) => calls.push(`answered ${ticket} ${took}`),
    terminalAct: (_id, action) => calls.push(action),
    terminalClose: () => calls.push("close"),
  };
  return { host: () => host, calls, tell: news => ((latest = Math.max(latest, news.ticket ?? 0)), tell({ reset: resets, ...news })) };
}

const listeners = over => () => ({ onInput: async () => "written", onResize: async () => "written", onInputRefused() {}, onTitleChange() {}, onBell() {}, onCopy() {}, onOpenLink() {}, ...over });
const isSettled = promise => Promise.race([promise.then(() => true), new Promise(resolve => setTimeout(() => resolve(false), 20))]);
const bytes = new Uint8Array([1]);

test("a write waits until it is told taken", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.attach(listeners());
  const written = session.handle.write(bytes);
  assert.equal(await isSettled(written), false);
  native.tell({ is: "taken", ticket: 1 });
  assert.equal(await isSettled(written), true);
});

test("a reset settles every pending write", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.attach(listeners());
  const written = [session.handle.write(bytes), session.handle.write(bytes)];
  session.handle.reset();
  assert.equal(await isSettled(Promise.all(written)), true);
});

const turn = () => new Promise(resolve => setTimeout(resolve, 0));

test("the terminal stays when its view goes, and a write waits until it is taken", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.hold();
  const detach = session.attach(listeners());
  const written = session.handle.write(bytes);
  detach();
  assert.equal(await isSettled(written), false);
  native.tell({ is: "taken", ticket: 1 });
  assert.equal(await isSettled(written), true);
  session.handle.write(bytes);
  session.handle.goLive();
  session.attach(listeners());
  assert.deepEqual(native.calls, ["open", "shown", "hidden", "live", "shown"]);
});

test("the hook going ends the terminal that no view ever showed, and nothing opens another", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const end = session.hold();
  const written = session.handle.write(bytes);
  end();
  assert.equal(await isSettled(written), true);
  assert.deepEqual(native.calls, ["open", "close"]);
  assert.equal(await isSettled(session.handle.write(bytes)), true);
  session.handle.reset();
  session.handle.goLive();
  session.attach(listeners());
  assert.deepEqual(native.calls, ["open", "close"]);
});

test("a hook that is back in the same turn keeps its terminal", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const end = session.hold();
  const detach = session.attach(listeners());
  // As React runs effects a second time: all cleanups, then all effects again.
  detach();
  end();
  session.attach(listeners());
  session.hold();
  await turn();
  assert.deepEqual(native.calls, ["open", "shown", "hidden", "shown"]);
});

test("a hook that is back later has a new terminal, which its view shows", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const end = session.hold();
  end();
  await turn();
  session.attach(listeners());
  session.hold();
  assert.deepEqual(native.calls, ["open", "shown"]);
});

test("the answer of a call that is out when the view goes is ignored", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  let answer;
  const detach = session.attach(listeners({ onInput: () => new Promise(resolve => (answer = resolve)) }));
  native.tell({ is: "input", ticket: 7, bytes });
  detach();
  session.attach(listeners());
  answer("over");
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls, ["open", "shown", "hidden", "shown"]);
});

test("a call is answered with what the app said, and a failed one is over", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.attach(listeners({ onInput: async () => "full", onResize: async () => Promise.reject(new Error("gone")) }));
  native.tell({ is: "input", ticket: 3, bytes });
  native.tell({ is: "resize", ticket: 4, columns: 80, rows: 24 });
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls.slice(2).sort(), ["answered 3 full", "answered 4 over"]);
});

test("what was said before a reset and arrives after it is heard by nobody", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const heard = [];
  const hears = name => async (...given) => (heard.push([name, ...given]), "written");
  session.attach(listeners({ onInput: hears("input"), onResize: hears("resize"), onCopy: hears("copy") }));
  // Made before the reset (number 0), delivered after it.
  const queued = [{ is: "input", ticket: 1, bytes, reset: 0 }, { is: "resize", ticket: 2, columns: 80, rows: 24, reset: 0 }, { is: "copy", text: "old", reset: 0 }];
  session.handle.reset();
  queued.forEach(native.tell);
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(heard, []);
  assert.deepEqual(native.calls, ["open", "shown", "reset"]);
  native.tell({ is: "resize", ticket: 3, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "new" });
  assert.deepEqual(heard, [["resize", { columns: 80, rows: 24 }], ["copy", "new"]]);
});

test("nor what was said to a view that is gone, to the next one; a title is kept for it", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const heard = [];
  const hears = name => (...given) => (heard.push([name, ...given]), Promise.resolve("written"));
  const all = () => listeners({ onInput: hears("input"), onResize: hears("resize"), onCopy: hears("copy"), onBell: hears("bell"), onTitleChange: hears("title") });
  const detach = session.attach(all());
  native.tell({ is: "input", ticket: 1, bytes: new Uint8Array() });
  heard.length = 0;
  detach();
  native.tell({ is: "title", text: "hidden" });
  session.attach(all());
  assert.deepEqual(heard, [["title", "hidden"]]);
  // Said before the view went, delivered after the next one came.
  native.tell({ is: "input", ticket: 1, bytes });
  native.tell({ is: "resize", ticket: 1, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "old" });
  native.tell({ is: "bell" });
  native.tell({ is: "left" });
  assert.deepEqual(heard, [["title", "hidden"]]);
  native.tell({ is: "resize", ticket: 2, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "new" });
  assert.deepEqual(heard.slice(1), [["resize", { columns: 80, rows: 24 }], ["copy", "new"]]);
});

test("a reset while a view goes does not leave the next one deaf", () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const heard = [];
  const detach = session.attach(listeners());
  detach();
  session.handle.reset();
  session.attach(listeners({ onCopy: text => heard.push(text) }));
  // Told before the reset.
  native.tell({ is: "left", reset: 0 });
  native.tell({ is: "copy", text: "new" });
  assert.deepEqual(heard, ["new"]);
});

test("a menu's action reaches the view, and nothing does without one", () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.handle.paste();
  const detach = session.attach(listeners());
  session.handle.selectAll();
  session.handle.copy();
  detach();
  session.handle.paste();
  assert.deepEqual(native.calls, ["open", "shown", "selectAll", "copy", "hidden"]);
});

test("a link goes to the app's listener", () => {
  const native = standIn();
  const links = [];
  const session = makeTerminalSession(native.host, "t");
  session.attach(listeners({ onOpenLink: url => links.push(url) }));
  native.tell({ is: "link", text: "https://example.org/" });
  assert.deepEqual(links, ["https://example.org/"]);
});

test("a call that throws is over, and the next one still goes", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const throws = () => {
    throw new Error("not ready");
  };
  session.attach(listeners({ onInput: throws }));
  assert.doesNotThrow(() => native.tell({ is: "input", ticket: 5, bytes }));
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls.slice(2), ["answered 5 over"]);
});
