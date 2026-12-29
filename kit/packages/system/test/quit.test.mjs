// `quit` (src/quit.ts): which starts go to the desktop for the copies an app names, and what each copy
// is answered, over faked copies and a stand-in for the native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { quit } from "../src/quit.ts";
import { apps } from "../src/sources.ts";
import { answerQuitCopies } from "../../react/src/quitCopies.ts";

test("each copy goes by its units that run, and has its own answer", async (t) => {
  const sent = [];
  let reply = (req, copies) => copies.forEach((_, at) => answerQuitCopies(req, "asked", at));
  globalThis.__kitHost = { request: (json) => {
    const { req, copies } = JSON.parse(json);
    sent.push(copies);
    queueMicrotask(() => reply(req, copies));
  } };
  t.after(() => delete globalThis.__kitHost);
  let running = [{ starts: ["a", "a-scope"] }, { starts: ["b-scope"] }, { starts: ["c"] }];
  const observe = apps.copies.observe;
  apps.copies.observe = (onValue) => (onValue({ copies: running }), () => {});
  t.after(() => { apps.copies.observe = observe; });

  // The second one's own unit has ended: only what runs is sent. The third is over.
  const chosen = [{ starts: ["a", "a-scope"] }, { starts: ["b", "b-scope"] }, { starts: ["over"] }];
  assert.deepEqual(await quit(chosen), ["asked", "asked", "gone"]);
  assert.deepEqual(sent, [[["a", "a-scope"], ["b-scope"]]]);

  assert.deepEqual(await quit([{ starts: ["over"] }]), ["gone"]);
  assert.equal(sent.length, 1, "nothing is asked for a copy that is over");

  // One ends while the desktop is asked: it has no window, and it is gone.
  reply = (req) => {
    running = [{ starts: ["c"] }];
    answerQuitCopies(req, "noWindow", 0);
    answerQuitCopies(req, "noWindow", 1);
  };
  assert.deepEqual(await quit([{ starts: ["a"] }, { starts: ["c"] }]), ["gone", "noWindow"]);

  reply = (req) => answerQuitCopies(req, "refused");
  assert.deepEqual(await quit([{ starts: ["c"] }]), ["refused"]);

  const kept = [];
  let last = 0;
  reply = (req) => answerQuitCopies((last = req), "asked", 0);
  const one = { starts: ["c"] };
  await quit([{ starts: ["over"] }, one], (copy) => kept.push(copy));
  answerQuitCopies(last, "kept", 0);
  assert.equal(kept[0], one, "kept names the copy it concerns");
});
