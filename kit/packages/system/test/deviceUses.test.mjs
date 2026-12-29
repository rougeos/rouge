// Who records (src/deviceUses.ts): the answer read within its bounds, "not known" kept apart from
// nobody, and the stand-in. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readInterface } from "./interfaceFile.mjs";
import { deviceUsesAt } from "../src/deviceUses.ts";
import { startFakePermissions, startFakeService } from "../src/testing.ts";

const USE = { word: "microphone", state: "open", app: "org.example.Notes", name: "", since: 5231 };

async function until(isSo, what = "it") {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

/** What a source says, in order: a list, or a word for what there is in its place. */
function following(t, source) {
  const seen = [];
  t.after(source.observe((uses) => seen.push(uses), () => seen.push("noService"), () => seen.push("unknown")));
  return seen;
}

/** A service that answers `Uses` with `parameters` and keeps the call open. */
async function serving(t, parameters) {
  const service = await startFakeService({ interface: "com.rougeos.Permissions", socket: { path: "" } }, (call) => {
    assert.equal(call.method, "Uses");
    assert.ok(call.isFollowed);
    call.progress(parameters);
  });
  t.after(service.stop);
  return deviceUsesAt({ path: `${service.folder}/service` });
}

const first = async (t, parameters) => {
  const seen = following(t, await serving(t, parameters));
  await until(() => seen.length > 0, "an answer");
  return seen[0];
};

test("a list is read, a name cleaned and kept for one without an app", async (t) => {
  assert.deepEqual(await first(t, { uses: [] }), []);
  const uses = await first(t, {
    uses: [
      { ...USE, later: "a field to come" },
      { word: "camera", state: "waiting", name: "a\u202Eb\nc", since: 1 },
      { word: "microphone", state: "refused", name: "", since: 0 },
      { ...USE, name: "Not its own", since: 2 },
      { ...USE, state: "paused" },
    ],
  });
  assert.equal(uses.length, 4);
  assert.deepEqual([uses[0].word, uses[0].state, uses[0].app, uses[0].name, uses[0].since], ["microphone", "open", "org.example.Notes", undefined, 5231]);
  assert.deepEqual([uses[1].word, uses[1].app, uses[1].name.text], ["camera", undefined, "ab c"]);
  assert.equal(uses[2].name, undefined);
  // With an app, the program's own word of itself is not passed on.
  assert.equal(uses[3].name, undefined);
});

test("an answer past a bound, or of another shape, is not known and never nobody", async (t) => {
  const bad = [
    { uses: Array.from({ length: 65 }, () => USE) },
    { uses: [{ ...USE, app: undefined, name: "n".repeat(129) }] },
    { uses: [{ ...USE, app: "a".repeat(256) }] },
    { uses: [{ ...USE, word: "w".repeat(129) }] },
    { uses: [{ ...USE, since: -1 }] },
    { uses: [{ ...USE, name: undefined }] },
    { uses: {} },
    {},
  ];
  for (const parameters of bad) assert.equal(await first(t, parameters), "unknown", JSON.stringify(parameters).slice(0, 80));
  // At each bound it is read.
  const most = await first(t, { uses: Array.from({ length: 64 }, () => ({ word: "w".repeat(128), state: "open", name: "é".repeat(128), since: 1 })) });
  assert.equal(most.length, 64);
  const long = await first(t, { uses: [{ ...USE, app: "a".repeat(255) }] });
  assert.equal(long[0].app.length, 255);
});

test("no such method, or no socket, is noService", async (t) => {
  const service = await startFakeService({ interface: "com.rougeos.Permissions", socket: { path: "" } }, (call) => call.write('{"error":"org.varlink.service.MethodNotFound"}\0'));
  t.after(service.stop);
  const older = following(t, deviceUsesAt({ path: `${service.folder}/service` }));
  await until(() => older.length > 0);
  assert.deepEqual(older, ["noService"]);
  const none = following(t, deviceUsesAt({ path: `${service.folder}/none` }));
  await until(() => none.length > 0);
  assert.deepEqual(none, ["noService"]);
});

test("the stand-in: nobody, somebody, not known, and known again", async (t) => {
  const fake = await startFakePermissions();
  t.after(fake.stop);
  const seen = following(t, fake.uses);
  await until(() => seen.length === 1, "the first list");
  assert.deepEqual(seen[0], []);
  fake.record([USE]);
  await until(() => seen.length === 2, "the use");
  assert.equal(seen[1][0].app, "org.example.Notes");
  fake.record(undefined);
  await until(() => seen.at(-1) === "unknown", "not known");
  // A call anew, about a second later, ends before an answer: still not known, and not nobody.
  await until(() => fake.calls.filter((method) => method === "Uses").length === 2, "the call anew");
  assert.ok(seen.slice(2).every((one) => one === "unknown"), JSON.stringify(seen));
  fake.record([]);
  await until(() => Array.isArray(seen.at(-1)), "known again");
  assert.deepEqual(seen.at(-1), []);
});

// The base brings `Uses` with its own change: until it is here, there is nothing to hold the reader to.
test("the reader's names are the interface file's", () => {
  const file = readInterface(readFileSync(new URL("../../../../os/services/permissions/com.rougeos.Permissions.varlink", import.meta.url), "utf8"));
  if (!file.methods.Uses) return;
  assert.deepEqual(Object.keys(file.methods.Uses.answer.fields), ["uses"]);
  assert.deepEqual(Object.keys(file.types.Use.fields), ["word", "state", "app", "name", "since"]);
  assert.deepEqual(file.types.Use.fields.state.words, ["open", "waiting", "refused"]);
});
