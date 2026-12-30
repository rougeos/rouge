// The question whether a web page's link may open an app (src/webLinkQuestions.ts): what the portal tells,
// by the example that the portal's own check holds itself to, and each call and its ends, against a
// stand-in.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readWebLinkTold, WEB_LINKS_SOCKET, webLinkQuestionsAt } from "../src/webLinkQuestions.ts";
import { startFakeService } from "../src/testing.ts";

const EXAMPLE = JSON.parse(readFileSync(new URL("../../../../desktop/portal/test/link-question.json", import.meta.url), "utf8"));
const INTERFACE = "com.rougeos.LinkQuestions";

async function until(isSo, what = "it") {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

test("what the portal tells is read", () => {
  const { question, check } = readWebLinkTold(EXAMPLE.parameters);
  assert.equal(check, undefined);
  assert.deepEqual(question, {
    number: "weblink-abc-1",
    browser: "org.example.Browser",
    scheme: "example",
    token: "press-token",
    apps: [
      { id: "org.example.Chat", name: "Chat", source: "flathub", canOpen: true },
      { id: "org.example.Other", name: undefined, source: "flathub", canOpen: false },
    ],
    isKept: true,
  });
  assert.deepEqual(readWebLinkTold({ question: null, check: 3 }), { question: undefined, check: 3 });
  assert.equal(readWebLinkTold({ question: { ...EXAMPLE.parameters.question, kept: false } }).question.isKept, false);
});

test("what is not a question is not read", () => {
  const { question } = EXAMPLE.parameters;
  for (const bad of [{ ...question, apps: [] }, { ...question, number: 1 }, { ...question, apps: [{ id: "a", source: "b" }] }]) {
    assert.throws(() => readWebLinkTold({ question: bad }));
  }
});

test("it follows, answers, closes and says how the screen is", async (context) => {
  const calls = [];
  const service = { interface: INTERFACE, socket: { perPerson: WEB_LINKS_SOCKET } };
  const fake = await startFakeService(service, (call) => {
    calls.push([call.method, call.parameters]);
    if (call.method === "Watch") return call.progress(EXAMPLE.parameters);
    if (call.parameters.number === "gone") return call.fail("Gone");
    if (call.parameters.number === "bad") return call.fail("BadRequest");
    call.answer({});
  });
  context.after(fake.stop);
  const links = webLinkQuestionsAt({ path: join(fake.folder, WEB_LINKS_SOCKET) });
  const told = [];
  const stop = links.watch((value) => told.push(value));
  context.after(stop);
  await until(() => told.length > 0, "the question");
  assert.equal(told[0].question.number, "weblink-abc-1");
  assert.deepEqual(await links.answer("n", "org.example.Chat", "token"), { kind: "done" });
  assert.deepEqual(await links.answer("n", "org.example.Chat", undefined), { kind: "done" });
  assert.deepEqual(await links.close("gone"), { kind: "gone" });
  assert.deepEqual(await links.close("bad"), { kind: "notDone", reason: "BadRequest" });
  assert.deepEqual(await links.screen(true, undefined), { kind: "done" });
  assert.deepEqual(await links.screen(false, 4), { kind: "done" });
  assert.deepEqual(calls.slice(1), [
    ["Answer", { number: "n", app: "org.example.Chat", token: "token" }],
    ["Answer", { number: "n", app: "org.example.Chat" }],
    ["Close", { number: "gone" }],
    ["Close", { number: "bad" }],
    ["Screen", { locked: true }],
    ["Screen", { locked: false, check: 4 }],
  ]);
});
