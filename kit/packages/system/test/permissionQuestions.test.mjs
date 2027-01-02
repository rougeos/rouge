// The questions about what an app may do (src/permissionQuestions.ts): the examples beside this file,
// held to the service's interface file; the calls and each end of them; the question followed; and the
// stand-in. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { permissionQuestionsAt } from "../src/permissionQuestions.ts";
import { startFakePermissions, startFakeService } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const FILE = readInterface(readFileSync(new URL("../../../../os/services/permissions/com.rougeos.Permissions.varlink", import.meta.url), "utf8"));
const EXAMPLES = Object.fromEntries(readFileSync(new URL("permissions-examples.jsonl", import.meta.url), "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));
const INTERFACE = "com.rougeos.Permissions";
const QUESTIONS = ["watch-first", "watch-risk", "watch-update", "watch-alone"];

async function until(isSo, what = "it") {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

/** Fails at anything of `value` that `type` of the interface file does not have. */
function holds(value, type, path) {
  if (type.optional) return value === undefined || value === null ? undefined : holds(value, type.optional, path);
  if (type.list) {
    assert.ok(Array.isArray(value), path);
    return value.forEach((item, at) => holds(item, type.list, `${path}[${at}]`));
  }
  if (type.words) return assert.ok(type.words.includes(value), `${path}: ${value}`);
  if (type.fields) {
    for (const name of Object.keys(value)) assert.ok(name in type.fields, `${path}.${name} is not in the interface`);
    for (const [name, field] of Object.entries(type.fields)) holds(value[name], field, `${path}.${name}`);
    return;
  }
  if (FILE.types[type.name]) return holds(value, FILE.types[type.name], path);
  assert.equal(typeof value, { string: "string", bool: "boolean", int: "number" }[type.name], path);
}

test("the examples are the interface file's", () => {
  assert.equal(FILE.name, INTERFACE);
  for (const [name, { request, answer }] of Object.entries(EXAMPLES)) {
    if (request) {
      holds(request.parameters, FILE.methods[request.method.slice(INTERFACE.length + 1)].parameters, name);
    } else if (answer.error) {
      assert.ok(FILE.errors.includes(answer.error.slice(INTERFACE.length + 1)), name);
    } else {
      const method = name.split("-")[0];
      holds(answer.parameters, FILE.methods[method[0].toUpperCase() + method.slice(1)].answer, name);
    }
  }
  assert.deepEqual(FILE.errors.filter((error) => !EXAMPLES[`error-${error}`]), []);
  // Each field of a question is in one of the examples at least, so that the reader is held to it.
  const said = new Set(QUESTIONS.flatMap((name) => Object.keys(EXAMPLES[name].answer.parameters.question)));
  assert.deepEqual(Object.keys(FILE.types.Question.fields).filter((field) => !said.has(field)), []);
});

/** A service that answers Watch with `told`, a list of example names or parameters, and each other call
 *  with `answer`; and the client on it. */
async function serving(t, told, answer = () => EXAMPLES["shown-done"].answer) {
  const came = [];
  const watchers = [];
  const service = await startFakeService({ interface: INTERFACE, socket: { path: "" } }, (call) => {
    came.push({ method: `${INTERFACE}.${call.method}`, parameters: call.parameters, ...(call.isFollowed && { more: true }) });
    if (call.isFollowed) {
      watchers.push(call);
      return told.forEach((one) => call.progress(typeof one === "string" ? EXAMPLES[one].answer.parameters : one));
    }
    const reply = answer(call);
    if (reply === undefined) return call.close();
    if (reply.error) return call.fail(reply.error.slice(INTERFACE.length + 1), reply.parameters);
    call.answer(reply.parameters);
  });
  t.after(service.stop);
  return { service, came, watchers, questions: permissionQuestionsAt({ path: `${service.folder}/service` }) };
}

function following(t, questions) {
  const seen = [];
  const end = questions.watch((question) => seen.push(question));
  t.after(end);
  return { seen, end };
}

test("the calls are the examples' own", async (t) => {
  const { came, questions } = await serving(t, ["watch-none"]);
  following(t, questions);
  await until(() => came.length === 1, "the watch");
  await questions.shown("7");
  await questions.answer("7", [{ word: "files", isYes: true }, { word: "notifications", isYes: false }]);
  await questions.close("7");
  assert.deepEqual(came, ["watch", "shown", "answer", "close"].map((name) => EXAMPLES[name].request));
});

test("each question is read, and none", async (t) => {
  const { questions } = await serving(t, [...QUESTIONS, "watch-none"]);
  const { seen } = following(t, questions);
  await until(() => seen.length === 5, "the five");
  assert.deepEqual(seen[0], {
    number: "7", kind: "first", id: "org.example.Paperkite", name: "Paperkite", nameFrom: "source", source: "Flathub", maker: "confirmed",
    publisher: "paperkite.example", isPackagedBySource: false, risks: [], isRunning: false, token: "aGVsbG8gdGhlcmUgdG9rZW4",
    permissions: [{ word: "files", isOn: true, reason: undefined }, { word: "notifications", isOn: true, reason: undefined }],
  });
  assert.deepEqual([seen[1].nameFrom, seen[1].maker, seen[1].risks, seen[1].token], ["app", "not_confirmed", ["maker-not-confirmed", "unknown-source"], undefined]);
  assert.deepEqual([seen[2].kind, seen[2].maker, seen[2].isRunning], ["update", "ours", true]);
  assert.deepEqual([seen[3].kind, seen[3].permissions[0].reason], ["alone", "To record voice messages"]);
  assert.equal(seen[4], undefined);
});

test("a word that is not known is read as the one that claims less, and a publisher only of a confirmed maker", async (t) => {
  const first = EXAMPLES["watch-first"].answer.parameters.question;
  const { questions } = await serving(t, [{ question: { ...first, kind: "weekly", name_from: "friend", maker: "famous", something: 1 } }]);
  const { seen } = following(t, questions);
  await until(() => seen.length === 1, "the question");
  assert.deepEqual([seen[0].kind, seen[0].nameFrom, seen[0].maker, seen[0].publisher], ["not-known", "app", "not_confirmed", undefined]);
});

// The two words of an app that needs the computer's commands (D585). The base system's examples of them
// come with its service (T3202): they then stand in the examples' file, and `QUESTIONS` has them.
test("a question about linking an app, and one about Developer Mode, are read by their kind", async (t) => {
  const first = EXAMPLES["watch-first"].answer.parameters.question;
  const { questions } = await serving(t, ["link", "no_dev_mode"].map((kind, at) => ({ question: { ...first, number: String(at), kind, risks: [], permissions: [] } })));
  const { seen } = following(t, questions);
  await until(() => seen.length === 2, "both");
  assert.deepEqual(seen.map((question) => [question.kind, question.permissions]), [["link", []], ["no_dev_mode", []]]);
});

test("who made the package is read only of a confirmed maker, and only as a yes or a no", async (t) => {
  const first = EXAMPLES["watch-first"].answer.parameters.question;
  const said = [
    { is_packaged_by_source: true }, { is_packaged_by_source: false }, { is_packaged_by_source: null },
    { maker: "not_confirmed", is_packaged_by_source: true },
  ];
  for (const [fields, expected] of said.map((fields, at) => [fields, [true, false, undefined, undefined][at]])) {
    const { questions } = await serving(t, [{ question: { ...first, ...fields } }]);
    const { seen } = following(t, questions);
    await until(() => seen.length === 1, "the question");
    assert.equal(seen[0].isPackagedBySource, expected, JSON.stringify(fields));
  }
});

test("whether each folder is taken, and which are made, are read, and each folder's answer is sent", async (t) => {
  const first = EXAMPLES["watch-first"].answer.parameters.question;
  const folders = [{ name: "xdg-download", level: "write" }, { name: "xdg-videos", level: "write", will_be_made: true }];
  const said = [{ takes_each_folder: true }, { takes_each_folder: false }, {}].map((more) => ({ question: { ...first, permissions: [{ word: "files", on: true, folders, ...more }] } }));
  for (const [at, expected] of [true, undefined, undefined].entries()) {
    const { questions } = await serving(t, [said[at]]);
    const { seen } = following(t, questions);
    await until(() => seen.length === 1, "the question");
    assert.equal(seen[0].permissions[0].takesEachFolder, expected);
    assert.deepEqual(seen[0].permissions[0].folders, [{ name: "xdg-download", level: "write" }, { name: "xdg-videos", level: "write", willBeMade: true }]);
  }
  const { came, questions } = await serving(t, []);
  await questions.answer("7", [{ word: "files", isYes: true, folders: [{ name: "xdg-download", isYes: true }, { name: "xdg-videos", isYes: false }] }]);
  await questions.answer("7", [{ word: "files", isYes: false }]);
  assert.deepEqual(came.map((call) => call.parameters.answers), [
    [{ word: "files", yes: true, folders: [{ name: "xdg-download", yes: true }, { name: "xdg-videos", yes: false }] }],
    [{ word: "files", yes: false }],
  ]);
});

test("a question goes when the watch ends, and is asked for again", async (t) => {
  const { questions, watchers } = await serving(t, ["watch-first"]);
  const { seen } = following(t, questions);
  await until(() => seen.length === 1, "the question");
  watchers[0].close();
  await until(() => seen.length >= 2, "its end");
  assert.equal(seen[1], undefined);
  await until(() => watchers.length === 2 && seen.at(-1)?.number === "7", "it again");
});

test("an answer that is not a question takes the one that stands down", async (t) => {
  const { questions } = await serving(t, ["watch-first", { question: { number: 7 } }]);
  const { seen } = following(t, questions);
  await until(() => seen.length >= 2, "both");
  assert.equal(seen[1], undefined);
});

test("each end of a call", async (t) => {
  let reply;
  const { service, questions, came } = await serving(t, [], () => reply);
  const ends = [
    [EXAMPLES["answer-done"].answer, { kind: "done" }],
    [EXAMPLES["error-Gone"].answer, { kind: "gone" }],
    ...["Failed", "NotAllowed", "BadRequest"].map((name) => [EXAMPLES[`error-${name}`].answer, { kind: "notDone", reason: name }]),
    [undefined, { kind: "notKnown" }],
  ];
  for (const [answer, end] of ends) {
    reply = answer;
    assert.deepEqual(await questions.answer("7", []), end);
    assert.deepEqual(await questions.close("7"), end);
  }
  // Each went out once: nothing is sent again.
  assert.equal(came.length, 2 * ends.length);
  await service.stop();
  assert.deepEqual(await questions.shown("7"), { kind: "notDone", reason: "noService" });
});

test("the stand-in takes an answer only after shown, and says the next question", async (t) => {
  const fake = await startFakePermissions();
  t.after(fake.stop);
  const { seen } = following(t, fake.questions);
  await until(() => fake.followers() === 1, "the watch");
  const number = fake.ask({ id: "org.example.Paperkite" });
  await until(() => seen.at(-1)?.number === number, "the question");
  assert.deepEqual(await fake.questions.answer(number, []), { kind: "gone" });
  assert.deepEqual(await fake.questions.close(number), { kind: "gone" });
  assert.deepEqual(await fake.questions.shown(number), { kind: "done" });
  assert.deepEqual(await fake.questions.answer(number, [{ word: "location", isYes: true }]), { kind: "notDone", reason: "BadRequest" });
  assert.deepEqual(fake.said, []);
  assert.deepEqual(await fake.questions.answer(number, [{ word: "files", isYes: true }]), { kind: "done" });
  assert.deepEqual(fake.said, [{ number, answers: [{ word: "files", yes: true }] }]);
  await until(() => seen.at(-1) === undefined, "none");
  // What the stand-in says is what the interface file has.
  const second = fake.ask({ id: "org.example.Recorder" });
  await until(() => seen.at(-1)?.number === second, "the second");
  holds(fake.standing(), FILE.types.Question, "the stand-in's");
  fake.takeBack();
  await until(() => seen.at(-1) === undefined, "taken back");
  assert.deepEqual(await fake.questions.shown(second), { kind: "gone" });
});
