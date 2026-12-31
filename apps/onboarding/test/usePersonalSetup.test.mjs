import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement } from "react";
import { startFakeAccounts } from "@rouge-kit/system/testing";
import { current, ids, render, send, usePersonalSetup, Window } from "./setupHost.mjs";

const row = {
  account: "self", revision: 7, name: "test", own: true, signed_in: true, administrator: false,
  personal_setup: "due", may: ["change"], events: [], event_counts: [],
};
const list = own => ({ version: 1, complete: true, accounts: [own] });

async function until(ready, what) {
  const end = performance.now() + 4000;
  while (!(await ready())) {
    assert.ok(performance.now() < end, what);
    await act(async () => sleep(5));
  }
}

async function open(t, { onCall, holdMissing } = {}) {
  const edits = [];
  const fake = await startFakeAccounts(list(row), (call, serve) => {
    edits.push(call.parameters);
    if (onCall) onCall(call, serve);
    else void serve();
  });
  const page = {
    edits,
    accounts: fake.accounts,
    draw: areChoicesSaved => render(createElement(Read, { areChoicesSaved })),
    press: early => send({ t: "press", id: ids.get("finish"), early }),
    replace: async own => {
      await act(async () => fake.setList(own && list(own)));
      if (own) {
        await until(() => page.own?.id === own.account && page.own.revision === own.revision,
          `rendered ${own.account} at revision ${own.revision}`);
      }
    },
  };
  if (holdMissing) {
    // Delay only the watch notification. A press still reads the real, now missing file.
    const source = fake.accounts.list;
    page.accounts = { ...fake.accounts, list: {
      ...source,
      observe: (value, absent, unknown) => source.observe(value, absent, () => { page.reportMissing = unknown; }),
    } };
  }
  function Read({ areChoicesSaved }) {
    page.view = usePersonalSetup(page.accounts, fake.service, areChoicesSaved);
    page.own = current(page.accounts.list).value?.own;
    return createElement(Window, { title: "Test", onClose() {} },
      createElement("view", { testID: "finish", onPress: page.view.finish }));
  }
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await act(async () => page.draw(false));
  await until(() => page.view.isDue === true, "first account reading");
  // A newly created folder can still be arriving at the file watcher on macOS.
  // Wait for a fresh reading to work before exercising a single press.
  if (process.platform === "darwin") await act(async () => sleep(300));
  await until(async () => (await fake.accounts.read()).kind === "value", "account watch ready");
  return page;
}

test("only a fresh press after saving finishes setup, even if the reply is lost", async t => {
  const page = await open(t, { onCall: (_, serve) => void serve({ isLost: true }) });
  assert.equal(page.view.finish, undefined);
  await act(async () => page.draw(true));
  await act(async () => { page.press("focus"); page.press("repeat"); });
  assert.equal(page.view.isFinishing, false);
  assert.deepEqual(page.edits, []);
  await act(async () => { page.press(); page.press(); });
  await until(() => page.view.isDue === false && !page.view.isFinishing, "completion through the list");
  assert.deepEqual(page.edits, [{ revision: 7, personal_setup: "" }]);
  assert.equal(page.view.finish, undefined);
  assert.equal(page.view.failure, undefined);
});

test("a missing account reading cannot end setup or authorize a write", async t => {
  const page = await open(t, { holdMissing: true });
  await act(async () => page.draw(true));
  await page.replace(undefined);
  assert.equal(page.view.isDue, true);
  await act(async () => page.press());
  await until(() => !page.view.isFinishing && page.view.failure === "unknown", "missing file at preflight");
  assert.deepEqual(page.edits, []);
  await until(() => page.reportMissing, "missing account notification");
  await act(async () => page.reportMissing());
  await until(() => page.view.isDue === undefined, "missing account on screen");
  assert.equal(page.view.finish, undefined);
  for (const next of [{ account: "other", revision: 8 }, { revision: 7 }, { signed_in: false, revision: 9 }]) {
    await page.replace({ ...row, personal_setup: undefined, ...next });
    assert.equal(page.view.isDue, undefined);
    assert.equal(page.view.finish, undefined);
  }
  await page.replace({ ...row, revision: 8 });
  await until(() => page.view.isDue === true, "setup still due at revision 8");
  assert.deepEqual(page.edits, []);
  await page.replace({ ...row, revision: 9, personal_setup: undefined });
  await until(() => page.view.isDue === false, "setup finished at revision 9");
  assert.deepEqual(page.edits, []);
});

test("a refused change leaves setup open until another deliberate press", async t => {
  const page = await open(t, { onCall: call => call.fail("Refused", { reason: "not_allowed" }) });
  await act(async () => page.draw(true));
  await act(async () => page.press());
  await until(() => !page.view.isFinishing, "refusal");
  assert.equal(page.view.isDue, true);
  assert.equal(page.view.failure, "refused");
  await page.replace({ ...row, revision: 8 });
  assert.equal(page.edits.length, 1);
  await act(async () => page.press());
  await until(() => !page.view.isFinishing, "second refusal");
  assert.deepEqual(page.edits.map(edit => edit.revision), [7, 8]);
});

test("losing confirmed choices or closing the program cancels an outstanding preflight", async t => {
  const page = await open(t);
  const accounts = page.accounts;
  for (const leave of [() => page.draw(false), () => render(null)]) {
    const read = Promise.withResolvers();
    const before = await accounts.read();
    assert.equal(before.kind, "value");
    page.accounts = { ...accounts, read: () => read.promise };
    await act(async () => page.draw(true));
    await act(async () => page.press());
    assert.equal(page.view.isFinishing, true);
    await act(async () => leave());
    await act(async () => read.resolve(before));
    assert.deepEqual(page.edits, []);
  }
});
