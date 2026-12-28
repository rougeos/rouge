// A catalogue's text and the pictures (src/appsCatalogue.ts), against the base system's recorded
// exchanges over the socket of the package's fake, then against what breaks the interface's promise.
// Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { catalogueOf, readCatalogueArt, readCatalogueText, readInstalledArt } from "../src/appsCatalogue.ts";
import { appsService, appsServiceError } from "../src/appsService.ts";
import { callService, followService } from "../src/serviceCall.ts";
import { startFakeService } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const SERVICE = new URL("../../../../os/services/apps/", import.meta.url);
const OWN = new URL("examples.jsonl", SERVICE);
const COPY = new URL("apps-examples.jsonl", import.meta.url);
const EXAMPLES = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));

test("the copy of the examples is the base's", { skip: !existsSync(OWN) && "the base's file is not on this branch yet" }, () => {
  assert.equal(readFileSync(COPY, "utf8"), readFileSync(OWN, "utf8"));
});

/** A fake apps service at the runtime folder, where the calls look for it. */
async function serving(t, onCall) {
  const fake = await startFakeService(appsService.list.service, onCall);
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  t.after(async () => {
    if (before === undefined) delete process.env.XDG_RUNTIME_DIR;
    else process.env.XDG_RUNTIME_DIR = before;
    await fake.stop();
  });
  return fake;
}

/** A service that says an example's answers, as it wrote them. */
async function saying(t, answers, closedBy) {
  const asked = [];
  const gone = [];
  await serving(t, (call) => {
    asked.push({ method: `com.rougeos.Apps.${call.method}`, parameters: call.parameters, ...(call.isFollowed && { more: true }) });
    gone.push(call.left);
    for (const answer of answers) call.write(JSON.stringify(answer) + "\0");
    if (closedBy === "service") call.close();
  });
  return { asked, gone };
}

/** What we make of an example's request: our call, and what came of it. `stop` cancels after the
 *  first answer where the caller is who closes. */
async function ask(t, name) {
  const { request, answers, closed_by: closedBy } = EXAMPLES[name];
  const { asked, gone } = await saying(t, answers, closedBy);
  const own = new AbortController();
  const stop = () => closedBy === "caller" && own.abort();
  const parts = [];
  const { parameters } = request;
  const of = (from) => ({ source: from.source, sourceMark: from.source_mark, catalogueMark: from.catalogue_mark });
  let result;
  if (request.method.endsWith(".Text")) {
    result = await readCatalogueText(of(parameters), {
      signal: own.signal,
      onPart: (part, size) => {
        parts.push([part, size]);
        stop();
      },
    });
  } else {
    // A picture is handed over only at the end, so a caller cancels after some time has passed.
    if (closedBy === "caller") setTimeout(stop, 100);
    result = parameters.installed
      ? await readInstalledArt(parameters.size, parameters.installed, { signal: own.signal })
      : await readCatalogueArt(parameters.size, of(parameters.catalogue), parameters.catalogue.names, { signal: own.signal });
  }
  assert.deepEqual(asked, [request], `${name}: the call`);
  if (closedBy === "caller") await gone[0];
  return { result, parts, answers };
}

const CHANGED = { kind: "changed" };
const CLOSED = { kind: "interrupted", reason: "closed" };
const STOPPED = { kind: "interrupted", reason: "stopped" };
const BUSY = { kind: "busy" };
const failed = (error) => ({ kind: "failed", error });
const ENDS = {
  "text-done": { kind: "done", size: 329 },
  "text-changed-before": CHANGED,
  "text-changed-on-the-way": CHANGED,
  "text-failed-on-the-way": failed("Failed"),
  "text-cut-off": CLOSED,
  "text-cancelled": STOPPED,
  "text-busy": BUSY,
  "text-unknown-source": failed("UnknownSource"),
  "art-changed-on-the-way": CHANGED,
  "art-cut-off": CLOSED,
  "art-cancelled": STOPPED,
  "art-busy": BUSY,
  "art-another-size": failed("BadRequest"),
};
/** Those with pictures: for each asked for, its kind, or none. */
const PICTURES = {
  "art-catalogue": ["png", undefined, "png"],
  "art-any-order": ["png", undefined, "png"],
  "art-none-there": [undefined],
  "art-one-large": ["png"],
  "art-installed": ["png", "svg", undefined],
};
/** Calls that the functions cannot make: no `more`, and both kinds of picture at once. */
const NOT_OURS = ["text-without-more", "art-both"];
/** A call of `appsService` that Software may not make. */
const OTHER = "not-for-software";

test("every example has its end here", () => {
  assert.deepEqual(Object.keys(EXAMPLES).sort(), [...Object.keys(ENDS), ...Object.keys(PICTURES), ...NOT_OURS, OTHER].sort());
});

for (const [name, end] of Object.entries(ENDS)) {
  test(`example ${name}`, async (t) => {
    const { result, parts, answers } = await ask(t, name);
    assert.deepEqual(result, end);
    if (!name.startsWith("text-")) return;
    const sent = answers.flatMap((a) => (a.parameters?.bytes ? [a.parameters.bytes] : []));
    const given = end === STOPPED ? sent.slice(0, 1) : sent;
    assert.deepEqual(parts.map(([part, size]) => [Buffer.from(part).toString("base64"), size]), given.map((bytes) => [bytes, 329]));
    if (end.kind === "done") assert.ok(gunzipSync(Buffer.concat(parts.map(([part]) => part))).includes("<component"));
  });
}

for (const [name, kinds] of Object.entries(PICTURES)) {
  test(`example ${name}`, async (t) => {
    const { result, answers } = await ask(t, name);
    const { parameters } = EXAMPLES[name].request;
    assert.equal(result.kind, "done");
    assert.deepEqual(result.pictures.map((p) => p.art?.kind), kinds);
    // Each keeps who it is and the size asked for, in the order asked, whatever order they came in.
    assert.deepEqual(result.pictures.map((p) => p.app ?? p.name), parameters.installed ?? parameters.catalogue.names);
    assert.ok(result.pictures.every((p) => p.size === parameters.size));
    for (const { parameters: { picture } } of answers.slice(0, -1)) {
      const { art } = result.pictures[picture.item];
      assert.equal(art && Buffer.from(art.bytes).toString("base64"), picture.bytes);
    }
  });
}

const OF = { source: "flathub", sourceMark: "a07b", catalogueMark: "4c1f" };
const part = (text, size) => ({ parameters: { size, bytes: Buffer.from(text).toString("base64") }, continues: true });
const DONE = { parameters: { end: "done" } };
const UNREADABLE = { kind: "interrupted", reason: "unreadable" };

test("Text: parts that do not add up to the size, or an end that is not the last, are never done", async (t) => {
  for (const [what, answers] of Object.entries({
    "short of the size": [part("abc", 7), DONE],
    "no part at all": [DONE],
    "more than the size": [part("abc", 2), DONE],
    "a part over the most": [part("a".repeat((512 << 10) + 1), 1 << 20), DONE],
    "another size on the way": [part("abc", 7), part("def", 6), DONE],
    "a size over the most": [part("abc", (16 << 20) + 1)],
    "a part without its size": [{ parameters: { bytes: "YWJj" }, continues: true }, DONE],
    "an empty part": [part("", 3), part("abc", 3), DONE],
    "done, and more to come": [part("abc", 3), { ...DONE, continues: true }, { parameters: { end: "changed" } }],
    "a last answer without an end": [part("ab", 3), { parameters: { size: 3, bytes: "Yw==" } }],
    "a part and an end at once": [part("abc", 3), { parameters: { end: "done", bytes: "YWJj" } }],
    "an end of tomorrow": [part("abc", 3), { parameters: { end: "later" } }],
  })) {
    await t.test(what, async (t) => {
      await saying(t, answers, "service");
      let given = 0;
      const onPart = (bytes, size) => {
        given += bytes.length;
        assert.ok(given <= size && bytes.length <= 512 << 10, "a part that does not fit");
      };
      assert.deepEqual(await readCatalogueText(OF, { onPart }), UNREADABLE);
    });
  }
});

test("Text: what onPart throws comes out, and ends the call", async (t) => {
  const { gone } = await saying(t, [part("abc", 7)]);
  const fault = new Error("the disk is full");
  await assert.rejects(readCatalogueText(OF, { onPart: () => { throw fault; } }), (error) => error === fault);
  await gone[0];
});

test("Text: a signal already aborted sends nothing, and no service is notSent", async (t) => {
  const { asked } = await saying(t, [DONE]);
  assert.deepEqual(await readCatalogueText(OF, { signal: AbortSignal.abort(), onPart: () => {} }), { kind: "notSent", reason: "stopped" });
  assert.deepEqual(asked, []);
  process.env.XDG_RUNTIME_DIR = "/nowhere";
  assert.deepEqual(await readCatalogueText(OF, { onPart: () => {} }), { kind: "notSent", reason: "noService" });
});

test("Art: an answer that leaves one out, gives one twice or one not asked for is not done", async (t) => {
  const picture = (fields) => ({ parameters: { picture: fields }, continues: true });
  const there = (item, kind = "png") => picture({ item, kind, bytes: "YWJj" });
  for (const [what, answers] of Object.entries({
    "one left out": [there(0), DONE],
    "one twice": [there(0), there(0), there(1), DONE],
    "one not asked for": [there(0), there(2), DONE],
    "a picture and an end at once": [there(0), there(1), { parameters: { end: "done", picture: { item: 0 } } }],
    "bytes and why not": [picture({ item: 0, kind: "png", bytes: "YWJj", bytes_missing: "unavailable" }), there(1), DONE],
    "neither bytes nor why not": [picture({ item: 0 }), there(1), DONE],
  })) {
    await t.test(what, async (t) => {
      await saying(t, answers, "service");
      assert.deepEqual(await readCatalogueArt(64, OF, ["a.png", "b.png"]), UNREADABLE);
    });
  }
  await t.test("a kind of tomorrow is a picture that is not there, for its row alone", async (t) => {
    await saying(t, [there(0, "jxl"), there(1), DONE]);
    const result = await readCatalogueArt(64, OF, ["a.png", "b.png"]);
    assert.deepEqual(result.pictures.map((p) => p.art?.kind), [undefined, "png"]);
  });
});

test("Art: an installed app is named by id, place and commit, whatever else the caller's object has", async (t) => {
  const { asked } = await saying(t, [{ parameters: { picture: { item: 0, bytes_missing: "unavailable" } }, continues: true }, DONE]);
  const row = { id: "org.gnome.Maps", place: "account", commit: "9e02", name: "Maps", disk: 1 };
  const result = await readInstalledArt(128, [row]);
  const app = { id: row.id, place: row.place, commit: row.commit };
  assert.deepEqual(asked[0].parameters, { size: 128, installed: [app] });
  assert.deepEqual(result, { kind: "done", pictures: [{ app, size: 128, art: undefined }] });
});

test("Art: more names than a call holds are not sent", async (t) => {
  const { asked } = await saying(t, [DONE]);
  assert.deepEqual(await readCatalogueArt(64, OF, Array(24).fill("a".repeat(255) + ".png")), { kind: "notSent", reason: "tooLong" });
  assert.deepEqual(asked, []);
});

test(`example ${OTHER}: what Software may not call`, async (t) => {
  const { request, answers } = EXAMPLES[OTHER];
  const { asked } = await saying(t, answers);
  const result = await callService(appsService.remove, request.parameters);
  assert.deepEqual([result.kind, appsServiceError(result.error)], ["failed", "NotAllowed"]);
  assert.deepEqual(asked, [request]);
});

test("List and Watch: Busy comes to the caller, after one call", async (t) => {
  const fake = await serving(t, (call) => call.fail("Busy"));
  for (const result of [await callService(appsService.list, {}), await followService(appsService.watch, {}, { onProgress: () => {} })]) {
    assert.equal(result.kind, "failed");
    assert.equal(appsServiceError(result.error), "Busy");
  }
  assert.deepEqual(fake.calls, ["List", "Watch"]);
});

test("catalogueOf: only the marks of a catalogue that the source as it is now supplied", () => {
  const value = (v) => ({ kind: "value", value: v });
  const missing = { kind: "missing", reason: "not-known" };
  const source = (over = {}, catalogue = {}) => ({
    name: "flathub", mark: value("a07b"),
    catalogue: value({ path: "/x", askedAt: 1, mark: value("4c1f"), sourceMark: value("a07b"), ...catalogue }),
    ...over,
  });
  assert.deepEqual(catalogueOf(source()), OF);
  for (const [what, of] of [
    ["no mark of the source", source({ mark: missing })],
    ["no catalogue", source({ catalogue: missing })],
    ["no mark of the catalogue", source({}, { mark: missing })],
    ["no source mark", source({}, { sourceMark: missing })],
    ["another source's", source({}, { sourceMark: value("0000") })],
  ]) assert.equal(catalogueOf(of), undefined, what);
});

const INTERFACE = readInterface(readFileSync(new URL("com.rougeos.Apps.varlink", SERVICE), "utf8"));

test("the calls and the answers are those of the interface file",
  { skip: !INTERFACE.methods.Text && "the interface file here does not have Text yet" }, () => {
    const { methods, types } = INTERFACE;
    const names = (type) => Object.keys(type.fields);
    assert.deepEqual(names(methods.Text.parameters), ["source", "source_mark", "catalogue_mark"]);
    assert.deepEqual(names(methods.Text.answer), ["size", "bytes", "end"]);
    assert.deepEqual(names(methods.Art.parameters), ["size", "catalogue", "installed"]);
    assert.deepEqual(names(methods.Art.answer), ["picture", "end"]);
    assert.deepEqual(names(types.CatalogueIcons), ["source", "source_mark", "catalogue_mark", "names"]);
    assert.deepEqual(names(types.InstalledIcon), ["id", "place", "commit"]);
    assert.deepEqual(names(types.Picture), ["item", "kind", "bytes", "bytes_missing"]);
    for (const method of [methods.Text, methods.Art]) assert.deepEqual(method.answer.fields.end.optional.words, ["done", "changed"]);
    assert.deepEqual(types.Picture.fields.kind.optional.words, ["png", "svg"]);
    assert.deepEqual(types.Place.words, ["account", "image"]);
  });
