// The apps service's answers as an app reads them (src/appsService.ts): the examples of the
// service's page, what is left out with its reason, and what a later service may add, over the
// socket of the package's fake; then the readers against the service's own interface file and the
// answers recorded from it, so that a field, a word or an error that changes there is seen here. Run
// with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { appsService, appsServiceError, installationsOf, readApp } from "../src/appsService.ts";
import { callService, followService } from "../src/serviceCall.ts";
import { startFakeService, unreadableImage } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const APP = {
  id: "org.gnome.Maps", name: "Maps", version: "49.2", source: "flathub", commit: "5c1f", disk: 12582912,
  place: "account", in_image: false, running: true, update: true,
};
const SOURCE = {
  name: "flathub", title: "Flathub", ours: false, state: "on", branch: "stable",
  catalogue: { path: "/home/ana/config/flatpak/appstream/flathub/x86_64/8c1e47", asked: 1798027200, mark: "4c1f", source_mark: "a07b" },
  mark: "a07b",
};

const UNKNOWN = { kind: "missing", reason: "not-known" };

async function answering(t, onCall) {
  const fake = await startFakeService(appsService.list.service, onCall);
  t.after(() => fake.stop());
  return fake;
}

test("List: the page's example", async (t) => {
  const fake = await answering(t, (call) => call.answer({ apps: [APP], image_apps: "known", shared_disk: 2469606195, sources: [SOURCE], open_mark: "5e1f", sources_mark: "5e88" }));
  const { kind, value } = await callService(fake.at(appsService.list), {});
  assert.equal(kind, "done");
  assert.deepEqual(value, {
    apps: [{
      id: "org.gnome.Maps", name: { kind: "value", value: "Maps" }, version: { kind: "value", value: "49.2" }, source: "flathub", commit: "5c1f",
      disk: 12582912, place: "account", isInImage: false, isRunning: true, hasUpdate: { kind: "value", value: true },
      builtAt: UNKNOWN, installedAt: UNKNOWN, installation: UNKNOWN, otherBranches: UNKNOWN, openBuilds: UNKNOWN, needsRestart: UNKNOWN,
      hasData: undefined,
    }],
    imageApps: "known",
    kept: UNKNOWN,
    keptApps: "not-known",
    keptLeftOut: UNKNOWN,
    sharedDisk: { kind: "value", value: 2469606195 },
    sources: [{
      name: "flathub", title: "Flathub", isOurs: false, isOn: true, branch: { kind: "value", value: "stable" },
      catalogue: { kind: "value", value: { path: SOURCE.catalogue.path, askedAt: 1798027200, mark: { kind: "value", value: "4c1f" }, sourceMark: { kind: "value", value: "a07b" } } },
      catalogueFetch: undefined,
      mark: { kind: "value", value: "a07b" },
    }],
    openMark: { kind: "value", value: "5e1f" },
    sourcesMark: { kind: "value", value: "5e88" },
  });
  assert.deepEqual(fake.calls, ["List"]);
});

test("a catalogue that no source is noted for has no source mark", () => {
  const { read } = appsService.list;
  const sourceMark = (catalogue) => read({ apps: [], sources: [{ ...SOURCE, catalogue }] }).sources[0].catalogue.value.sourceMark;
  const { source_mark, ...older } = SOURCE.catalogue;
  assert.deepEqual(sourceMark(older), UNKNOWN);
  assert.deepEqual(sourceMark({ ...older, source_mark_missing: "not-known" }), UNKNOWN);
});

test("List: no apps is an empty list, and what is left out says why", () => {
  const { read } = appsService.list;
  assert.deepEqual(read({ apps: [], image_apps: "known", shared_disk_missing: "not-measured", sources: [], open_mark_missing: "not-known" }),
    { apps: [], imageApps: "known", kept: UNKNOWN, keptApps: "not-known", keptLeftOut: UNKNOWN, sharedDisk: { kind: "missing", reason: "not-measured" }, sources: [], openMark: UNKNOWN, sourcesMark: UNKNOWN });
  // A service older than the mark says neither.
  assert.deepEqual(read({ apps: [], sources: [] }).openMark, UNKNOWN);
  const { name, version, update, ...rest } = APP;
  const [app] = read({ apps: [{ ...rest, name_missing: "not-given", version_missing: "a later reason", update_missing: "never-asked", new_field: 1 }], sources: [] }).apps;
  assert.deepEqual([app.name, app.version, app.hasUpdate], [
    { kind: "missing", reason: "not-given" }, { kind: "missing", reason: "not-known" }, { kind: "missing", reason: "never-asked" },
  ]);
  const { catalogue, branch, mark, ...source } = SOURCE;
  assert.deepEqual(read({ apps: [], sources: [{ ...source, state: "off", branch_missing: "not-given", catalogue_missing: "never-fetched" }] }).sources[0],
    { name: "flathub", title: "Flathub", isOurs: false, isOn: false, branch: { kind: "missing", reason: "not-given" }, catalogue: { kind: "missing", reason: "never-fetched" }, catalogueFetch: undefined, mark: UNKNOWN });
});

test("List: why there is no catalogue yet, or no newer one; an older service says nothing", () => {
  const read = (fields) => appsService.list.read({ apps: [], sources: [{ ...SOURCE, ...fields }] }).sources[0];
  for (const word of ["fetching", "offline", "failed", "metered"]) {
    const missing = read({ catalogue: undefined, catalogue_missing: "never-fetched", catalogue_fetch: word });
    assert.deepEqual([missing.catalogue, missing.catalogueFetch], [{ kind: "missing", reason: "never-fetched" }, word]);
    // An old catalogue is still there beside it.
    const old = read({ catalogue_fetch: word });
    assert.deepEqual([old.catalogue.kind, old.catalogueFetch], ["value", word]);
  }
  assert.equal(read({}).catalogueFetch, undefined);
  assert.equal(read({ catalogue_fetch: "a word of tomorrow" }).catalogueFetch, "not-known");
  for (const catalogue_fetch of [null, 1, true]) assert.throws(() => read({ catalogue_fetch }), `${catalogue_fetch}`);
});

test("Access, as Software is answered: the person was asked or not is not known, never a no", () => {
  const { isFirstStart, asks } = appsService.access.read({
    id: "a", place: "account", source: "s", branch: "stable", commit: "c", first_start_missing: "not-for-you", asks: ["files"],
  });
  assert.deepEqual([isFirstStart, asks], [UNKNOWN, { kind: "value", value: ["files"] }]);
});

test("the apps that come with the system: read, none, not readable, and an older service", async (t) => {
  const BOTH = { ...APP, id: "org.example.Both", in_image: true };
  const { can, ...offer } = {
    id: APP.id, source: "flathub", branch: "stable", name: "Maps", developer_missing: "not-listed", version_missing: "not-given",
    commit: "9e02", download: 1, disk: 2, brings: [], permissions_missing: "not-given",
  };
  let list, look;
  const fake = await answering(t, (call) => {
    const answer = call.method === "List" ? list : look;
    return answer ? call.answer(answer) : call.fail("Failed");
  });
  const read = async () => {
    const { value } = await callService(fake.at(appsService.list), {});
    return [value.imageApps, value.apps.map((app) => app.isInImage)];
  };
  const canInstall = async () => (await callService(fake.at(appsService.look), { id: APP.id, source: "flathub" })).value.can;

  list = { apps: [APP, BOTH], image_apps: "known", sources: [SOURCE] };
  assert.deepEqual(await read(), ["known", [false, true]]);
  list = { apps: [], image_apps: "known", sources: [] };
  assert.deepEqual(await read(), ["known", []]);

  // The account's apps are still there. A no is not known; a yes was seen.
  list = { ...unreadableImage.List, apps: [APP, ...unreadableImage.List.apps.map((app) => ({ ...app, id: "org.example.Unsure" })), BOTH] };
  assert.deepEqual(await read(), ["not-known", [undefined, undefined, true]]);
  const { value } = await callService(fake.at(appsService.list), {});
  assert.deepEqual(value.apps[1].hasUpdate, { kind: "missing", reason: "not-known" });
  assert.deepEqual(value.apps[0].hasUpdate, { kind: "value", value: true }, "the service's word stands");
  // None found, and not a person without apps.
  list = { apps: [], image_apps: "not-known", sources: [] };
  assert.deepEqual(await read(), ["not-known", []]);

  // A service without the field, and one with a word of tomorrow.
  for (const image_apps of [undefined, "half"]) {
    list = { apps: [APP, BOTH], image_apps, sources: [SOURCE] };
    assert.deepEqual(await read(), ["not-known", [undefined, true]]);
  }

  // Look is asked by itself, and its answer may come after a change.
  look = unreadableImage.Look;
  assert.equal(await canInstall(), "not-known");
  look = offer;
  assert.equal(await canInstall(), "not-known", "left out with no word");
  look = { ...offer, can: "yes" };
  assert.equal(await canInstall(), "yes");
  assert.throws(() => appsService.look.read({ ...offer, can: "yes", can_missing: "not-known" }), "a yes, and a reason for none");

  // A call that failed is no list: neither known nor empty.
  list = undefined;
  assert.deepEqual(await callService(fake.at(appsService.list), {}).then(({ kind, value }) => [kind, value]), ["failed", undefined]);
});

test("List: an id twice is one row, the first, and is said once", (t) => {
  const warn = t.mock.method(console, "warn", () => {});
  const answer = { apps: [APP, { ...APP, id: "org.example.Other" }, { ...APP, place: "image", in_image: true }], image_apps: "known", sources: [] };
  for (let i = 0; i < 2; i++) {
    assert.deepEqual(appsService.list.read(answer).apps.map(({ id, place }) => [id, place]), [[APP.id, "account"], ["org.example.Other", "account"]]);
  }
  assert.equal(warn.mock.callCount(), 1);
  assert.ok(!warn.mock.calls[0].arguments.join(" ").includes(APP.id));
});

test("List: an answer without what the page promises is no answer", () => {
  const { read } = appsService.list;
  for (const bad of [null, [], {}, { apps: [] }, { apps: [{ ...APP, id: undefined }], sources: [] }, { apps: [{ ...APP, place: "moon" }], sources: [] }, { apps: [{ ...APP, disk: "12" }], sources: [] }, { apps: [{ ...APP, in_image: undefined }], sources: [] }]) {
    assert.throws(() => read(bad));
  }
});

test("what breaks the service's contract is no answer; what only says more is one", () => {
  const list = (app) => appsService.list.read({ apps: [{ ...APP, ...app }], sources: [] }).apps[0];
  for (const disk of [1.5, -1, 2 ** 53, null]) assert.throws(() => list({ disk }), `${disk}`);
  assert.throws(() => list({ name_missing: "not-given" }), "a value and a reason for none");
  assert.deepEqual(list({ name: undefined }).name, { kind: "missing", reason: "not-known" });
  assert.deepEqual(list({ name: "" }).name, { kind: "missing", reason: "not-known" }, "an empty text is none");
  assert.throws(() => list({ update: "" }), "an empty text for a yes or no");
  const { read } = appsService.refresh;
  for (const percent of [undefined, -1, 1.5, 101]) assert.throws(() => read({ step: "fetching", percent }), `${percent}`);
  for (const percent of [0, 100]) assert.deepEqual(read({ step: "fetching", percent }), { step: "fetching", percent });
  assert.deepEqual(read({ step: "waiting", changed: true }), { step: "waiting" });
  assert.throws(() => read({ step: "done" }));
});

test("Look: the page's example, and a reason to refuse that is not known here", () => {
  const { read } = appsService.look;
  const answer = {
    id: "org.gnome.Maps", source: "flathub", branch: "stable", name: "Maps", developer: "The GNOME Project", commit: "9e02", download: 3145728, disk: 12582912,
    brings: [{ id: "org.gnome.Platform.Locale", branch: "49", download: 356515840, disk: 1181116006, partial: true }],
    can: "yes", version: "49.3", permissions_missing: "not-given",
  };
  assert.deepEqual(read(answer), {
    id: "org.gnome.Maps", source: "flathub", branch: "stable", name: { kind: "value", value: "Maps" }, developer: { kind: "value", value: "The GNOME Project" },
    version: { kind: "value", value: "49.3" }, commit: "9e02",
    download: 3145728, disk: 12582912,
    brings: [{ id: "org.gnome.Platform.Locale", branch: "49", download: 356515840, disk: 1181116006, isPartial: true }],
    can: "yes", permissions: { kind: "missing", reason: "not-given" },
    asks: UNKNOWN,
  });
  assert.equal(read({ ...answer, can: "SomethingNew" }).can, "not-known");
  assert.throws(() => read({ ...answer, branch: undefined }), "it always says which branch");
});

// As the service gave them (T1733): the files asked about beside a session bus that is really
// refused, an app with no question, and one whose build could not be read.
const LOOKED = [
  {"id": "org.rouge.Test.FilesAndBus", "source": "rouge-test", "branch": "stable", "name_missing": "no-catalogue", "developer_missing": "no-catalogue", "version_missing": "no-catalogue", "commit": "ee92155494a910a1b83c673b9f27ed99800d87352298f9f6e863f620b5be7a74", "download": 100228, "disk": 100864, "brings": [{"id": "org.rouge.Test.Platform", "branch": "1", "download": 19006824, "disk": 44098560}], "can": "yes", "permissions": {"gets": [{"what": {"kind": "folder", "name": "xdg-config/gtk-3.0/gtk.css", "level": "read"}, "from": "image", "asked": false}, {"what": {"kind": "folder", "name": "xdg-config/gtk-4.0/gtk.css", "level": "read"}, "from": "image", "asked": false}], "refused": [{"what": {"kind": "socket", "name": "session-bus"}, "part": []}, {"what": {"kind": "folder", "name": "home", "level": "write"}, "part": []}]}, "asks": ["files"]},
  {"id": "org.rouge.Test.Ask.None", "source": "rouge-test", "branch": "stable", "name_missing": "no-catalogue", "developer_missing": "no-catalogue", "version_missing": "no-catalogue", "commit": "a76b16a501bb7a24f8d931cfa7da637e2632a16ecc224292e28ffb0a56576bd8", "download": 123, "disk": 512, "brings": [{"id": "org.rouge.Test.Platform", "branch": "1", "download": 19006824, "disk": 44098560}], "can": "yes", "permissions": {"gets": [{"what": {"kind": "folder", "name": "xdg-config/gtk-3.0/gtk.css", "level": "read"}, "from": "image", "asked": false}, {"what": {"kind": "folder", "name": "xdg-config/gtk-4.0/gtk.css", "level": "read"}, "from": "image", "asked": false}], "refused": []}, "asks": []},
  {"id": "org.rouge.Test.Ceil.Big", "source": "rouge-test", "branch": "stable", "name_missing": "no-catalogue", "developer_missing": "no-catalogue", "version_missing": "no-catalogue", "commit": "21011143db890392597b0eb87bc111c8abea7208b7fed22b0f481a9d8faa5471", "download": 100294, "disk": 171008, "brings": [{"id": "org.rouge.Test.Platform", "branch": "1", "download": 19006824, "disk": 44098560}], "can": "yes", "permissions_missing": "too-many", "asks_missing": "not-readable"},
];

test("Look: what the first start will ask, none, and what could not be found out", () => {
  const { read } = appsService.look;
  const [asked, none, unread] = LOOKED.map(read);
  const known = (value) => ({ kind: "value", value });
  assert.deepEqual(asked.asks, known(["files"]));
  // The home folder is what `files` asks about; both stay in the list of what the app does not have.
  assert.deepEqual(asked.permissions.value.refused.map(({ what }) => what.name), ["session-bus", "home"]);
  assert.deepEqual([none.asks, none.permissions.value.refused], [known([]), []]);
  assert.deepEqual([unread.asks, unread.permissions], [{ kind: "missing", reason: "not-readable" }, { kind: "missing", reason: "too-many" }]);
  assert.deepEqual(read({ ...LOOKED[1], asks: undefined, asks_missing: "not-given" }).asks, { kind: "missing", reason: "not-given" });
  // A service without the field, and a reason of tomorrow: not known, never none.
  for (const fields of [{ asks: undefined }, { asks: undefined, asks_missing: "later" }]) {
    assert.deepEqual(read({ ...LOOKED[0], ...fields }).asks, UNKNOWN);
  }
  for (const fields of [{ asks: "files" }, { asks: [""] }, { asks_missing: "not-readable" }]) {
    assert.throws(() => read({ ...LOOKED[0], ...fields }), JSON.stringify(fields));
  }
});

test("List: the page's example of an installation, its open build and its restart", () => {
  const app = {
    ...APP, date: 1797940800, installation: "1a2f-18c3d5e7a9b04c10", installed: 1796000000, others: [],
    open: [{ commit: "77e1", version: "49.1", date: 1795334400, count: 1 }], restart: true,
  };
  const [read] = appsService.list.read({ apps: [app], sources: [] }).apps;
  const known = (value) => ({ kind: "value", value });
  assert.deepEqual([read.builtAt, read.installedAt, read.installation, read.otherBranches, read.openBuilds, read.needsRestart], [
    known(1797940800), known(1796000000), known("1a2f-18c3d5e7a9b04c10"), known([]),
    known([{ commit: known("77e1"), version: known("49.1"), builtAt: known(1795334400), count: 1 }]), known(true),
  ]);
  assert.deepEqual(installationsOf(read), ["1a2f-18c3d5e7a9b04c10"]);
});

test("List: an older service does not say, which is never that there is none", () => {
  const [app] = appsService.list.read({ apps: [APP], sources: [] }).apps;
  for (const field of ["builtAt", "installedAt", "installation", "otherBranches", "openBuilds", "needsRestart"]) {
    assert.deepEqual(app[field], UNKNOWN, field);
  }
  assert.equal(installationsOf(app), undefined);
  // With an installation and still no word about other branches, the set is not known.
  assert.equal(installationsOf(appsService.list.read({ apps: [{ ...APP, installation: "i-1" }], sources: [] }).apps[0]), undefined);
});

test("List: two branches, and an installation that is not recorded", () => {
  const read = (fields) => appsService.list.read({ apps: [{ ...APP, installation: "i-stable", others: [], ...fields }], sources: [] }).apps[0];
  const beta = { branch: "beta", source: "flathub-beta", installation: "i-beta" };
  const two = read({ others: [beta] });
  assert.deepEqual(two.otherBranches.value, [{ branch: "beta", source: "flathub-beta", installation: { kind: "value", value: "i-beta" } }]);
  assert.deepEqual(installationsOf(two), ["i-stable", "i-beta"]);

  const unrecorded = read({ installation: undefined, installation_missing: "not-recorded", installed_missing: "not-recorded", date_missing: "not-known" });
  assert.deepEqual([unrecorded.installation, unrecorded.installedAt, unrecorded.builtAt], [
    { kind: "missing", reason: "not-recorded" }, { kind: "missing", reason: "not-recorded" }, { kind: "missing", reason: "not-known" },
  ]);
  assert.equal(installationsOf(unrecorded), undefined);
  // One of the set is missing: the whole is not known.
  const { installation, ...half } = beta;
  assert.equal(installationsOf(read({ others: [beta, { ...half, branch: "nightly", installation_missing: "not-recorded" }] })), undefined);

  // One installation claimed twice is no set.
  assert.equal(installationsOf(read({ others: [{ ...beta, installation: "i-stable" }] })), undefined);
  assert.equal(installationsOf(read({ others: [beta, { ...beta, branch: "nightly" }] })), undefined);
  // Nor is the set of a row that the list gave twice: the second's is not in it.
  const [first, ...rest] = appsService.list.read({
    apps: [{ ...APP, installation: "i-stable", others: [] }, { ...APP, installation: "i-beta", others: [] }, { ...APP, id: "org.example.Other", installation: "i-o", others: [] }], sources: [],
  }).apps;
  assert.deepEqual([first.installation.value, installationsOf(first), rest.map(installationsOf)], ["i-stable", undefined, [["i-o"]]]);

  const open = read({ running: true, open: [{ commit_missing: "not-known", version_missing: "a later reason", date_missing: "not-known", count: 2 }], restart_missing: "not-known" });
  assert.deepEqual([open.openBuilds.value, open.needsRestart], [[{ commit: UNKNOWN, version: UNKNOWN, builtAt: UNKNOWN, count: 2 }], UNKNOWN]);
  assert.throws(() => read({ others: {} }), /not a list/);
  assert.throws(() => read({ open: [{}] }), /not a whole number/);
});

const KEPT = {
  id: "org.example.Gone", name: "Gone", icon: "/home/ana/apps/org.example.Gone/icon.png", removed: 1798000000, has_data: "yes",
  branches: [{ branch: "stable", source: "flathub", installation: "i-1" }, { branch: "beta", source: "flathub-beta", installation: "i-2" }],
};

test("List: kept apps stand apart from installed ones, and unknown is not empty", () => {
  const read = (fields) => appsService.list.read({ apps: [APP], sources: [], ...fields });
  const known = (value) => ({ kind: "value", value });
  const whole = { kept_apps: "known", open_mark: "5e1f" };
  const { kept, keptLeftOut, apps } = read({ kept: [{ ...KEPT, running: false }], kept_left_out: 3, ...whole });
  assert.deepEqual(kept, known([{
    id: KEPT.id, name: known("Gone"), icon: known(KEPT.icon), removedAt: 1798000000, branches: KEPT.branches, hasData: true, isRunning: false,
  }]));
  assert.deepEqual([keptLeftOut, apps.map((app) => app.id)], [known(3), [APP.id]]);
  const none = read({ kept: [], kept_left_out: 0, ...whole });
  assert.deepEqual([none.kept, none.keptApps, none.keptLeftOut], [known([]), "known", known(0)]);
  // An index that was not read, or no word of it: empty is not "none", and the count is not known.
  for (const kept_apps of ["not-known", "a word of tomorrow", undefined]) {
    const empty = read({ kept: [], kept_left_out: 0, kept_apps });
    assert.deepEqual([empty.kept, empty.keptApps, empty.keptLeftOut], [UNKNOWN, "not-known", UNKNOWN], `${kept_apps}`);
    assert.equal(read({ kept: [KEPT], kept_apps }).kept.value.length, 1, "what was read is still shown");
  }
  // Seen open is open. Not seen is "no" only with a mark of what is open, and no field says neither.
  const running = (kept, mark) => read({ kept: [kept], ...mark }).kept.value[0].isRunning;
  for (const [field, marked, unmarked] of [[{ running: true }, true, true], [{ running: false }, false, undefined], [{}, undefined, undefined]]) {
    assert.deepEqual([running({ ...KEPT, ...field }, whole), running({ ...KEPT, ...field }, { open_mark_missing: "not-known" })], [marked, unmarked], JSON.stringify(field));
  }
  // A service without the fields.
  assert.deepEqual([read({}).kept, read({}).keptApps, read({}).keptLeftOut], [UNKNOWN, "not-known", UNKNOWN]);
  const { name, icon, ...bare } = KEPT;
  const [unnamed] = read({ kept: [{ ...bare, name_missing: "not-given", icon_missing: "not-given" }] }).kept.value;
  assert.deepEqual([unnamed.name, unnamed.icon], [{ kind: "missing", reason: "not-given" }, { kind: "missing", reason: "not-given" }]);
  for (const bad of [{ kept: {} }, { kept: [{ ...KEPT, removed: undefined }] }, { kept: [{ ...KEPT, branches: undefined }] }, { kept: [{ ...KEPT, branches: [{ branch: "stable", source: "s" }] }] }, { kept_left_out: -1, kept_apps: "known" }, { kept: [{ ...KEPT, running: "no" }] }]) {
    assert.throws(() => read(bad), JSON.stringify(bad));
  }
});

test("List: data is there, is not, or is not known, which is never that it is not", () => {
  for (const [has_data, expected] of [["yes", true], ["no", false], ["not-known", undefined], ["a word of tomorrow", undefined], [undefined, undefined]]) {
    const { apps, kept } = appsService.list.read({ apps: [{ ...APP, has_data }], kept: [{ ...KEPT, has_data }], sources: [] });
    assert.deepEqual([apps[0].hasData, kept.value[0].hasData], [expected, expected], `${has_data}`);
  }
});

test("List: what is not seen open is not \"not running\" while what is open cannot be told", () => {
  const read = (app, mark) => appsService.list.read({ apps: [{ ...APP, open: [], ...app }], sources: [], ...mark }).apps[0];
  const told = read({ running: false }, { open_mark: "5e1f" });
  assert.deepEqual([told.isRunning, told.openBuilds], [false, { kind: "value", value: [] }]);
  for (const mark of [{ open_mark_missing: "not-known" }, {}]) {
    const unseen = read({ running: false }, mark);
    assert.deepEqual([unseen.isRunning, unseen.openBuilds], [undefined, UNKNOWN]);
    // One that was seen open is open.
    const seen = read({ running: true, open: [{ count: 1 }] }, mark);
    assert.deepEqual([seen.isRunning, seen.openBuilds.value.length], [true, 1]);
  }
});

test("an app's own name and version come on one line, unturned and cut; a kept one's name too", () => {
  const long = `Two\nlines \u202Eturned ${"😀".repeat(300)}`;
  const { apps, kept } = appsService.list.read({ apps: [{ ...APP, name: long, version: long }], kept: [{ ...KEPT, name: long }], sources: [] });
  for (const { value } of [apps[0].name, apps[0].version, kept.value[0].name]) {
    assert.ok(value.startsWith("Two lines turned 😀"), value);
    assert.equal(Array.from(value).length, 200);
    assert.ok(value.isWellFormed());
  }
  // Nothing left of it is none.
  assert.deepEqual(appsService.list.read({ apps: [{ ...APP, name: "\u202E" }], sources: [] }).apps[0].name, UNKNOWN);
});

// One app read afresh (`readApp`), at the place an app looks for the service.
const INSTALLED_APP = { ...APP, running: false, installation: "i-1", others: [], open: [], has_data: "yes" };
const GONE = { ...KEPT, id: APP.id, has_data: "not-known" };
const SEEN = { image_apps: "known", kept_apps: "known", open_mark: "5e1f" };

/** The apps service at the place an app looks for it, until the test ends. */
async function service(t, onCall) {
  const fake = await startFakeService(appsService.list.service, onCall);
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  t.after(async () => {
    process.env.XDG_RUNTIME_DIR = before;
    await fake.stop();
  });
  return fake;
}

test("one app read afresh: installed, kept, in neither list, and failed, each in its own place", async (t) => {
  let reply;
  await service(t, (call) => {
    assert.deepEqual([call.method, call.parameters], ["Read", { id: APP.id }]);
    reply(call);
  });
  const read = (answer) => {
    reply = (call) => call.answer(answer);
    return readApp(APP.id);
  };
  const installed = await read({ app: INSTALLED_APP, ...SEEN });
  assert.deepEqual([installed.kind, installed.incomplete, installed.app.isRunning, installed.app.isInImage, installed.app.hasData, installed.app.installation.value],
    ["installed", [], false, false, true, "i-1"]);
  const kept = await read({ kept: GONE, ...SEEN });
  assert.deepEqual([kept.kind, kept.incomplete, kept.app.hasData, kept.app.branches], ["kept", [], undefined, GONE.branches]);
  // An older build of a removed app may still be open: "no" only with a mark of what is open.
  const isRunning = async (running, words) => (await read({ kept: { ...GONE, running }, ...words })).app.isRunning;
  assert.deepEqual([await isRunning(true, SEEN), await isRunning(false, SEEN), await isRunning(undefined, SEEN)], [true, false, undefined]);
  const unmarked = { ...SEEN, open_mark: undefined, open_mark_missing: "not-known" };
  assert.deepEqual([await isRunning(true, unmarked), await isRunning(false, unmarked)], [true, undefined]);
  assert.deepEqual((await read({ app: null, kept: GONE, ...SEEN })).kind, "kept");

  // What it could not see, and a service that does not say, is never "no".
  for (const words of [{}, { image_apps: "not-known", kept_apps: "not-known", open_mark_missing: "not-known" }]) {
    const { incomplete, app } = await read({ app: INSTALLED_APP, ...words });
    assert.deepEqual([incomplete, app.isInImage, app.isRunning, app.openBuilds.kind], [["image-apps", "kept-apps", "open-apps"], undefined, undefined, "missing"]);
  }
  for (const [word, gap] of [["image_apps", "image-apps"], ["kept_apps", "kept-apps"], ["open_mark", "open-apps"]]) {
    assert.deepEqual((await read({ app: INSTALLED_APP, ...SEEN, [word]: undefined })).incomplete, [gap]);
    assert.deepEqual((await read({ kept: GONE, ...SEEN, [word]: undefined })).incomplete, [gap]);
  }

  reply = (call) => call.fail("UnknownApp");
  assert.deepEqual(await readApp(APP.id), { kind: "neither" });
  const failed = async () => {
    const { kind, result } = await readApp(APP.id);
    return [kind, result.kind, result.error ?? result.reason];
  };
  reply = (call) => call.fail("Failed");
  assert.deepEqual(await failed(), ["failed", "failed", "com.rougeos.Apps.Failed"]);
  for (const answer of [{}, { app: INSTALLED_APP, kept: GONE }]) {
    reply = (call) => call.answer(answer);
    assert.deepEqual(await failed(), ["failed", "unknown", "unreadable"], JSON.stringify(answer));
  }
  delete process.env.XDG_RUNTIME_DIR;
  assert.deepEqual(await failed(), ["failed", "notSent", "noService"]);
});

// What an app gets, as the service answers for the three apps of os/tests/flatpak-would-get.
const permission = (kind, name, level) => ({ kind, name, ...(level && { level }) });
const NETWORK = permission("share", "network"), SOUND = permission("socket", "pulseaudio"), WAYLAND = permission("socket", "wayland");
const DRI = permission("device", "dri"), ALL_DEVICES = permission("device", "all");
const given = (...whats) => whats.map((what) => ({ what, from: "app", asked: true }));
const EVERY_APP = { what: permission("folder", "~/user", "write"), from: "image", asked: false };
const WOULD_GET = {
  all: { gets: [...given(NETWORK, SOUND, WAYLAND, DRI), EVERY_APP], refused: [] },
  part: { gets: [...given(NETWORK, WAYLAND, DRI), EVERY_APP], refused: [{ what: ALL_DEVICES, part: [DRI] }] },
  none: {
    gets: [EVERY_APP],
    refused: [permission("socket", "session-bus"), permission("folder", "host", "write"), permission("session_name", "org.freedesktop.Flatpak", "talk")]
      .map((what) => ({ what, part: [] })),
  },
};

test("what an app gets: all, a part or none of what it asks, and what an installed one has now", async (t) => {
  const answers = { "org.example.All": WOULD_GET.all, "org.example.Part": WOULD_GET.part, "org.example.None": WOULD_GET.none };
  const fake = await answering(t, (call) => {
    const { id } = call.parameters;
    if (call.method === "Access") return call.answer({ id, place: "account", source: "test", branch: "stable", commit: "old", access: { gets: [...given(NETWORK, WAYLAND, ALL_DEVICES), EVERY_APP], refused: [] } });
    call.answer({ id, source: "test", branch: "stable", name: "Test", developer_missing: "not-listed", version_missing: "not-given", commit: "new", download: 1, disk: 2, brings: [], can: "yes", permissions: answers[id] });
  });
  const look = async (id) => (await callService(fake.at(appsService.look), { id, source: "test" })).value;
  const names = (list) => list.map(({ what }) => what.name);
  const all = (await look("org.example.All")).permissions.value;
  assert.deepEqual([names(all.gets), all.refused], [["network", "pulseaudio", "wayland", "dri", "~/user"], []]);
  assert.deepEqual(all.gets.at(-1), { what: { kind: "folder", name: "~/user", level: "write", onlyIf: [] }, from: "image", isAsked: false });

  const offered = await look("org.example.Part"), dri = { kind: "device", name: "dri", level: undefined, onlyIf: [] };
  assert.deepEqual(offered.permissions.value.refused, [{ what: { ...dri, name: "all" }, part: [dri] }]);
  // Installed, and granted all devices: another build, and nothing refused.
  const installed = (await callService(fake.at(appsService.access), { id: "org.example.Part" })).value;
  assert.deepEqual([offered.commit, installed.commit, installed.source, installed.place], ["new", "old", "test", "account"]);
  assert.deepEqual([names(installed.access.value.gets), installed.access.value.refused], [["network", "wayland", "all", "~/user"], []]);

  const none = (await look("org.example.None")).permissions.value;
  assert.deepEqual(none.refused.map(({ what, part }) => [what.kind, what.name, what.level, part.length]),
    [["socket", "session-bus", undefined, 0], ["folder", "host", "write", 0], ["session_name", "org.freedesktop.Flatpak", "talk", 0]]);
  assert.ok(!none.gets.some((g) => g.isAsked));
});

const INSTALLED = { id: "a", place: "account", source: "s", branch: "stable", commit: "c" };

test("Access: first start, declared words and the report can each be known on their own", () => {
  const read = (fields) => appsService.access.read({ ...INSTALLED, ...fields });
  const access = { gets: [], refused: [] };
  const known = (value) => ({ kind: "value", value });
  const missing = (reason) => ({ kind: "missing", reason });
  const asks = ["notifications", "files", "another-word"];
  assert.deepEqual(read({ access_missing: "rules-not-readable", first_start: true, asks }), {
    ...INSTALLED, access: missing("rules-not-readable"), isFirstStart: known(true), asks: known(asks),
  });
  assert.deepEqual(read({ access, first_start_missing: "answers-not-readable", asks }), {
    ...INSTALLED, access: known(access), isFirstStart: missing("answers-not-readable"), asks: known(asks),
  });
  assert.deepEqual(read({ access_missing: "answers-not-readable", first_start: false, asks_missing: "not-readable" }), {
    ...INSTALLED, access: missing("answers-not-readable"), isFirstStart: known(false), asks: missing("not-readable"),
  });
  assert.deepEqual(read({ access, first_start: true, asks: [] }), {
    ...INSTALLED, access: known(access), isFirstStart: known(true), asks: known([]),
  });
  assert.deepEqual(read({ access }), { ...INSTALLED, access: known(access), isFirstStart: UNKNOWN, asks: UNKNOWN });
  for (const fields of [{}, { first_start_missing: "later" }]) {
    assert.deepEqual(read({ access, asks, ...fields }).isFirstStart, UNKNOWN);
  }
  for (const fields of [{}, { asks_missing: "later" }]) {
    assert.deepEqual(read({ access, first_start: true, ...fields }).asks, UNKNOWN);
  }
});

test("Access: a malformed or conflicting first start or declaration list is no answer", async (t) => {
  let fields;
  const fake = await answering(t, (call) => call.answer({ ...INSTALLED, first_start: true, asks: ["files"], ...fields }));
  for (fields of [
    { first_start: "true" }, { first_start: 1 }, { first_start: null }, { first_start_missing: "answers-not-readable" },
    { asks: "files" }, { asks: null }, { asks: ["files", 1] }, { asks: [""] }, { asks: [" "] }, { asks_missing: "not-readable" },
    { first_start: undefined, first_start_missing: false }, { asks: undefined, asks_missing: [] }, { access_missing: null },
    { access: { gets: [], refused: [] }, access_missing: "not-readable" },
  ]) {
    assert.deepEqual(await callService(fake.at(appsService.access), { id: INSTALLED.id }),
      { kind: "unknown", reason: "unreadable" }, JSON.stringify(fields));
  }
});

const ABOUT = { id: APP.id, name: APP.name, name_from: "source", source: APP.source, title: SOURCE.title,
  maker: "confirmed", publisher: "example.org/maps", running: false };

test("About: a name and where it came from, independently of who was confirmed", () => {
  const read = (fields) => appsService.about.read({ ...ABOUT, ...fields });
  assert.deepEqual(read({}), {
    id: APP.id, name: { kind: "value", value: { text: APP.name, from: "source" } },
    source: APP.source, title: { kind: "value", value: SOURCE.title },
    maker: "confirmed", publisher: ABOUT.publisher, isPackagedBySource: undefined, isRunning: false, reasons: [],
  });
  const reasons = [{ word: "microphone", text: "To join calls" }];
  assert.deepEqual(read({ reasons }).reasons, reasons);
  for (const maker of ["ours", "confirmed", "not_confirmed", "later"]) {
    for (const name_from of ["source", "app", "later"]) {
      const about = read({ maker, name_from });
      assert.deepEqual(about.name.value, { text: APP.name, from: name_from === "later" ? "not-known" : name_from });
      assert.equal(about.maker, maker === "later" ? "not_confirmed" : maker);
      assert.equal(about.publisher, maker === "confirmed" ? ABOUT.publisher : undefined);
    }
  }
  for (const isPackaged of [true, false]) {
    assert.equal(read({ is_packaged_by_source: isPackaged }).isPackagedBySource, isPackaged);
    assert.equal(read({ maker: "not_confirmed", is_packaged_by_source: isPackaged }).isPackagedBySource, undefined);
  }
  const without = read({ name: undefined, name_from: undefined, name_missing: "not-given",
    title: undefined, title_missing: "unknown-source", publisher: undefined });
  assert.deepEqual(without.name, { kind: "missing", reason: "not-given" });
  assert.deepEqual(without.title, { kind: "missing", reason: "unknown-source" });
  assert.equal(without.maker, "confirmed");
  assert.equal(without.publisher, undefined);
  for (const bad of [
    { name: undefined }, { name_from: undefined }, { name_from: false }, { name_missing: "not-given" },
    { title_missing: "unknown-source" }, { maker: null }, { publisher: 1 }, { is_packaged_by_source: "yes" }, { running: 1 },
    { reasons: "To join calls" }, { reasons: [{ word: "microphone" }] },
  ]) assert.throws(() => read(bad));
});

test("About: allow a twenty second catalogue read and stop waiting when the page closes", async (t) => {
  const { promise, resolve } = Promise.withResolvers();
  const fake = await answering(t, resolve);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const controller = new AbortController();
  const reading = callService(fake.at(appsService.about), { id: APP.id }, { signal: controller.signal });
  const call = await promise;
  assert.equal(call.method, "About");
  assert.deepEqual(call.parameters, { id: APP.id });
  t.mock.timers.tick(20_000);
  controller.abort();
  assert.deepEqual(await reading, { kind: "unknown", reason: "stopped" });
  await call.left;
});

test("what an app gets: asked for nothing, not known, and words of a later service", () => {
  const read = (permissions) => appsService.access.read({ id: "a", place: "image", source: "s", branch: "stable", commit: "c", ...permissions }).access;
  // Asked for just what every app has, it is not an app that asked for nothing.
  const isAnythingAsked = ({ value }) => value.refused.length > 0 || value.gets.some((g) => g.isAsked);
  assert.equal(isAnythingAsked(read({ access: { gets: [EVERY_APP], refused: [] } })), false);
  assert.equal(isAnythingAsked(read({ access: { gets: [{ ...EVERY_APP, asked: true }], refused: [] } })), true);
  assert.deepEqual(read({ access: { gets: [], refused: [] } }), { kind: "value", value: { gets: [], refused: [] } });
  for (const reason of ["not-readable", "rules-not-readable", "too-many"]) assert.deepEqual(read({ access_missing: reason }), { kind: "missing", reason });
  assert.deepEqual(read({ access_missing: "a later reason" }), { kind: "missing", reason: "not-known" });
  // Nothing is left out: another kind keeps its name and level, another level and condition are as they came.
  const later = { gets: [
    { what: { kind: "camera", name: "front", level: "brief" }, from: "elsewhere", asked: true },
    { what: { kind: "folder", name: "~/x", level: "append", only_if: ["!has-moon"] }, from: "app", asked: true },
  ], refused: [] };
  assert.deepEqual(read({ access: later }).value.gets, [
    { what: { kind: "unknown", name: "front", level: "brief", onlyIf: [] }, from: "not-known", isAsked: true },
    { what: { kind: "folder", name: "~/x", level: "append", onlyIf: ["!has-moon"] }, from: "app", isAsked: true },
  ]);
  for (const bad of [{}, { gets: [] }, { gets: [{ what: { kind: "share" }, from: "app", asked: true }], refused: [] }, { gets: [{ ...EVERY_APP, asked: undefined }], refused: [] }, { gets: [], refused: [{ what: DRI }] }]) {
    assert.throws(() => read({ access: bad }), JSON.stringify(bad));
  }
});

test("Refresh: the page's example, step by step, and an error in place of the end", async (t) => {
  let isOffline = false;
  const fake = await answering(t, (call) => {
    assert.deepEqual([call.method, call.parameters, call.isFollowed], ["Refresh", { source: "flathub" }, true]);
    call.progress({ step: "asking" });
    if (isOffline) return call.fail("Offline");
    call.progress({ step: "fetching", percent: 12 });
    call.progress({ step: "a later step" });
    call.answer({ step: "done", changed: true });
  });
  const steps = [];
  const follow = () => followService(fake.at(appsService.refresh), { source: "flathub" }, { onProgress: (step) => steps.push(step) });
  assert.deepEqual(await follow(), { kind: "done", value: { step: "done", hasChanged: true } });
  assert.deepEqual(steps, [{ step: "asking" }, { step: "fetching", percent: 12 }, { step: "not-known" }]);
  isOffline = true;
  const result = await follow();
  assert.deepEqual([result.kind, appsServiceError(result.error)], ["failed", "Offline"]);
  assert.equal(appsServiceError("org.varlink.service.MethodNotFound"), "Failed");
});

test("a service that knows only the former name is asked by it, once, and its errors are the same", async (t) => {
  const { interface: name, formerInterface, socket } = appsService.list.service;
  const lines = [];
  const former = await startFakeService({ interface: formerInterface, socket }, (call) => {
    lines.push([call.method, call.parameters]);
    if (call.method === "List") return call.answer({ apps: [APP], sources: [] });
    if (call.method === "Look") return call.fail("UnknownApp");
    call.progress({ step: "asking" });
    call.answer({ step: "done", changed: false });
  });
  t.after(() => former.stop());
  assert.equal((await callService(former.at(appsService.list), {})).value.apps[0].id, APP.id);
  const looked = await callService(former.at(appsService.look), { id: "a", source: "s" });
  assert.deepEqual([looked.error, appsServiceError(looked.error)], [`${formerInterface}.UnknownApp`, "UnknownApp"]);
  const steps = [];
  assert.deepEqual(await followService(former.at(appsService.refresh), { source: "s" }, { onProgress: ({ step }) => steps.push(step) }),
    { kind: "done", value: { step: "done", hasChanged: false } });
  assert.deepEqual(steps, ["asking"]);
  assert.deepEqual(lines, [["List", {}], ["Look", { id: "a", source: "s" }], ["Refresh", { source: "s" }]]);

  // One that knows the name is asked once, whatever it answers.
  const fake = await answering(t, (call) => call.fail("Offline"));
  const result = await callService(fake.at(appsService.list), {});
  assert.deepEqual([result.error, appsServiceError(result.error), fake.calls], [`${name}.Offline`, "Offline", ["List"]]);
});

const JOB = { job: "18c3d5e7a9b04c10-4", kind: "install", id: "org.gnome.Maps", source: "flathub", by: "person", step: "downloading", percent: 41 };
const jobOf = (fields) => appsService.watch.read({ jobs: [{ ...JOB, ...fields }], updates: "on" }).jobs[0];

test("Watch: the page's example, as it is followed", async (t) => {
  const done = { job: "18c3d5e7a9b04c10-3", kind: "update", id: "org.gimp.GIMP", source: "flathub", by: "itself", step: "done", changed: true, restart: true };
  const answer = { jobs: [JOB, done], updates: "on", open_mark: "5e1f", sources_mark: "5e88" };
  const fake = await answering(t, (call) => {
    assert.deepEqual([call.method, call.parameters, call.isFollowed], ["Watch", {}, true]);
    call.progress(answer);
    call.progress(answer);
    call.close();
  });
  const lists = [];
  // It has no last answer: it ends when the service goes.
  assert.deepEqual(await followService(fake.at(appsService.watch), {}, { onProgress: (list) => lists.push(list) }), { kind: "unknown", reason: "closed" });
  assert.equal(lists.length, 2);
  assert.deepEqual(lists[0], {
    jobs: [
      { job: JOB.job, kind: "install", appId: { kind: "value", value: JOB.id }, source: "flathub", by: "person", step: "downloading", percent: 41 },
      { job: done.job, kind: "update", appId: { kind: "value", value: done.id }, source: "flathub", by: "itself", step: "done", hasChanged: true, needsRestart: true },
    ],
    updates: { kind: "value", value: "on" },
    openMark: { kind: "value", value: "5e1f" },
    sourcesMark: { kind: "value", value: "5e88" },
  });
});

test("Watch: no mark of what is open reads as not known", () => {
  const mark = (fields) => appsService.watch.read({ jobs: [], updates: "on", ...fields }).openMark;
  assert.deepEqual(mark({ open_mark_missing: "not-known" }), UNKNOWN);
  assert.deepEqual(mark({ open_mark_missing: "a word of tomorrow" }), UNKNOWN);
  // A service older than the mark says neither.
  assert.deepEqual(mark({}), UNKNOWN);
});

test("jobs: words of a later service, a job that waits again, and what breaks the contract", () => {
  const later = jobOf({ kind: "move", step: "checking", by: "a timer", new_field: 1 });
  assert.deepEqual([later.kind, later.step, later.by], ["not-known", "not-known", "person"]);
  const all = jobOf({ kind: "update_all", id: undefined, source: undefined, id_missing: "many" });
  assert.deepEqual([all.kind, all.appId, all.source], ["updateAll", { kind: "missing", reason: "many" }, undefined]);
  assert.deepEqual(jobOf({ id: undefined, id_missing: "shared" }).appId, { kind: "missing", reason: "shared" });
  assert.deepEqual(jobOf({ id: undefined, id_missing: "several" }).appId, { kind: "missing", reason: "not-known" });

  // A removal made again, as the service writes it: done, about an app, and no source.
  const again = jobOf({ kind: "remove", source: undefined, step: "done", percent: undefined, changed: false, restart: false });
  assert.deepEqual([again.appId.value, again.source, again.step, again.hasChanged], [JOB.id, undefined, "done", false]);

  // Downloading, waiting again, and from the start: no percent while it waits.
  assert.deepEqual([jobOf({ by: "itself" }), jobOf({ by: "itself", step: "waiting", percent: undefined }), jobOf({ by: "itself", percent: 0 })]
    .map((job) => [job.step, job.percent]), [["downloading", 41], ["waiting", undefined], ["downloading", 0]]);
  assert.ok(!("percent" in jobOf({ step: "installing" })), "a percent only while it downloads");
  // Another source asked for the framework, only while it prepares.
  assert.deepEqual(["fedora", undefined].map((waits_for) => jobOf({ step: "preparing", percent: undefined, waits_for }).waitsFor), ["fedora", undefined]);
  assert.ok(!("waitsFor" in jobOf({ waits_for: "fedora" })), "nothing to wait for once it downloads");
  assert.ok(!("error" in jobOf({ step: "cancelled", error: "Offline" })), "an error only when it failed");

  const failed = (fields) => jobOf({ step: "failed", percent: undefined, ...fields });
  assert.equal(failed({ error: "Changed" }).error, "Changed");
  assert.equal(failed({ error: "SomethingNew" }).error, "Failed");
  for (const too_old of ["app", "framework"]) assert.deepEqual([failed({ error: "NoFramework", too_old }).error, failed({ error: "NoFramework", too_old }).tooOld], ["NoFramework", too_old]);
  assert.equal(failed({ error: "NoFramework", too_old: "both" }).tooOld, "not-known");

  for (const percent of [undefined, -1, 101]) assert.throws(() => jobOf({ percent }), `${percent}`);
  for (const bad of [{ job: undefined }, { step: undefined }, { kind: undefined }, { by: undefined }, { step: "done" }, { step: "done", changed: true }, { step: "failed" }, { step: "failed", error: "NoFramework" }]) {
    assert.throws(() => jobOf(bad), JSON.stringify(bad));
  }
  assert.throws(() => appsService.watch.read({ updates: "on" }), "no list");
});

test("the switch: on, off, what cannot be read, and a word of tomorrow", () => {
  for (const read of [(o) => appsService.setUpdates.read(o).updates, (o) => appsService.watch.read({ jobs: [], ...o }).updates]) {
    for (const updates of ["on", "off"]) assert.deepEqual(read({ updates }), { kind: "value", value: updates });
    assert.deepEqual(read({ updates_missing: "not-readable" }), { kind: "missing", reason: "not-readable" });
    assert.deepEqual(read({ updates: "weekly" }), { kind: "missing", reason: "not-known" });
    assert.deepEqual(read({}), { kind: "missing", reason: "not-known" });
    assert.throws(() => read({ updates: "on", updates_missing: "not-readable" }));
  }
});

test("what changes something: the call as the service takes it, its job, and its errors", async (t) => {
  const lines = [];
  const fake = await answering(t, (call) => {
    lines.push([call.method, call.parameters]);
    if (call.method === "Cancel") return call.fail("TooLate");
    if (call.method === "SetUpdates") return call.answer({ updates: "off" });
    call.answer({ job: "18c3d5e7a9b04c10-4" });
  });
  const ask = (name, parameters) => callService(fake.at(appsService[name]), parameters);
  const started = { kind: "done", value: { job: "18c3d5e7a9b04c10-4" } };
  const calls = [
    ["install", "Install", { id: "org.gnome.Maps", source: "flathub", commit: "9e02" }],
    ["update", "Update", { id: "org.gnome.Maps" }],
    ["updateAll", "UpdateAll", {}],
    ["remove", "Remove", { id: "org.gnome.Maps", installations: ["i-stable", "i-beta"] }],
  ];
  for (const [name, , parameters] of calls) assert.deepEqual(await ask(name, parameters), started);
  const cancelled = await ask("cancel", { job: "1-1" });
  assert.deepEqual([cancelled.kind, appsServiceError(cancelled.error)], ["failed", "TooLate"]);
  assert.deepEqual((await ask("setUpdates", { on: false })).value, { updates: { kind: "value", value: "off" } });
  assert.deepEqual(lines, [...calls.map(([, method, parameters]) => [method, parameters]), ["Cancel", { job: "1-1" }], ["SetUpdates", { on: false }]]);
});

//
// Against the interface file.
//

const SERVICE = new URL("../../../../os/", import.meta.url);
const OWN = readFileSync(new URL(`services/apps/${appsService.list.service.interface}.varlink`, SERVICE), "utf8");
// The base's file says `catalogue_fetch` from image 32 on (branch base/store-installs, T516). Until
// that is on this branch, these tests hold our readers to the copy of it beside them. Once it is, they
// read the base's own: then delete apps-next.varlink, NEXT, isBehind and the test of the copy.
const NEXT = readFileSync(new URL("apps-next.varlink", import.meta.url), "utf8");
const isBehind = !OWN.includes("catalogue_fetch");
const INTERFACE = isBehind ? NEXT : OWN;

test("the copy of the interface file is the base's", { skip: isBehind && "the base's file of image 32 is not on this branch yet" }, () => {
  assert.equal(NEXT, OWN);
});

test("the readers and the interface file name the same fields, words and errors", () => {
  const { name, types, methods, errors } = readInterface(INTERFACE);
  const read = new Set(), declared = new Set();

  /** An answer of `type`, that notes in `read` each field looked at. `pick` chooses the word of the
   *  enumeration at a path, and whether an optional field is there. */
  const make = (type, path, pick) => {
    if (type.optional) return make(type.optional, path, pick);
    if (type.list) return [make(type.list, path, pick)];
    if (pick.words[path] !== undefined && !type.fields) return pick.words[path];
    if (type.words) return type.words[0];
    if (type.fields) {
      const o = {};
      for (const [name, field] of Object.entries(type.fields)) {
        const here = `${path}.${name}`;
        declared.add(here);
        const isReason = name.endsWith("_missing");
        if (field.optional && (isReason ? !pick.isMissing : pick.isMissing)) continue;
        o[name] = isReason ? pick.words[here] ?? "a word of tomorrow" : make(field, here, pick);
      }
      return new Proxy(o, { get: (_, key) => { if (typeof key === "string") read.add(`${path}.${key}`); return o[key]; } });
    }
    if (path === "List.image_apps") return pick.words[path] ?? "known";
    if (path.endsWith(".has_data")) return "yes";
    if (path.endsWith(".catalogue_fetch")) return "fetching";
    if (path.endsWith(".kept_apps")) return "known";
    return { string: "text", int: 7, bool: true, object: {} }[type.name] ?? make(types[type.name], path, pick);
  };
  const enumerations = (type, path) => type.optional || type.list ? enumerations(type.optional ?? type.list, path)
    : type.words ? [[path, type.words]]
    : type.fields ? Object.entries(type.fields).flatMap(([name, f]) => enumerations(f, `${path}.${name}`))
    : types[type.name] ? enumerations(types[type.name], path) : [];
  const reasons = (type, path) => type.optional || type.list ? reasons(type.optional ?? type.list, path)
    : type.fields ? Object.entries(type.fields).flatMap(([name, f]) => name.endsWith("_missing") ? [[`${path}.${name}`, f.above.match(/[a-z]+(-[a-z]+)+/g)]] : reasons(f, `${path}.${name}`))
    : types[type.name] ? reasons(types[type.name], path) : [];
  const says = (value, word) => JSON.stringify(value).includes(`"${word}"`);

  // An interface file from before the records of removed apps (T770) does not have these yet, and
  // one of their first drafts not the later ones. Once it has one, it is held to it.
  const isOlder = !methods.List.answer.fields.kept;
  const later = [
    ...(isOlder ? ["List.apps.has_data", "List.kept", "List.kept_left_out"] : []),
    ...(methods.List.answer.fields.kept_apps ? [] : ["List.kept_apps"]),
    ...(types.Kept?.fields.running ? [] : ["List.kept.running", "Read.kept.running"]),
    ...(methods.Read?.answer.fields.image_apps ? [] : ["Read.image_apps", "Read.kept_apps", "Read.open_mark", "Read.open_mark_missing"]),
  ];
  // `catalogue_fetch` has no `_missing` beside it: its words are in its own comment.
  const fetches = types.Source.fields.catalogue_fetch.above.replace(/\([^)]*\)/g, "").split(":")[1].split(".")[0].split(/,| or /).map((w) => w.trim());
  assert.deepEqual(fetches, ["fetching", "offline", "failed", "metered"]);
  for (const catalogue_fetch of fetches) {
    assert.equal(appsService.list.read({ apps: [], sources: [{ ...SOURCE, catalogue_fetch }] }).sources[0].catalogueFetch, catalogue_fetch);
  }
  // Software is not told the person's answers: nothing that an app must tell apart from not known.
  const untold = { "Access.first_start_missing": "not-for-you" };
  // Their words are not in a `_missing` field's comment as the others are: without a hyphen.
  const plain = { "Watch.jobs.id_missing": ["many", "shared"] };
  for (const method of Object.values(appsService)) {
    if (method === appsService.read && !methods.Read) continue;
    const { answer } = methods[method.method];
    const ask = (pick) => {
      const of = (type) => method.read(make(type, method.method, { isMissing: false, words: {}, ...pick }));
      // `Read` answers with one of its two: each in turn.
      if (method === appsService.read) {
        const { app, kept, ...rest } = answer.fields;
        return [of({ fields: { app: app.optional, ...rest } }), of({ fields: { kept: kept.optional, ...rest } })];
      }
      const value = of(answer);
      if (!isOlder || method !== appsService.list) return value;
      const { kept, keptApps, keptLeftOut, ...rest } = value;
      return rest;
    };
    ask({});
    for (const [path, words] of enumerations(answer, method.method)) {
      for (const word of words) {
        // A source's state is a yes or no here, and `update_all` has the name of its method; every
        // other word comes through as it is.
        // `too_old` is read only of a job that failed with NoFramework.
        const failed = path === "Watch.jobs.too_old" ? { "Watch.jobs.step": "failed", "Watch.jobs.error": "NoFramework" } : {};
        const value = ask({ words: { ...failed, [path]: word } });
        if (path === "List.sources.state") assert.equal(value.sources[0].isOn, word === "on");
        else assert.ok(says(value, word === "update_all" ? "updateAll" : word) && !says(value, "not-known"), `${path}: ${word}`);
      }
    }
    // The others' optional fields go by a step, not by a reason, or they have none.
    if (![appsService.list, appsService.read, appsService.look, appsService.access, appsService.about, appsService.watch, appsService.setUpdates].includes(method)) continue;
    if (method === appsService.list) {
      for (const word of ["known", "not-known"]) assert.equal(ask({ words: { "List.image_apps": word } }).imageApps, word);
    }
    const all = reasons(answer, method.method);
    assert.ok(all.length > 0);
    for (const [path, words] of all) {
      if (plain[path]) for (const word of plain[path]) assert.ok(methods[method.method].answer && says(ask({ isMissing: true, words: { [path]: word } }), word), `${path}: ${word}`);
      for (const word of words ?? []) {
        if (untold[path] === word) assert.deepEqual(ask({ isMissing: true, words: { [path]: word } }).isFirstStart, UNKNOWN);
        else assert.ok(says(ask({ isMissing: true, words: { [path]: word } }), word), `${path}: ${word}`);
      }
    }
  }
  // What only a NoFramework failure has.
  appsService.watch.read(make(methods.Watch.answer, "Watch", { words: { "Watch.jobs.step": "failed", "Watch.jobs.error": "NoFramework" } }));
  assert.deepEqual([...declared].filter((f) => !read.has(f)), [], "fields of the file that are not read");
  assert.deepEqual([...read].filter((f) => !declared.has(f) && !later.includes(f)), [], "fields read that the file does not have");
  for (const [name, parameters] of [
    ["List", []], ["Look", ["id", "source"]], ["Access", ["id"]], ["About", ["id"]], ["Refresh", ["source"]], ["Watch", []],
    ...(methods.Read ? [["Read", ["id"]]] : []),
    ["Install", ["id", "source", "commit"]],
    ["Update", ["id", "installations"]], ["UpdateAll", []], ["Remove", ["id", "installations"]], ["Cancel", ["job"]], ["SetUpdates", ["on"]],
  ]) {
    assert.deepEqual(Object.keys(methods[name].parameters.fields), parameters, `${name}'s parameters`);
  }
  for (const error of errors) assert.equal(appsServiceError(`${name}.${error}`), error);
});

test("the answers recorded from the service are read whole", () => {
  const folder = new URL("tests/apps-service-answers/", SERVICE);
  const files = readdirSync(folder).filter((file) => file.endsWith(".json"));
  const asked = new Set();
  for (const file of files) {
    // Settings() answers as SetUpdates does; no app asks it, as Watch has the switch.
    const method = /^set(tings|-updates)\./.test(file) ? appsService.setUpdates : appsService[file.match(/^[a-z]+/)[0]];
    assert.ok(method, `${file}: of which method`);
    asked.add(method);
    for (const { parameters, error } of JSON.parse(readFileSync(new URL(file, folder), "utf8"))) {
      if (error !== undefined) {
        assert.equal(`${method.service.interface}.${appsServiceError(error)}`, error, file);
        continue;
      }
      // Only what the service itself does not know is read as not known.
      const isUnknown = JSON.stringify(parameters).includes('"not-known"');
      let value = method.read(parameters);
      // A recording from before the records of removed apps (T770) says nothing of the kept ones.
      if (method === appsService.list && parameters.kept_apps === undefined) {
        const { kept, keptApps, keptLeftOut, ...rest } = value;
        value = rest;
      }
      assert.equal(JSON.stringify(value).includes('"not-known"'), isUnknown, file);
    }
  }
  // Update and UpdateAll answer as Install does, and none of theirs is recorded.
  // Nor is one of Read yet.
  assert.deepEqual(Object.keys(appsService).filter((name) => !asked.has(appsService[name]) && name !== "read"), ["update", "updateAll"], "a method without a recorded answer");
});
