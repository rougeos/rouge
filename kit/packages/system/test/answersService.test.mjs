// The answers service as Settings asks it (src/answersService.ts), over the socket of the package's
// stand-in (`startFakeAnswers`), and both held to the service's interface file. Run with Node's type
// stripping.
import { test } from "node:test";
import { spawn } from "node:child_process";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { answersAt } from "../src/answersService.ts";
import { callService } from "../src/serviceCall.ts";
import { fakeAnswers, startFakeAnswers } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const SERVICE = new URL("../../../../os/services/answers/", import.meta.url);
const TEXT = readFileSync(new URL("com.rougeos.Answers.varlink", SERVICE), "utf8");
const FILE = readInterface(TEXT);
/** The image's words, one a line after the header. */
const IMAGE_WORDS = readFileSync(new URL("words", SERVICE), "utf8").split("\n").slice(1).filter((line) => line && !line.startsWith("#"));

const MAPS = "org.gnome.Maps";
const ON = [{ word: "notifications", yes: true }];
const said = (state, mayAsk = false) => ({ id: MAPS, words: [{ word: "notifications", state, mayAsk }] });
/** The stand-in says this of every app until it is saved. */
const HOME = { word: "reached", state: "unanswered", mayAsk: true };
const stands = (state, mayAsk = false) => ({ id: MAPS, words: [...said(state, mayAsk).words, HOME] });

async function standIn(t, answers, onCall) {
  const fake = await startFakeAnswers(answers, onCall);
  t.after(() => fake.stop());
  return fake;
}

/** Throws unless `value` is what the interface file calls `type`. */
function conforms(value, type, at) {
  if (type.optional) return value === undefined ? undefined : conforms(value, type.optional, at);
  if (type.list) {
    assert.ok(Array.isArray(value), at);
    return value.forEach((item, i) => conforms(item, type.list, `${at}[${i}]`));
  }
  if (type.words) return assert.ok(type.words.includes(value), `${at}: ${value}`);
  if (type.fields) {
    assert.equal(typeof value, "object", at);
    assert.deepEqual(Object.keys(value).filter((name) => !(name in type.fields)), [], `${at}: a field that the file does not have`);
    return Object.entries(type.fields).forEach(([name, field]) => conforms(value[name], field, `${at}.${name}`));
  }
  if (type.name === "string") return assert.equal(typeof value, "string", at);
  if (type.name === "bool") return assert.equal(typeof value, "boolean", at);
  if (type.name === "int") return assert.ok(Number.isInteger(value), at);
  assert.ok(FILE.types[type.name], `${at}: no type ${type.name}`);
  return conforms(value, FILE.types[type.name], at);
}

test("our calls and the stand-in's answers are what the interface file says", async (t) => {
  assert.equal(FILE.name, "com.rougeos.Answers");
  const calls = [];
  const fake = await standIn(t, { [MAPS]: false }, (call, serve) => {
    calls.push([call.method, call.parameters]);
    serve();
  });
  await fake.service.read();
  await fake.service.read(MAPS);
  await fake.service.save(MAPS, ON, { revision: 41 });
  assert.deepEqual(calls, [
    ["Read", {}],
    ["Read", { app: MAPS }],
    ["Save", { app: MAPS, origin: "settings", answers: ON, revision: 41 }],
  ]);
  for (const [method, parameters] of [...calls]) {
    conforms(parameters, FILE.methods[method].parameters, method);
    // The same call again, to see the answer as it goes over the socket.
    const raw = { service: { interface: FILE.name, socket: { path: fake.path } }, method, read: (answer) => answer };
    const again = method === "Save" ? { ...parameters, revision: 42 } : parameters;
    const result = await callService(raw, again);
    assert.equal(result.kind, "done");
    conforms(result.value, FILE.methods[method].answer, `${method}'s answer`);
  }
});

test("read: every state, every app or one, and an app nobody answered for", async (t) => {
  const fake = await standIn(t, { [MAPS]: false, "org.gnome.Calendar": true });
  assert.deepEqual(await fake.service.read(), {
    kind: "read", revision: 41,
    apps: [{ id: "org.gnome.Calendar", words: [{ word: "notifications", state: "yes", mayAsk: false }, HOME] }, stands("no")],
  });
  assert.deepEqual(await fake.service.read("org.example.New"), {
    kind: "read", revision: 41, apps: [{ id: "org.example.New", words: [{ word: "notifications", state: "unanswered", mayAsk: true }, HOME] }],
  });
  assert.deepEqual(FILE.types.State.words, ["yes", "no", "unanswered"]);
});

test("every word of the image's list is read, but the one for files", async (t) => {
  // The interface file names each word where it says what a word is. A new one turns this red.
  const named = TEXT.slice(TEXT.indexOf("# One of the image's words."), TEXT.indexOf("word: string,"));
  assert.deepEqual(IMAGE_WORDS.filter((word) => !new RegExp(`\\b${word}\\b`).test(named)), []);
  const words = IMAGE_WORDS.map((word) => ({ word, state: "unanswered", may_ask: true }));
  const fake = await standIn(t, {}, (call) => call.answer({ apps: [{ id: MAPS, words }], revision: 41 }));
  const read = await fake.service.read(MAPS);
  assert.deepEqual(read.apps[0].words.map((w) => w.word), IMAGE_WORDS.filter((word) => word !== "files"));
});

test("devices at home: unanswered for an app that never asked, and a first answer is kept", async (t) => {
  const fake = await standIn(t);
  const reached = async () => (await fake.service.read(MAPS)).apps[0].words.find((w) => w.word === "reached");
  assert.deepEqual(await reached(), { word: "reached", state: "unanswered", mayAsk: true });
  const { revision } = await fake.service.read(MAPS);
  const saved = await fake.service.save(MAPS, [{ word: "reached", yes: true }], { revision });
  assert.equal(saved.kind, "kept");
  assert.deepEqual(await reached(), { word: "reached", state: "yes", mayAsk: false });
  await fake.service.save(MAPS, [{ word: "reached", yes: false }], { revision: saved.revision });
  assert.deepEqual(await reached(), { word: "reached", state: "no", mayAsk: false });
  fake.forget(MAPS);
  assert.deepEqual(await reached(), { word: "reached", state: "unanswered", mayAsk: true });
});

test("the word for confirming that it is you is kept and read back", async (t) => {
  const fake = await standIn(t);
  const before = await fake.service.read(MAPS);
  await fake.service.save(MAPS, [{ word: "reauthentication", yes: true }], { revision: before.revision });
  const after = await fake.service.read(MAPS);
  assert.deepEqual(after.apps[0].words.find((w) => w.word === "reauthentication"), { word: "reauthentication", state: "yes", mayAsk: false });
});

test("the microphone: a saved no stands beside the other answers, and one change leaves them", async (t) => {
  const fake = await standIn(t, { [MAPS]: true });
  const words = async () => (await fake.service.read(MAPS)).apps[0].words;
  const notifications = { word: "notifications", state: "yes", mayAsk: false };
  // Nobody has answered it, or the service is one from before the word: it is not there, which is no yes.
  assert.deepEqual(await words(), [notifications, HOME]);
  const saved = await fake.service.save(MAPS, [{ word: "microphone", yes: false }], { revision: 41 });
  assert.equal(saved.kind, "kept");
  assert.deepEqual(await words(), [notifications, { word: "microphone", state: "no", mayAsk: false }, HOME]);
  assert.deepEqual(await fake.service.save(MAPS, [{ word: "microphone", yes: true }], { revision: 41 }), { kind: "refused", reason: "changed" });
  await fake.service.save(MAPS, [{ word: "microphone", yes: true }], { revision: saved.revision });
  assert.deepEqual(await words(), [notifications, { word: "microphone", state: "yes", mayAsk: false }, HOME]);
  fake.forget(MAPS);
  assert.deepEqual((await fake.service.read()).apps, []);
});

test("read: a word, a state or a field of a later service is left out, and is no error", async (t) => {
  const fake = await standIn(t, {}, (call) => call.answer({
    apps: [{ id: MAPS, later: 1, words: [
      { word: "camera", state: "yes", may_ask: false },
      { word: "camera", state: "no", may_ask: false },
      { word: "notifications", state: "no", may_ask: true, later: {} },
    ] }, { id: "org.example.Later", words: [{ word: "notifications", state: "sometimes", may_ask: false }] }],
    revision: 7, later: true,
  }));
  assert.deepEqual(await fake.service.read(), { kind: "read", revision: 7, apps: [said("no", true), { id: "org.example.Later", words: [] }] });
});

test("a word or an app said twice is no answer", async (t) => {
  let apps;
  const fake = await standIn(t, {}, (call) => call.answer({ apps, app: apps[0], revision: 42 }));
  const word = (state) => ({ word: "notifications", state, may_ask: false });
  for (const second of ["no", "sometimes"]) {
    apps = [{ id: MAPS, words: [word("yes"), word(second)] }];
    assert.deepEqual(await fake.service.read(MAPS), { kind: "notRead", reason: "unreadable" }, second);
    assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), fakeAnswers.notKnown, second);
  }
  apps = [{ id: MAPS, words: [word("yes")] }, { id: MAPS, words: [word("no")] }];
  assert.deepEqual(await fake.service.read(), { kind: "notRead", reason: "unreadable" });
});

test("save: kept, and the answer shows what is kept", async (t) => {
  const fake = await standIn(t);
  const { revision } = await fake.service.read(MAPS);
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision }), { kind: "kept", app: stands("yes"), revision: 42 });
  assert.deepEqual(await fake.service.read(), { kind: "read", revision: 42, apps: [stands("yes")] });
});

test("save: an app removed meanwhile is changed, and nothing is kept", async (t) => {
  const fake = await standIn(t, { [MAPS]: false });
  const { revision } = await fake.service.read(MAPS);
  fake.forget(MAPS);
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision }), fakeAnswers.changed);
  assert.deepEqual((await fake.service.read()).apps, []);
});

test("every error of the interface file, and one that is not in it", async (t) => {
  // What a save and a read make of each. A new one in the file turns this red.
  const refused = (reason) => ({ kind: "refused", reason });
  const saves = {
    NotAllowed: refused("notAllowed"), BadRequest: refused("badRequest"), UnknownWord: refused("unknownWord"),
    AlreadyAsked: refused("other"), Changed: refused("changed"), Full: refused("full"), Failed: { kind: "notKnown" },
  };
  assert.deepEqual(Object.keys(saves), FILE.errors);
  let error;
  const fake = await standIn(t, {}, (call) => (error.includes(".") ? call.write(JSON.stringify({ error }) + "\0") : call.fail(error)));
  for (const name of [...FILE.errors, "SomethingNew", "org.varlink.service.MethodNotFound"]) {
    error = name;
    assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), saves[name] ?? refused("other"), name);
    assert.deepEqual(await fake.service.read(), { kind: "notRead", reason: name.slice(name.lastIndexOf(".") + 1) }, name);
  }
});

test("the stand-in: a switch in Settings without a revision is a bad request, as the file says", async (t) => {
  const fake = await standIn(t);
  const save = { service: { interface: FILE.name, socket: { path: fake.path } }, method: "Save", read: (answer) => answer };
  const result = await callService(save, { app: MAPS, origin: "settings", answers: ON });
  assert.equal(result.error, `${FILE.name}.BadRequest`);
});

test("no service at all: never a no", async (t) => {
  const fake = await standIn(t);
  const { service } = answersAt(`${fake.path}-that-is-not-there`, `${fake.folder}-that-is-not-there`);
  assert.deepEqual(await service.read(), fakeAnswers.noService);
  assert.deepEqual(await service.save(MAPS, ON, { revision: 41 }), { kind: "refused", reason: "noService" });
});

test("a call that did not go out keeps nothing; one stopped after it did is not known", async (t) => {
  let arrived = () => {};
  const fake = await standIn(t, {}, () => arrived());
  const gone = AbortSignal.abort();
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41, signal: gone }), { kind: "refused", reason: "notSent" });
  assert.deepEqual(await fake.service.read(MAPS, { signal: gone }), { kind: "notRead", reason: "stopped" });
  assert.deepEqual(fake.calls, []);
  const over = new AbortController();
  arrived = () => over.abort();
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41, signal: over.signal }), fakeAnswers.notKnown);
});

const ANSWER = JSON.stringify({ parameters: { app: { id: MAPS, words: [{ word: "notifications", state: "yes", may_ask: false }] }, revision: 42 } });

test("a connection closed before the answer or in it is no answer; one closed after it changes nothing", async (t) => {
  let cut;
  const fake = await standIn(t, {}, (call) => {
    call.write(cut);
    call.close();
  });
  for (cut of ["", ANSWER.slice(0, 40), ANSWER]) {
    assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), fakeAnswers.notKnown, `${cut.length} bytes`);
    assert.deepEqual(await fake.service.read(), { kind: "notRead", reason: "closed" });
  }
  cut = `${ANSWER}\0`;
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), { kind: "kept", app: said("yes"), revision: 42 });
  assert.deepEqual(fake.calls.filter((method) => method === "Save").length, 4, "none was sent again");
});

test("a service that says nothing: not known, after ten seconds", async (t) => {
  let arrived;
  const fake = await standIn(t, {}, () => arrived());
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const ask = async (call) => {
    const came = new Promise((resolve) => (arrived = resolve));
    const result = call();
    await came;
    t.mock.timers.tick(10_000);
    return result;
  };
  assert.deepEqual(await ask(() => fake.service.save(MAPS, ON, { revision: 41 })), fakeAnswers.notKnown);
  assert.deepEqual(await ask(() => fake.service.read()), { kind: "notRead", reason: "timeout" });
  assert.deepEqual(fake.calls, ["Save", "Read"]);
});

test("an answer in pieces, and one of 1 MiB", async (t) => {
  let answer, pieces;
  const fake = await standIn(t, {}, async (call) => {
    const bytes = Buffer.from(`${answer}\0`);
    const size = Math.ceil(bytes.length / pieces);
    for (let at = 0; at < bytes.length; at += size) {
      call.write(bytes.subarray(at, at + size));
      await new Promise((resolve) => setTimeout(resolve, 2));
    }
  });
  [answer, pieces] = [ANSWER, 9];
  assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), { kind: "kept", app: said("yes"), revision: 42 });

  // Spaces make it 1 MiB exactly, without its zero byte.
  const list = JSON.stringify({ parameters: { apps: [], revision: 42 } });
  [answer, pieces] = [list + " ".repeat((1 << 20) - list.length), 20];
  assert.deepEqual(await fake.service.read(), { kind: "read", apps: [], revision: 42 });
  answer += " ";
  assert.deepEqual(await fake.service.read(), { kind: "notRead", reason: "tooLarge" });
});

test("a revision is a whole number up to 2^53 - 1, or the answer is not taken", async (t) => {
  let revision;
  const fake = await standIn(t, {}, (call) => {
    const app = { id: MAPS, words: [] };
    call.write(`{"parameters":{"apps":[],"app":${JSON.stringify(app)},"revision":${revision}}}\0`);
  });
  revision = "9007199254740991";
  assert.equal((await fake.service.read()).revision, Number.MAX_SAFE_INTEGER);
  assert.equal((await fake.service.save(MAPS, ON, { revision: 41 })).revision, Number.MAX_SAFE_INTEGER);
  for (revision of ["9007199254740992", "9007199254740993", "-1", "1.5", '"41"', "null"]) {
    assert.deepEqual(await fake.service.read(), { kind: "notRead", reason: "unreadable" }, revision);
    assert.deepEqual(await fake.service.save(MAPS, ON, { revision: 41 }), fakeAnswers.notKnown, revision);
  }
});

// The trial that runs against the real program on a built system (answersTrial.mjs), here against
// the stand-in. `ANSWERS_TRIAL` names the file bundled from it, which is what goes to the system.
const TRIAL = process.env.ANSWERS_TRIAL ?? fileURLToPath(new URL("answersTrial.mjs", import.meta.url));
/** Runs a half of it, and does to the stand-in what it asks to have done to the service. */
async function trial(fake, mode) {
  const run = spawn(process.execPath, [TRIAL, mode, "--at", fake.path, "--folder", fake.folder], { stdio: ["pipe", "pipe", "inherit"] });
  run.stdin.on("error", () => {});
  const status = new Promise((resolve) => run.on("close", resolve));
  let said = "";
  for await (const line of createInterface({ input: run.stdout })) {
    said += `${line}\n`;
    if (line === "RESTART") fake.restart();
    if (line === "RESTART" || line === "STOP") run.stdin.write("done\n");
  }
  assert.equal(await status, 0, said);
  assert.match(said, /^PASS: 0 failed$/m);
  return said;
}

test("the trial passes against the stand-in, in a session and outside one, and takes its answers away", async (t) => {
  const fake = await standIn(t);
  assert.match(await trial(fake, "--person"), /^PASS follows: the service started again/m);
  assert.deepEqual((await fake.service.read()).apps, []);
  const refusing = await standIn(t, {}, (call) => call.fail("NotAllowed"));
  await trial(refusing, "--outside");
});
