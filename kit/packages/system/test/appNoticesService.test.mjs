// The apps' notices as the desktop's program fetches them (src/appNoticesService.ts), over the socket of
// the package's stand-in, and held to the answer that the program's own test makes
// (desktop/portal/test/taken.json). Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { takeAppNotices } from "../src/appNoticesService.ts";
import { startFakeService } from "../src/testing.ts";

const TAKEN = JSON.parse(readFileSync(new URL("../../../../desktop/portal/test/taken.json", import.meta.url), "utf8")).parameters;

/** Asks a stand-in that does `onCall`; the answer, and what it was asked. */
async function ask(onCall, stored) {
  const asked = [];
  const fake = await startFakeService({ interface: "com.rougeos.AppNotices", socket: { perPerson: "rouge-portal/notices" } }, call => {
    asked.push([call.method, call.parameters]);
    onCall(call);
  });
  const was = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  try {
    return { answer: await takeAppNotices(stored), asked };
  } finally {
    was === undefined ? delete process.env.XDG_RUNTIME_DIR : (process.env.XDG_RUNTIME_DIR = was);
    await fake.stop();
  }
}

test("the program's answer is read, and what was stored is said with the next call", async () => {
  const first = await ask(call => call.answer(TAKEN));
  assert.deepEqual(first.asked, [["Take", {}]]);
  assert.deepEqual(first.answer, {
    kind: "taken",
    entries: [
      { app: "org.example.Chat", id: "message-1", notice: { title: "Mia", body: "Lunch?\nAt noon", posted: 1_767_000_000_000, isTransient: true, isQuiet: false } },
      { app: "org.example.Mail", id: "inbox", notice: undefined },
    ],
    last: { run: "run", stored: 2 },
  });
  const next = await ask(call => call.answer(TAKEN), first.answer.last);
  assert.deepEqual(next.asked, [["Take", { run: "run", stored: 2 }]]);
});

test("what is no answer is none, whole", async () => {
  const [notice, back] = TAKEN.entries;
  const bad = [
    {}, { ...TAKEN, run: 7 }, { ...TAKEN, entries: [] }, { ...TAKEN, entries: {} }, { ...TAKEN, entries: [notice, { ...back, number: -1 }] },
    { ...TAKEN, entries: [notice, { number: 2, id: "inbox" }] }, { ...TAKEN, entries: [{ ...notice, notice: null }] },
    { ...TAKEN, entries: [{ ...notice, notice: { ...notice.notice, title: 7 } }] }, { ...TAKEN, entries: [{ ...notice, notice: { ...notice.notice, is_quiet: undefined } }] },
  ];
  for (const parameters of bad) {
    assert.deepEqual((await ask(call => call.answer(parameters))).answer, { kind: "notTaken", reason: "unreadable" }, JSON.stringify(parameters));
  }
});

test("a refusal, an end and nobody there are said with a word that has nothing of a notice", async () => {
  assert.deepEqual((await ask(call => call.fail("Busy"))).answer, { kind: "notTaken", reason: "com.rougeos.AppNotices.Busy" });
  assert.deepEqual((await ask(call => call.close())).answer, { kind: "notTaken", reason: "closed" });
  const was = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = "/nonexistent";
  assert.deepEqual(await takeAppNotices(), { kind: "notTaken", reason: "noService" });
  was === undefined ? delete process.env.XDG_RUNTIME_DIR : (process.env.XDG_RUNTIME_DIR = was);
});

test("it waits for as long as nothing comes", { timeout: 5000 }, async () => {
  // A time that a timer cannot wait is over at once.
  const { answer } = await ask(call => setTimeout(() => call.answer(TAKEN), 300));
  assert.equal(answer.kind, "taken");
});
