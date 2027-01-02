// What `<OpenWithFiles>` asks and does (openWithFlow.ts), over stand-ins for the calls.
//
//     node --test ../desktop/apps/open-with/test/openWithFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { openChosen, readQuestion } from "../src/openWithFlow.ts";

const app = (id) => ({ id, name: id.toUpperCase() });
const file = (over) => ({ kind: "apps", fileKind: "application/pdf", apps: [app("a"), app("b")], defaultId: undefined, defaultFrom: undefined, reason: "noDefault", ...over });

const calls = ({ files = [file()], common, opened, saved = { kind: "saved", didOthersChange: false }, log = [] } = {}) => ({
  appsForFiles: async () => ({ kind: "files", files, common: common ?? (files.every((f) => f.kind === "apps") ? files[0].apps : undefined) }),
  appsForKind: async () => ({ kind: "apps", name: "PDF document" }),
  openFilesWith: async (paths, id) => {
    log.push(`open ${id}`);
    return typeof opened === "function" ? opened() : (opened ?? paths.map(() => ({ kind: "delivered", app: app(id) })));
  },
  saveDefaultApp: async (kind, id) => {
    log.push(`save ${kind} ${id}`);
    return typeof saved === "function" ? saved() : saved;
  },
});

const choose = async (given, isAlways, paths = ["/h/a.pdf"]) => {
  const chosen = [], done = [];
  await openChosen(paths, "application/pdf", "b", isAlways, given, (id) => chosen.push(id), (outcome) => done.push(outcome));
  assert.deepEqual(chosen, ["b"]);
  assert.equal(done.length, 1);
  return done[0];
};

test("one file: its name, the system's word for its kind, and the apps that list it, with no others", async () => {
  const read = await readQuestion(["/home/p/Lease.pdf"], calls());
  assert.equal(read.kind, "ask");
  assert.deepEqual([read.asked.fileName, read.asked.fileType, read.asked.fileCount], ["Lease.pdf", "PDF document", 1]);
  assert.deepEqual(read.asked.suggested.map((a) => a.id), ["a", "b"]);
  assert.deepEqual(read.asked.others, []);
  assert.equal(read.asked.defaultId, undefined);
});

test("the default comes chosen only where it is every file's", async () => {
  const same = file({ defaultId: "a", defaultFrom: "person", reason: undefined });
  assert.equal((await readQuestion(["/h/a", "/h/b"], calls({ files: [same, same] }))).asked.defaultId, "a");
  assert.equal((await readQuestion(["/h/a", "/h/b"], calls({ files: [same, file()] }))).asked.defaultId, undefined);
});

test("a default that is gone, and choices that cannot be read, are told to the dialog", async () => {
  assert.equal((await readQuestion(["/h/a"], calls({ files: [file({ reason: "savedAppUnavailable" })] }))).asked.isDefaultGone, true);
  assert.equal((await readQuestion(["/h/a"], calls({ files: [file({ reason: "choicesUnreadable" })] }))).asked.isUnreadable, true);
});

test("no dialog: no app, several kinds, a missing file, too many, nothing to read, no files", async () => {
  const read = (given, paths = ["/h/a"]) => readQuestion(paths, given);
  assert.deepEqual(await read(calls({ files: [file({ apps: [] })] })), { kind: "noApp", fileKind: "application/pdf" });
  assert.deepEqual(await read(calls({ files: [file(), file({ fileKind: "image/png" })] })), { kind: "severalKinds" });
  assert.deepEqual(await read(calls({ files: [file(), { kind: "fileMissing" }] })), { kind: "unopenable", result: { kind: "fileMissing" } });
  assert.deepEqual(await read({ ...calls(), appsForFiles: async () => ({ kind: "tooMany" }) }), { kind: "unopenable", result: { kind: "refused", reason: "tooMany" } });
  assert.deepEqual(await read({ ...calls(), appsForFiles: async () => Promise.reject(new Error("old")) }), { kind: "unopenable", result: { kind: "unavailable" } });
  assert.deepEqual(await read(calls(), []), { kind: "unopenable", result: { kind: "unavailable" } });
});

test("Open Once opens and keeps nothing", async () => {
  const log = [];
  const outcome = await choose(calls({ log }), false);
  assert.deepEqual(log, ["open b"]);
  assert.equal(outcome.kind, "answered");
  assert.equal(outcome.opened[0].kind, "delivered");
  assert.equal(outcome.kept, undefined);
});

test("Always Open: a file that opened is told as opened where the choice could not be kept", async () => {
  for (const [saved, kept] of [
    [{ kind: "failed", didOthersChange: false }, { kind: "failed", didOthersChange: false }],
    [{ kind: "choicesUnreadable" }, { kind: "choicesUnreadable" }],
    [() => Promise.reject(new Error("no")), { kind: "unknown" }],
  ]) {
    const outcome = await choose(calls({ saved }), true);
    assert.equal(outcome.kind, "answered");
    assert.equal(outcome.opened[0].kind, "delivered");
    assert.deepEqual(outcome.kept, kept);
  }
});

test("Always Open: an app that did not start is told as that, and the choice as kept", async () => {
  const outcome = await choose(calls({ opened: [{ kind: "startFailed", app: app("b") }] }), true);
  assert.equal(outcome.opened[0].kind, "startFailed");
  assert.equal(outcome.kept.kind, "saved");
});

test("the open is sent first, before the choice is saved and before anything is waited for", async () => {
  const log = [];
  let answer;
  const given = calls({ log, opened: () => new Promise((resolve) => (answer = resolve)) });
  const running = openChosen(["/h/a"], "application/pdf", "b", true, given, () => log.push("chosen"), () => log.push("done"));
  assert.deepEqual(log, ["open b", "save application/pdf b", "chosen"]);
  answer([{ kind: "delivered", app: app("b") }]);
  await running;
  assert.equal(log.at(-1), "done");
});

test("an open that cannot be asked for is not told as opened", async () => {
  const outcome = await choose(calls({ opened: () => Promise.reject(new Error("old")) }), false);
  assert.deepEqual(outcome, { kind: "unopenable", result: { kind: "unavailable" } });
});
