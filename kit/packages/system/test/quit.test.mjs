// `quit` (src/quit.ts): which starts go to the desktop for the copies an app names, and what each copy
// is answered, over faked copies and a stand-in for the native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";
import { quit } from "../src/quit.ts";
import { apps } from "../src/sources.ts";
import { answerQuitCopies } from "../../react/src/quitCopies.ts";

const sent = [];
let reply;
let running;
let isRead = true;
globalThis.__kitHost = { request: (json) => {
  const order = JSON.parse(json);
  sent.push(order);
  queueMicrotask(() => reply(order.req, order.copies));
} };
apps.copies.observe = (onValue) => {
  if (isRead) onValue({ copies: running });
  return () => {};
};
const allAsked = (req, copies) => copies.forEach((_, at) => answerQuitCopies(req, "asked", at));
const copy = (start, ...more) => ({ start, starts: [start, ...more] });

test("each copy goes by the units its launch has now, and has its own answer", async () => {
  sent.length = 0;
  reply = allAsked;
  // The second one's own unit has ended. The third is over.
  running = [copy("a", "a-scope"), { start: "b", starts: ["b-scope"] }, copy("c")];
  assert.deepEqual(await quit([copy("a", "a-scope"), copy("b", "b-scope"), copy("over")]), ["asked", "asked", "gone"]);
  assert.deepEqual(sent[0].copies, [["a", "a-scope"], ["b-scope"]]);
  assert.ok(sent[0].within > 0 && sent[0].within <= 3000);

  // Chosen before its sandbox's unit joined it, and one whose chosen unit is all that has ended.
  running = [copy("a", "a-scope"), { start: "b", starts: ["b-scope"] }];
  assert.deepEqual(await quit([copy("a"), copy("b")]), ["asked", "asked"]);
  assert.deepEqual(sent[1].copies, [["a", "a-scope"], ["b-scope"]]);

  // A later launch of the app has nothing in common.
  running = [copy("z")];
  assert.deepEqual(await quit([copy("a", "a-scope")]), ["gone"]);
  assert.equal(sent.length, 2, "nothing is asked for a copy that is over");
});

test("what would pass the most copies or units is refused, not cut", async () => {
  sent.length = 0;
  reply = allAsked;
  running = [...Array(66)].map((_, i) => copy(`n${i}`));
  const answers = await quit(running);
  assert.deepEqual([answers[63], answers[64], answers[65]], ["asked", "refused", "refused"]);

  running = [copy("big", ...[...Array(249)].map((_, i) => `u${i}`)), copy("more", "m1", "m2", "m3", "m4", "m5", "m6"), copy("small")];
  assert.deepEqual(await quit(running), ["asked", "refused", "asked"]);
  assert.equal(sent.at(-1).copies.flat().length, 251);
});

test("a copy that ended while the desktop was asked is gone", async () => {
  running = [copy("a"), copy("c")];
  reply = (req) => {
    running = [copy("c")];
    answerQuitCopies(req, "noWindow", 0);
    answerQuitCopies(req, "noWindow", 1);
  };
  assert.deepEqual(await quit([copy("a"), copy("c")]), ["gone", "noWindow"]);
});

test("an order that ends before every copy has its answer refuses the rest", async () => {
  running = [copy("a"), copy("c")];
  reply = (req) => {
    answerQuitCopies(req, "asked", 0);
    answerQuitCopies(req, "done");
  };
  assert.deepEqual(await quit([copy("a"), copy("c")]), ["asked", "refused"]);
  reply = (req) => answerQuitCopies(req, "refused");
  assert.deepEqual(await quit([copy("c")]), ["refused"]);
});

test("each order keeps its own onKept until its end, whatever another is told", async () => {
  running = [copy("a"), copy("c")];
  const reqs = [], kept = [];
  reply = (req, copies) => (reqs.push(req), allAsked(req, copies));
  const [a, c] = [copy("a"), copy("c")];
  await quit([a], (one) => kept.push(one));
  await quit([copy("over"), c], (one) => kept.push(one));
  reply = (req) => answerQuitCopies(req, "refused");
  await quit([a]);
  answerQuitCopies(reqs[0], "kept", 0);
  answerQuitCopies(reqs[1], "kept", 0);
  assert.deepEqual(kept, [a, c]);
  answerQuitCopies(reqs[0], "done");
  answerQuitCopies(reqs[0], "kept", 0);
  assert.equal(kept.length, 2, "nothing of an order that is over");
});

test("a copy that stays is told with whether it answers, each copy by itself", async () => {
  running = [copy("a"), copy("c")];
  let req;
  reply = (of, copies) => (req = of, allAsked(of, copies));
  const [a, c] = [copy("a"), copy("c")], said = [];
  await quit([a, c], (one, answering) => said.push([one, answering]));
  answerQuitCopies(req, "kept", 1, false);
  answerQuitCopies(req, "kept", 1, true);
  // An older desktop says nothing about it.
  answerQuitCopies(req, "kept", 0);
  assert.deepEqual(said, [[c, "notAnswering"], [c, "answering"], [a, "unknown"]]);
  answerQuitCopies(req, "done");
});

test("the call ends where the copies are never read", async () => {
  isRead = false;
  const from = Date.now();
  assert.deepEqual(await quit([copy("a")]), ["refused"]);
  const took = Date.now() - from;
  assert.ok(took >= 2900 && took < 4500, `${took} ms`);
  isRead = true;
  await sleep(0);
});
