// The apps service's answers as an app reads them (src/appsService.ts): the examples of the
// service's page, what is left out with its reason, and what a later service may add, over the
// socket of the package's fake; then the readers against the service's own interface file, so that a
// field, a word or an error that changes there is seen here. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { appsService, appsServiceError } from "../src/appsService.ts";
import { callService, followService } from "../src/serviceCall.ts";
import { startFakeService } from "../src/testing.ts";

const APP = {
  id: "org.gnome.Maps", name: "Maps", version: "49.2", source: "flathub", commit: "5c1f", disk: 12582912,
  place: "account", in_image: false, running: true, update: true,
};
const SOURCE = {
  name: "flathub", title: "Flathub", ours: false, state: "on",
  catalogue: { path: "/home/ana/config/flatpak/appstream/flathub/x86_64/active", asked: 1798027200 },
};

async function answering(t, onCall) {
  const fake = await startFakeService(appsService.list.service, onCall);
  t.after(() => fake.stop());
  return fake;
}

test("List: the page's example", async (t) => {
  const fake = await answering(t, (call) => call.answer({ apps: [APP], shared_disk: 2469606195, sources: [SOURCE] }));
  const { kind, value } = await callService(fake.at(appsService.list), {});
  assert.equal(kind, "done");
  assert.deepEqual(value, {
    apps: [{
      id: "org.gnome.Maps", name: { kind: "value", value: "Maps" }, version: { kind: "value", value: "49.2" }, source: "flathub", commit: "5c1f",
      disk: 12582912, place: "account", isInImage: false, isRunning: true, hasUpdate: { kind: "value", value: true },
    }],
    sharedDisk: { kind: "value", value: 2469606195 },
    sources: [{
      name: "flathub", title: "Flathub", isOurs: false, isOn: true,
      catalogue: { kind: "value", value: { path: SOURCE.catalogue.path, askedAt: 1798027200 } },
    }],
  });
  assert.deepEqual(fake.calls, ["List"]);
});

test("List: no apps is an empty list, and what is left out says why", () => {
  const { read } = appsService.list;
  assert.deepEqual(read({ apps: [], shared_disk_missing: "not-measured", sources: [] }),
    { apps: [], sharedDisk: { kind: "missing", reason: "not-measured" }, sources: [] });
  const { name, version, update, ...rest } = APP;
  const [app] = read({ apps: [{ ...rest, name_missing: "not-given", version_missing: "a later reason", update_missing: "never-asked", new_field: 1 }], sources: [] }).apps;
  assert.deepEqual([app.name, app.version, app.hasUpdate], [
    { kind: "missing", reason: "not-given" }, { kind: "missing", reason: "not-known" }, { kind: "missing", reason: "never-asked" },
  ]);
  const { catalogue, ...source } = SOURCE;
  assert.deepEqual(read({ apps: [], sources: [{ ...source, state: "off", catalogue_missing: "never-fetched" }] }).sources[0],
    { name: "flathub", title: "Flathub", isOurs: false, isOn: false, catalogue: { kind: "missing", reason: "never-fetched" } });
});

test("List: an answer without what the page promises is no answer", () => {
  const { read } = appsService.list;
  for (const bad of [null, [], {}, { apps: [] }, { apps: [{ ...APP, id: undefined }], sources: [] }, { apps: [{ ...APP, place: "moon" }], sources: [] }, { apps: [{ ...APP, disk: "12" }], sources: [] }]) {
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
    id: "org.gnome.Maps", source: "flathub", name: "Maps", developer: "The GNOME Project", commit: "9e02", download: 3145728, disk: 12582912,
    brings: [{ id: "org.gnome.Platform.Locale", branch: "49", download: 356515840, disk: 1181116006, partial: true }],
    can: "yes", permissions_missing: "not-yet",
  };
  assert.deepEqual(read(answer), {
    id: "org.gnome.Maps", source: "flathub", name: { kind: "value", value: "Maps" }, developer: { kind: "value", value: "The GNOME Project" }, commit: "9e02",
    download: 3145728, disk: 12582912,
    brings: [{ id: "org.gnome.Platform.Locale", branch: "49", download: 356515840, disk: 1181116006, isPartial: true }],
    can: "yes",
  });
  assert.equal(read({ ...answer, can: "SomethingNew" }).can, "not-known");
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

//
// Against the interface file.
//

const FILE = new URL("../../../../os/services/apps/io.rouge.Apps.varlink", import.meta.url);

/** The parts of an interface in Varlink's language that these tests need: its types, its methods'
 *  parameters and answers, its errors. A field keeps the comment right above it, where the fixed
 *  words of a `_missing` field are. */
function readInterface(text) {
  const tokens = [...text.matchAll(/#[^\n]*|->|\[\]|[?:(),]|[\w.]+/g)].map((m) => m[0]);
  let at = 0, comment = "";
  const peek = () => {
    while (tokens[at]?.startsWith("#")) comment += `${tokens[at++].slice(1)} `;
    return tokens[at];
  };
  const next = (want) => {
    const token = peek();
    if (want !== undefined) assert.equal(token, want);
    at++;
    return token;
  };
  const type = () => {
    const token = next();
    if (token === "?") return { optional: type() };
    if (token === "[]") return { list: type() };
    return token === "(" ? group() : { name: token };
  };
  // Fields or, with no type after the first name, the words of an enumeration.
  const group = () => {
    const fields = {}, words = [];
    comment = "";
    while (peek() !== ")") {
      const above = comment, name = next();
      comment = "";
      if (peek() === ":") {
        next();
        fields[name] = { ...type(), above };
      } else words.push(name);
      if (peek() === ",") next();
    }
    next(")");
    return words.length > 0 ? { words } : { fields };
  };
  const it = { types: {}, methods: {}, errors: [] };
  while (peek() !== undefined) {
    const kind = next(), name = next();
    if (kind === "type") it.types[name] = type();
    else if (kind === "error") { it.errors.push(name); type(); }
    else if (kind === "method") { const parameters = type(); next("->"); it.methods[name] = { parameters, answer: type() }; }
    else assert.equal(kind, "interface");
  }
  return it;
}

test("the readers and the interface file name the same fields, words and errors", { skip: !existsSync(FILE) && "the service is not in the repository yet (T807)" }, () => {
  const { types, methods, errors } = readInterface(readFileSync(FILE, "utf8"));
  // What the file has and no app reads yet: what an app may do (T782).
  const notRead = new Set(["Look.permissions", "Look.permissions_missing"]);
  const read = new Set(), declared = new Set();

  /** An answer of `type`, that notes in `read` each field looked at. `pick` chooses the word of the
   *  enumeration at a path, and whether an optional field is there. */
  const make = (type, path, pick) => {
    if (type.optional) return make(type.optional, path, pick);
    if (type.list) return [make(type.list, path, pick)];
    if (type.words) return pick.words[path] ?? type.words[0];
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

  for (const method of [appsService.list, appsService.look, appsService.refresh]) {
    const { answer } = methods[method.method];
    const ask = (pick) => method.read(make(answer, method.method, { isMissing: false, words: {}, ...pick }));
    ask({});
    for (const [path, words] of enumerations(answer, method.method)) {
      for (const word of words) {
        // A source's state is a yes or no here; every other word comes through as it is.
        const value = ask({ words: { [path]: word } });
        if (path === "List.sources.state") assert.equal(value.sources[0].isOn, word === "on");
        else assert.ok(says(value, word) && !says(value, "not-known"), `${path}: ${word}`);
      }
    }
    // Refresh's optional fields go by its step, not by a reason.
    if (method === appsService.refresh) continue;
    const all = reasons(answer, method.method).filter(([path]) => !notRead.has(path));
    assert.ok(all.length > 0);
    for (const [path, words] of all) {
      for (const word of words) assert.ok(says(ask({ isMissing: true, words: { [path]: word } }), word), `${path}: ${word}`);
    }
  }
  assert.deepEqual([...declared].filter((f) => !read.has(f)).sort(), [...notRead].sort(), "fields of the file that are not read");
  assert.deepEqual([...read].filter((f) => !declared.has(f)), [], "fields read that the file does not have");
  for (const [name, parameters] of [["List", []], ["Look", ["id", "source"]], ["Refresh", ["source"]]]) {
    assert.deepEqual(Object.keys(methods[name].parameters.fields), parameters, `${name}'s parameters`);
  }
  for (const error of errors) assert.equal(appsServiceError(`io.rouge.Apps.${error}`), error);
});
