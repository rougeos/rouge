// What the person granted of their folders (T2882): the answers' words to a list and back, and the
// three readers of folders against stand-ins, a service from before them included.
import { test } from "node:test";
import assert from "node:assert/strict";
import { folderSaveWords, grantedFolders } from "../src/folderAnswers.ts";
import { appsService } from "../src/appsService.ts";
import { startFakeAnswers, startFakePermissions } from "../src/testing.ts";

const APP = "org.example.Maps";
const app = (words) => ({ folderAnswers: Object.entries(words).map(([word, state]) => ({ word, state })) });
const given = (...folders) => ({ kind: "given", folders: folders.map(([name, level]) => ({ name, level })) });
const ALL = { kind: "given", folders: undefined };

test("files is all folders, whatever else is said; ro:user is all, only seen", () => {
  assert.deepEqual(grantedFolders(app({ files: "yes", "folder:rw:xdg-download": "no", "folder:xx:y": "yes" })), ALL);
  assert.deepEqual(grantedFolders(app({ files: "no", "folder:rw:user": "yes" })), ALL);
  assert.deepEqual(grantedFolders(app({ files: "no", "folder:ro:user": "yes" })), given(["user", "read"]));
});

test("the folders said yes to, in the service's order, none inside another that covers it", () => {
  assert.deepEqual(grantedFolders(app({
    files: "no", "folder:rw:~/user/Games": "yes", "folder:ro:xdg-pictures": "yes", "folder:rw:~/user/Projects": "yes",
    "folder:rw:xdg-download": "yes", "folder:ro:xdg-download": "yes", "folder:rw:xdg-download/a": "yes",
    "folder:ro:xdg-documents": "yes", "folder:rw:xdg-documents/Zoom": "yes", "folder:rw:xdg-music": "no",
  })), given(["xdg-documents", "read"], ["xdg-download", "write"], ["~/user/Projects", "write"], ["xdg-pictures", "read"],
    ["xdg-documents/Zoom", "write"], ["~/user/Games", "write"]));
});

test("a name is all after the second colon", () => {
  assert.deepEqual(grantedFolders(app({ "folder:ro:xdg-documents/a:ro:b": "yes" })), given(["xdg-documents/a:ro:b", "read"]));
});

test("nothing said yes to is none; what is not known is said to be, and never none", () => {
  assert.deepEqual(grantedFolders(app({ files: "no" })), { kind: "none" });
  assert.deepEqual(grantedFolders(app({ files: "unanswered", "folder:rw:xdg-download": "no" })), { kind: "none" });
  // A service from before the folders' words.
  assert.deepEqual(grantedFolders(app({ files: "yes" })), ALL);
  for (const words of [{ files: "not-known" }, { files: "no", "folder:create:xdg-download": "yes" }, { files: "no", "folder:rw:xdg-download": "not-known" }]) {
    assert.deepEqual(grantedFolders(app(words)), { kind: "notKnown" }, JSON.stringify(words));
  }
  assert.deepEqual(grantedFolders({}), { kind: "notKnown" });
});

test("one Save leaves what was chosen and nothing else", () => {
  const now = app({ files: "yes", "folder:rw:xdg-documents": "yes", "folder:ro:xdg-download": "yes", "folder:rw:xdg-music": "no", "folder:xx:y": "yes" });
  const off = [{ word: "folder:rw:xdg-documents", yes: false }, { word: "folder:ro:xdg-download", yes: false }, { word: "folder:xx:y", yes: false }];
  assert.deepEqual(folderSaveWords(now, given(["xdg-download", "write"])),
    [{ word: "files", yes: false }, { word: "folder:rw:xdg-download", yes: true }, ...off]);
  assert.deepEqual(folderSaveWords(now, { kind: "none" }), [{ word: "files", yes: false }, ...off]);
  // An empty list gives nothing.
  assert.deepEqual(folderSaveWords(now, given()), folderSaveWords(now, { kind: "none" }));
  assert.deepEqual(folderSaveWords(now, ALL), [{ word: "files", yes: true }]);
});

test("answers: read, narrowed in one Save and read back", async (t) => {
  const fake = await startFakeAnswers({}, undefined, { [APP]: { files: true } });
  t.after(fake.stop);
  const read = async () => fake.service.read(APP);
  const before = await read();
  assert.deepEqual(grantedFolders(before.apps[0]), ALL);
  const words = folderSaveWords(before.apps[0], given(["xdg-download", "write"], ["xdg-documents/a:b", "read"]));
  assert.equal((await fake.service.save(APP, words, { revision: before.revision })).kind, "kept");
  assert.deepEqual(grantedFolders((await read()).apps[0]), given(["xdg-download", "write"], ["xdg-documents/a:b", "read"]));
});

test("answers: a service from before the folders' words refuses a narrowing whole", async (t) => {
  const fake = await startFakeAnswers({ [APP]: true });
  t.after(fake.stop);
  const before = await fake.service.read(APP);
  assert.equal(before.apps[0].folderAnswers, undefined);
  const words = folderSaveWords(before.apps[0], given(["xdg-download", "write"]));
  assert.deepEqual(await fake.service.save(APP, words, { revision: before.revision }), { kind: "refused", reason: "unknownWord" });
});

const folders = [{ name: "xdg-download", level: "write" }, { name: "xdg-documents/a:b", level: "read" }];

test("questions: the folders of files are read; left out by an older service; a new level is not known", async (t) => {
  const fake = await startFakePermissions();
  t.after(fake.stop);
  const seen = [];
  t.after(fake.questions.watch((question) => seen.push(question)));
  const asked = async (permission) => {
    const number = fake.ask({ permissions: [{ word: "files", on: true, ...permission }] });
    for (let left = 500; seen.at(-1)?.number !== number && left > 0; left--) await new Promise((r) => setTimeout(r, 10));
    return seen.at(-1).permissions[0];
  };
  assert.deepEqual((await asked({ folders })).folders, folders);
  assert.equal("folders" in (await asked({})), false);
  assert.deepEqual((await asked({ folders: [] })).folders, []);
  assert.equal((await asked({ folders: [...folders, { name: "xdg-music", level: "create" }] })).folders, "not-known");
  assert.equal("folders" in (await asked({ word: "camera", folders })), false);
});

test("apps: Look and Access give the folders; only Access says what is missing", () => {
  const offered = { id: APP, source: "flathub", branch: "stable", commit: "9e02", download: 1, disk: 1, brings: [] };
  const installed = { id: APP, place: "account", source: "flathub", branch: "stable", commit: "9e02" };
  const said = [{ ...folders[0], missing: true }, folders[1]];
  assert.deepEqual(appsService.access.read({ ...installed, folders: said }).folders, [{ ...folders[0], isMissing: true }, folders[1]]);
  // One that comes with the build offered online all the same is not passed on.
  assert.deepEqual(appsService.look.read({ ...offered, folders: said }).folders, folders);
  for (const [method, answer] of [[appsService.look, offered], [appsService.access, installed]]) {
    assert.equal("folders" in method.read(answer), false);
    assert.deepEqual(method.read({ ...answer, folders: [] }).folders, []);
    assert.equal(method.read({ ...answer, folders: [{ name: "xdg-music", level: "create" }] }).folders, "not-known");
  }
});
