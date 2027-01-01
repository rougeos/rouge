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
    terminalPasteAnswered: (_id, ticket, isPasted) => calls.push(`paste ${ticket} ${isPasted}`),
    terminalClose: () => calls.push("close"),
  };
  return { host: () => host, calls, tell: news => ((latest = Math.max(latest, news.ticket ?? 0)), tell({ reset: resets, ...news })) };
}

/** A view's listeners. */
const listeners = over => () => ({ onResize: async () => "written", onInputRefused() {}, onCopy() {}, onOpenLink() {}, onConfirmPaste: async () => false, ...over });
/** A session with the hook mounted, with what the hook listens with. */
function mounted(native, over) {
  const session = makeTerminalSession(native.host, "t", () => ({ onInput: async () => "written", onTitleChange() {}, onBell() {}, ...over }));
  session.hold();
  return session;
}
const isSettled = promise => Promise.race([promise.then(() => true), new Promise(resolve => setTimeout(() => resolve(false), 20))]);
const bytes = new Uint8Array([1]);

test("a write waits until it is told taken", async () => {
  const native = standIn();
  const session = mounted(native);
  session.attach(listeners());
  const written = session.handle.write(bytes);
  assert.equal(await isSettled(written), false);
  native.tell({ is: "taken", ticket: 1 });
  assert.equal(await isSettled(written), true);
});

test("a reset settles every pending write", async () => {
  const native = standIn();
  const session = mounted(native);
  session.attach(listeners());
  const written = [session.handle.write(bytes), session.handle.write(bytes)];
  session.handle.reset();
  assert.equal(await isSettled(Promise.all(written)), true);
});

const turn = () => new Promise(resolve => setTimeout(resolve, 0));

test("the terminal stays when its view goes, and a write waits until it is taken", async () => {
  const native = standIn();
  const session = mounted(native);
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
  const session = makeTerminalSession(native.host, "t", () => ({}));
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
  const session = makeTerminalSession(native.host, "t", () => ({}));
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
  const session = makeTerminalSession(native.host, "t", () => ({}));
  const end = session.hold();
  end();
  await turn();
  session.attach(listeners());
  session.hold();
  assert.deepEqual(native.calls, ["open", "shown"]);
});

test("without a view, input, the title and the bell are the hook's to hear", async () => {
  const native = standIn();
  const heard = [];
  const hears = name => (...given) => (heard.push([name, ...given]), Promise.resolve("written"));
  const session = mounted(native, { onInput: hears("input"), onTitleChange: hears("title"), onBell: hears("bell") });
  session.handle.write(bytes);
  native.tell({ is: "input", ticket: 1, bytes });
  native.tell({ is: "title", text: "hidden" });
  native.tell({ is: "bell" });
  native.tell({ is: "copy", text: "no view" });
  await turn();
  assert.deepEqual(heard, [["input", bytes], ["title", "hidden"], ["bell"]]);
  assert.deepEqual(native.calls, ["open", "answered 1 written"]);
});

test("the answers of calls that are out when the view goes reach the native module, which keeps the input's", async () => {
  const native = standIn();
  const answers = [];
  const later = () => new Promise(resolve => answers.push(resolve));
  const session = mounted(native, { onInput: later });
  const detach = session.attach(listeners({ onResize: later }));
  native.tell({ is: "input", ticket: 7, bytes });
  native.tell({ is: "resize", ticket: 8, columns: 80, rows: 24 });
  detach();
  answers.forEach(answer => answer("written"));
  await turn();
  assert.deepEqual(native.calls, ["open", "shown", "hidden", "answered 7 written", "answered 8 written"]);
});

test("nothing is called before the hook is mounted or after it is gone, and the latest functions are", async () => {
  const native = standIn();
  const heard = [];
  let own = { onBell: () => heard.push("first") };
  const session = makeTerminalSession(native.host, "t", () => own);
  session.handle.write(bytes);
  native.tell({ is: "bell" });
  const end = session.hold();
  native.tell({ is: "bell" });
  own = { onBell: () => heard.push("second") };
  native.tell({ is: "bell" });
  end();
  native.tell({ is: "bell" });
  await turn();
  native.tell({ is: "bell" });
  assert.deepEqual(heard, ["first", "second"]);
});

test("a call is answered with what the app said, and a failed one is over", async () => {
  const native = standIn();
  const session = mounted(native, { onInput: async () => "full" });
  session.attach(listeners({ onResize: async () => Promise.reject(new Error("gone")) }));
  native.tell({ is: "input", ticket: 3, bytes });
  native.tell({ is: "resize", ticket: 4, columns: 80, rows: 24 });
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls.slice(2).sort(), ["answered 3 full", "answered 4 over"]);
});

test("what was said before a reset and arrives after it is heard by nobody", async () => {
  const native = standIn();
  const heard = [];
  const hears = name => async (...given) => (heard.push([name, ...given]), "written");
  const session = mounted(native, { onInput: hears("input"), onTitleChange: hears("title"), onBell: hears("bell") });
  session.attach(listeners({ onResize: hears("resize"), onCopy: hears("copy") }));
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

test("nor what was said to a view that is gone, to the next one", () => {
  const native = standIn();
  const heard = [];
  const hears = name => (...given) => (heard.push([name, ...given]), Promise.resolve("written"));
  const session = mounted(native, { onInput: hears("input") });
  const all = () => listeners({ onResize: hears("resize"), onCopy: hears("copy"), onOpenLink: hears("link"), onInputRefused: hears("refused") });
  const detach = session.attach(all());
  native.tell({ is: "resize", ticket: 1, columns: 80, rows: 24 });
  heard.length = 0;
  detach();
  session.attach(all());
  // Said before the view went, delivered after the next one came; an answer is the hook's and goes.
  native.tell({ is: "resize", ticket: 1, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "old" });
  native.tell({ is: "link", text: "old" });
  native.tell({ is: "refused" });
  native.tell({ is: "input", ticket: 1, bytes });
  native.tell({ is: "left" });
  assert.deepEqual(heard, [["input", bytes]]);
  native.tell({ is: "resize", ticket: 2, columns: 80, rows: 24 });
  native.tell({ is: "copy", text: "new" });
  assert.deepEqual(heard.slice(1), [["resize", { columns: 80, rows: 24 }], ["copy", "new"]]);
});

test("a reset while a view goes does not leave the next one deaf", () => {
  const native = standIn();
  const session = mounted(native);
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
  const session = mounted(native);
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
  const session = mounted(native);
  session.attach(listeners({ onOpenLink: url => links.push(url) }));
  native.tell({ is: "link", text: "https://example.org/" });
  assert.deepEqual(links, ["https://example.org/"]);
});

test("a call that throws is over, and the next one still goes", async () => {
  const native = standIn();
  const throws = () => {
    throw new Error("not ready");
  };
  const session = mounted(native, { onInput: throws });
  session.attach(listeners());
  assert.doesNotThrow(() => native.tell({ is: "input", ticket: 5, bytes }));
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.deepEqual(native.calls.slice(2), ["answered 5 over"]);
});

test("the app is asked about a paste with the number of lines, and only its yes is a yes", async () => {
  const said = [
    [async () => true, true],
    [async () => false, false],
    [async () => "yes", false],
    [() => Promise.reject(new Error("closed")), false],
    [
      () => {
        throw new Error("not ready");
      },
      false,
    ],
  ];
  for (const [onConfirmPaste, isPasted] of said) {
    const native = standIn();
    const session = mounted(native);
    const asked = [];
    session.attach(listeners({ onConfirmPaste: paste => (asked.push(paste), onConfirmPaste()) }));
    native.tell({ is: "confirmPaste", ticket: 3, lines: 2 });
    await turn();
    assert.deepEqual(asked.map(paste => [paste.lines, paste.signal.aborted]), [[2, false]]);
    assert.deepEqual(native.calls.slice(2), [`paste 3 ${isPasted}`]);
  }
});

test("a paste asked of a view that is gone is a no, and the next one is not asked", async () => {
  const native = standIn();
  const session = mounted(native);
  const asked = [];
  const hears = () => listeners({ onConfirmPaste: async paste => (asked.push(paste), true) });
  const detach = session.attach(hears());
  detach();
  session.attach(hears());
  // Said before the view went, delivered after the next one came.
  native.tell({ is: "confirmPaste", ticket: 1, lines: 2 });
  await turn();
  assert.deepEqual(asked, []);
  assert.deepEqual(native.calls.slice(-1), ["paste 1 false"]);
});

test("a dropped paste aborts its signal, and an answer after that is for nobody", async () => {
  const ways = {
    reset: ({ session }) => session.handle.reset(),
    "the input is over": ({ native }) => native.tell({ is: "pasteDropped", ticket: 1 }),
    "the view goes": ({ detach }) => detach(),
    "the hook goes": ({ end }) => end(),
  };
  for (const [way, drop] of Object.entries(ways)) {
    const native = standIn();
    const session = makeTerminalSession(native.host, "t", () => ({}));
    const end = session.hold();
    let paste, answer;
    const detach = session.attach(listeners({ onConfirmPaste: given => ((paste = given), new Promise(resolve => (answer = resolve))) }));
    native.tell({ is: "confirmPaste", ticket: 1, lines: 2 });
    assert.equal(paste.signal.aborted, false, way);
    drop({ native, session, detach, end });
    await turn();
    assert.equal(paste.signal.aborted, true, way);
    answer(true);
    await turn();
    assert.deepEqual(native.calls.filter(call => call.startsWith("paste ")), [], way);
  }
});

test("an answered paste's signal does not abort", async () => {
  const native = standIn();
  const session = mounted(native);
  let paste;
  const detach = session.attach(listeners({ onConfirmPaste: async given => ((paste = given), true) }));
  native.tell({ is: "confirmPaste", ticket: 1, lines: 2 });
  await turn();
  session.handle.reset();
  native.tell({ is: "pasteDropped", ticket: 1 });
  detach();
  assert.equal(paste.signal.aborted, false);
  assert.deepEqual(native.calls.filter(call => call.startsWith("paste ")), ["paste 1 true"]);
});

test("a paste that was dropped before its question came is never asked about, and the next one is", async () => {
  const native = standIn();
  const session = mounted(native);
  const asked = [];
  session.attach(listeners({ onConfirmPaste: async paste => (asked.push(paste.lines), true) }));
  native.tell({ is: "pasteDropped", ticket: 1 });
  native.tell({ is: "confirmPaste", ticket: 1, lines: 2 });
  await turn();
  assert.deepEqual(asked, []);
  native.tell({ is: "confirmPaste", ticket: 2, lines: 3 });
  await turn();
  assert.deepEqual(asked, [3]);
  assert.deepEqual(native.calls.filter(call => call.startsWith("paste ")), ["paste 2 true"]);
});

const big = { columns: 100, rows: 30 };
/** Whether a promise has settled, and with what. */
function watch(promise) {
  const seen = {};
  void promise.then(value => Object.assign(seen, { isDone: true, value }), () => Object.assign(seen, { isDone: true, isRejected: true }));
  return seen;
}

test("the view's size is had at its first layout, then at once, and the latest after a change", async () => {
  const native = standIn();
  const session = mounted(native);
  const first = watch(session.handle.measured());
  session.attach(listeners());
  await turn();
  assert.deepEqual(first, {});
  native.tell({ is: "measured", ...big });
  await turn();
  assert.deepEqual(first, { isDone: true, value: big });
  assert.deepEqual(await session.handle.measured(), big);
  native.tell({ is: "measured", columns: 101, rows: 30 });
  assert.deepEqual(await session.handle.measured(), { columns: 101, rows: 30 });
  // It asked the native module for nothing but what the view did.
  assert.deepEqual(native.calls, ["open", "shown"]);
});

test("the wait for a size ends without one when its signal aborts or the hook goes", async () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t", () => ({}));
  const end = session.hold();
  const closed = new AbortController();
  const aborted = watch(session.handle.measured(closed.signal));
  const kept = watch(session.handle.measured());
  closed.abort();
  await turn();
  assert.deepEqual(aborted, { isDone: true, value: undefined });
  assert.deepEqual(kept, {});
  end();
  await turn();
  assert.deepEqual(kept, { isDone: true, value: undefined });
  assert.equal(await session.handle.measured(), undefined);
  // Nothing was opened for any of it.
  assert.deepEqual(native.calls, []);
  // Back, as a part that React hid and shows again: it waits anew.
  session.hold();
  const again = watch(session.handle.measured());
  await turn();
  assert.deepEqual(again, {});
});

test("an aborted signal gets no size, also when there is one", async () => {
  const native = standIn();
  const session = mounted(native);
  session.attach(listeners());
  native.tell({ is: "measured", ...big });
  assert.equal(await session.handle.measured(AbortSignal.abort()), undefined);
});

test("a reset and a view that goes before its layout leave the wait, and the next view ends it", async () => {
  const native = standIn();
  const session = mounted(native);
  const size = watch(session.handle.measured());
  const detach = session.attach(listeners());
  detach();
  session.handle.reset();
  await turn();
  assert.deepEqual(size, {});
  session.attach(listeners());
  // Told before the reset: the view's size holds for any session.
  native.tell({ is: "measured", reset: 0, ...big });
  await turn();
  assert.deepEqual(size, { isDone: true, value: big });
});

test("whether something is selected is told as it changes, and a reset and the end take it away", () => {
  const native = standIn();
  const session = makeTerminalSession(native.host, "t", () => ({}));
  const end = session.hold();
  session.handle.goLive();
  const heard = [];
  const stop = session.handle.onSelectionChange(() => heard.push(session.handle.hasSelection()));
  assert.equal(session.handle.hasSelection(), false);
  // Told twice, one change.
  native.tell({ is: "selection", isSelected: true });
  native.tell({ is: "selection", isSelected: true });
  native.tell({ is: "selection", isSelected: false });
  native.tell({ is: "selection", isSelected: true });
  session.handle.reset();
  // One of before the reset, which arrives after it.
  native.tell({ is: "selection", isSelected: true, reset: 0 });
  assert.deepEqual(heard, [true, false, true, false]);
  native.tell({ is: "selection", isSelected: true });
  stop();
  native.tell({ is: "selection", isSelected: false });
  assert.deepEqual(heard, [true, false, true, false, true]);
  native.tell({ is: "selection", isSelected: true });
  end();
  return turn().then(() => assert.equal(session.handle.hasSelection(), false));
});
