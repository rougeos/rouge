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
  const host = {
    terminalOpen: (_source, onNews) => ((tell = onNews), calls.push("open"), 1),
    terminalWrite: () => ++next,
    terminalReset: () => (calls.push("reset"), ++resets),
    terminalGoLive: () => calls.push("live"),
    terminalSetSize: () => {},
    terminalAnswered: (_id, ticket, took) => calls.push(`answered ${ticket} ${took}`),
    terminalAct: (_id, action) => calls.push(action),
    terminalClose: () => calls.push("close"),
  };
  return { host: () => host, calls, tell: news => tell({ reset: resets, ...news }) };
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

test("the view going settles every pending write, and a later one does nothing", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const detach = session.attach(listeners());
  const written = session.handle.write(bytes);
  detach();
  assert.equal(await isSettled(written), true);
  const before = native.calls.length;
  assert.equal(await isSettled(session.handle.write(bytes)), true);
  session.handle.reset();
  session.handle.goLive();
  assert.deepEqual(native.calls.slice(before), []);
});

test("the answer of a call that is out when the view goes is ignored", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  let answer;
  const detach = session.attach(listeners({ onInput: () => new Promise(resolve => (answer = resolve)) }));
  native.tell({ is: "input", ticket: 7, bytes });
  detach();
  answer("over");
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls, ["open", "close"]);
});

test("a call is answered with what the app said, and a failed one is over", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  session.attach(listeners({ onInput: async () => "full", onResize: async () => Promise.reject(new Error("gone")) }));
  native.tell({ is: "input", ticket: 3, bytes });
  native.tell({ is: "resize", ticket: 4, columns: 80, rows: 24 });
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls.slice(1).sort(), ["answered 3 full", "answered 4 over"]);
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
  assert.deepEqual(native.calls, ["open", "reset"]);
  native.tell({ is: "resize", ticket: 3, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "new" });
  assert.deepEqual(heard, [["resize", { columns: 80, rows: 24 }], ["copy", "new"]]);
});

test("nor what was said before the view went", () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const heard = [];
  const detach = session.attach(listeners({ onCopy: text => heard.push(text) }));
  detach();
  native.tell({ is: "copy", text: "old" });
  assert.deepEqual(heard, []);
});

test("what a menu asks reaches the view, and nothing does once it is gone", () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t");
  const detach = session.attach(listeners());
  session.handle.selectAll();
  session.handle.copy();
  detach();
  session.handle.paste();
  assert.deepEqual(native.calls, ["open", "selectAll", "copy", "close"]);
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
  assert.deepEqual(native.calls.slice(1), ["answered 5 over"]);
});
