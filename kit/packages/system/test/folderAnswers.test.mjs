// What the person granted of their folders (T2882): the answers' words to a list and back, and the
// three readers of folders against stand-ins, a service from before them included.
import { test } from "node:test";
import assert from "node:assert/strict";
import { folderSaveWords, foldersBuildGets, grantedFolders } from "../src/folderAnswers.ts";
import { appsService } from "../src/appsService.ts";
import { startFakeAnswers, startFakePermissions } from "../src/testing.ts";

const APP = "org.example.Maps";
const app = (words) => ({ folderAnswers: Object.entries(words).map(([word, state]) => ({ word, state })) });
const given = (...folders) => ({ kind: "given", folders: folders.map(([name, level]) => ({ name, level })) });
const ALL = { kind: "given", folders: undefined };

test("files is all folders, whatever else is said; ro:files is all, only seen", () => {
  assert.deepEqual(grantedFolders(app({ files: "yes", "folder:rw:xdg-download": "no", "folder:xx:y": "yes" })), ALL);
  assert.deepEqual(grantedFolders(app({ files: "no", "folder:ro:files": "yes" })), given(["files", "read"]));
});

test("the folders said yes to, in the service's order, none inside another that covers it", () => {
  assert.deepEqual(grantedFolders(app({
    files: "no", "folder:rw:~/files/Games": "yes", "folder:ro:xdg-pictures": "yes", "folder:rw:~/files/Projects": "yes",
    "folder:rw:xdg-download": "yes", "folder:ro:xdg-download": "yes", "folder:rw:xdg-download/a": "yes",
    "folder:ro:xdg-documents": "yes", "folder:rw:xdg-documents/Zoom": "yes", "folder:rw:xdg-music": "no",
  })), given(["xdg-documents", "read"], ["xdg-download", "write"], ["~/files/Projects", "write"], ["xdg-pictures", "read"],
    ["xdg-documents/Zoom", "write"], ["~/files/Games", "write"]));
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
  assert.deepEqual(folderSaveWords(now, given(["xdg-download", "write"]), undefined),
    [{ word: "files", yes: false }, { word: "folder:rw:xdg-download", yes: true }, ...off]);
  assert.deepEqual(folderSaveWords(now, { kind: "none" }, undefined), [{ word: "files", yes: false }, ...off]);
  // An empty list gives nothing.
  assert.deepEqual(folderSaveWords(now, given(), undefined), folderSaveWords(now, { kind: "none" }, undefined));
  assert.deepEqual(folderSaveWords(now, ALL, undefined), [{ word: "files", yes: true }, ...off]);
});

const no = (...words) => words.map((word) => ({ word, yes: false }));
const asks = (...folders) => folders.map(([name, level]) => ({ name, level }));

const yes = (...words) => words.map((word) => ({ word, yes: true }));

test("every folder of the build is named, yes if chosen; then the other yeses as no", () => {
  const now = app({ files: "no", "folder:rw:xdg-music": "no", "folder:rw:xdg-videos": "yes" });
  const asked = asks(["xdg-documents", "write"], ["xdg-download", "write"], ["xdg-music", "write"], ["xdg-pictures", "read"]);
  const build = ["folder:rw:xdg-documents", "folder:rw:xdg-download", "folder:rw:xdg-music", "folder:ro:xdg-pictures"];
  assert.deepEqual(folderSaveWords(now, { kind: "none" }, asked), no("files", ...build, "folder:rw:xdg-videos"));
  assert.deepEqual(folderSaveWords(now, given(["xdg-download", "write"], ["xdg-pictures", "write"]), asked), [
    ...no("files", "folder:rw:xdg-documents"), ...yes("folder:rw:xdg-download"), ...no("folder:rw:xdg-music"),
    ...yes("folder:ro:xdg-pictures", "folder:rw:xdg-pictures"), ...no("folder:rw:xdg-videos"),
  ]);
  assert.deepEqual(folderSaveWords(now, ALL, asked), [...yes("files", ...build), ...no("folder:rw:xdg-videos")]);
  // All, and a build whose folders are not known, have no word of the build's to add.
  for (const none of [undefined, "not-known"]) assert.deepEqual(folderSaveWords(now, { kind: "none" }, none), no("files", "folder:rw:xdg-videos"));
});

test("a folder chosen below what is asked: yes to the lower word, no to the asked one, which takes nothing away", () => {
  const asked = asks(["xdg-download", "write"]);
  for (const now of [app({ files: "yes" }), app({ files: "no", "folder:rw:xdg-download": "yes" })]) {
    const words = folderSaveWords(now, given(["xdg-download", "read"]), asked);
    assert.deepEqual(words, [...no("files", "folder:rw:xdg-download"), ...yes("folder:ro:xdg-download")]);
    const after = app(Object.fromEntries(words.map((one) => [one.word, one.yes ? "yes" : "no"])));
    assert.deepEqual(grantedFolders(after), given(["xdg-download", "read"]));
  }
});

test("a Save names 24 folders at most: the build's all, then as many of the old yeses as go in", () => {
  const names = (count, at) => Array.from({ length: count }, (_, i) => [`xdg-download/${at}${i}`, "write"]);
  const word = ([name]) => `folder:rw:${name}`;
  const now = app({ files: "no", ...Object.fromEntries(names(24, "old").map((one) => [word(one), "yes"])) });
  assert.deepEqual(folderSaveWords(now, { kind: "none" }, asks(...names(8, "asked"))),
    no("files", ...names(8, "asked").map(word), ...names(16, "old").map(word)));
});

test("a yes to files is all folders for any build that asks for a folder, and none for one that asks for none", () => {
  const all = app({ files: "yes" });
  const gets = { kind: "given", gets: undefined };
  for (const folders of [asks(["xdg-download", "write"]), asks(["xdg-download", "read"]), undefined, "not-known"]) {
    assert.deepEqual(foldersBuildGets(all, { asks: { kind: "value", value: ["files"] }, folders }), gets, JSON.stringify(folders));
  }
  assert.deepEqual(foldersBuildGets(all, { asks: { kind: "value", value: ["notifications"] }, folders: undefined }), { kind: "none" });
});

test("what the build gets: the folder words' yeses cut to what it asks, in place and in level", () => {
  const build = (folders, words = ["files"]) => ({ asks: { kind: "value", value: words }, folders });
  const gets = (...folders) => ({ kind: "given", gets: folders.map(([name, level]) => ({ name, level })) });
  const said = (...words) => app({ files: "no", ...Object.fromEntries(words.map((word) => [word, "yes"])) });
  // An old yes for a folder that is no longer asked gives nothing.
  assert.deepEqual(foldersBuildGets(said("folder:rw:xdg-music", "folder:rw:xdg-download"), build(asks(["xdg-download", "write"]))),
    gets(["xdg-download", "write"]));
  assert.deepEqual(foldersBuildGets(said("folder:rw:xdg-music"), build(asks(["xdg-download", "write"]))), { kind: "none" });
  // Documents asked, only Zoom said yes to: Zoom. And the other way round.
  assert.deepEqual(foldersBuildGets(said("folder:rw:xdg-documents/Zoom"), build(asks(["xdg-documents", "write"]))), gets(["xdg-documents/Zoom", "write"]));
  assert.deepEqual(foldersBuildGets(said("folder:ro:xdg-documents"), build(asks(["xdg-documents/Zoom", "write"]))), gets(["xdg-documents/Zoom", "read"]));
  assert.deepEqual(foldersBuildGets(said("folder:rw:xdg-download"), build(asks(["xdg-download", "read"]))), gets(["xdg-download", "read"]));
  assert.deepEqual(foldersBuildGets(said("folder:ro:files"), build(asks(["xdg-music", "write"]))), gets(["xdg-music", "read"]));
  // All asked: what was said.
  const all = app({ files: "yes" });
  assert.deepEqual(foldersBuildGets(said("folder:rw:xdg-music"), build(undefined)), gets(["xdg-music", "write"]));
  assert.deepEqual(foldersBuildGets(all, build(undefined, ["notifications"])), { kind: "none" });
  assert.deepEqual(foldersBuildGets(said(), build(undefined)), { kind: "none" });
  for (const [answers, access] of [[said("folder:rw:xdg-music"), build("not-known")], [said(), build("not-known")], [{}, build(undefined)],
    [all, { asks: { kind: "missing", reason: "not-readable" } }]]) {
    assert.deepEqual(foldersBuildGets(answers, access), { kind: "notKnown" });
  }
});

test("answers: read, narrowed in one Save and read back", async (t) => {
  const fake = await startFakeAnswers({}, undefined, { [APP]: { files: true } });
  t.after(fake.stop);
  const read = async () => fake.service.read(APP);
  const before = await read();
  assert.deepEqual(grantedFolders(before.apps[0]), ALL);
  const words = folderSaveWords(before.apps[0], given(["xdg-download", "write"], ["xdg-documents/a:b", "read"]), undefined);
  assert.equal((await fake.service.save(APP, words, { revision: before.revision })).kind, "kept");
  assert.deepEqual(grantedFolders((await read()).apps[0]), given(["xdg-download", "write"], ["xdg-documents/a:b", "read"]));
});

test("answers: a service from before the folders' words refuses a narrowing whole", async (t) => {
  const fake = await startFakeAnswers({ [APP]: true });
  t.after(fake.stop);
  const before = await fake.service.read(APP);
  assert.equal(before.apps[0].folderAnswers, undefined);
  const words = folderSaveWords(before.apps[0], given(["xdg-download", "write"]), undefined);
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
