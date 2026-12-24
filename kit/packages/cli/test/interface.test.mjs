// The interface toward an installed app (interface/; docs/interface-number.md): that the lists are
// the code's, that each kind of change moves what it should, and the line a bundle starts with.
import { test, after } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { bundle } from "../node/build.mjs";
import { KIT } from "../node/create.mjs";
import { bundleProblem, interfaceLine, needed, served, versionProblem } from "../node/interface-line.mjs";
import { compare, versionFor } from "../interface/compare.mjs";
import { check, publish } from "../interface/interface.mjs";
import { shared } from "../interface/shared.mjs";

const at = (f) => join(KIT, "packages/cli/interface", f);
const json = (f) => JSON.parse(readFileSync(at(f), "utf8"));
const NOW = { core: json("core.json"), shared: shared() };

mkdirSync(join(KIT, "tests", "run"), { recursive: true });
const ROOT = mkdtempSync(join(KIT, "tests", "run", "interface-"));
after(() => rmSync(ROOT, { recursive: true, force: true }));

test("the lists are what the code has, and the version is the one the change asks for", () => {
  assert.deepEqual(check(), []);
});

/** What `change` does to today's lists, seen from them. */
const seen = (change, replaced) => {
  const is = structuredClone(NOW);
  change(is.core, is.shared);
  return compare(NOW, is, replaced);
};
const added = (change, what) => assert.deepEqual(seen(change), { added: [what], broken: [], unclear: [] });
const broken = (change, what, replaced) => {
  const { added, broken } = seen(change, replaced);
  assert.deepEqual({ added, broken }, { added: [], broken: [what] });
};
const PROPS = "props::Props";
const without = (list, x) => list.splice(list.indexOf(x), 1);

test("the same lists: nothing changed", () => {
  assert.deepEqual(seen(() => {}), { added: [], broken: [], unclear: [] });
});

test("something new moves the step", () => {
  added((c) => (c.fields[PROPS].blink = "bool"), "props::Props.blink is new");
  added((c) => (c.words["surface::Cursor"].pinch = ""), "surface::Cursor knows pinch");
  added((c) => c.examples["style::values::Transition"].push("spin"), 'style::values::Transition takes "spin"');
  added((c) => c.texts["props::Props.scene"].push("rain"), "props::Props.scene knows rain");
  added((c) => c.kinds.push("video"), "the kind of element video");
  added((c) => c.operations.push("zz"), "the operation zz");
  added((c) => c.requests.push({ op: "sing" }), "the request sing");
  added((c) => (c.batches[0].hurry = true), "the key of the batches hurry");
  added((c) => (c.listen.wave = 1048576), "the listen bit wave");
  added((c) => (c.events.wave = [{ t: "wave" }]), "the event wave");
  added((c) => c.events.load.forEach((e) => (e.depth = 8)), "the event load has depth");
  added((c) => c.events.closing.push({ t: "closing", reason: "update" }), "the event closing's reason may say update");
  added((_, s) => s.declaration.push("nickname"), "the field of the declaration nickname");
  added((_, s) => (s.functions.sing = "sing?(): void"), "the function sing");
  added((_, s) => s.startLine.start.push("--quiet"), "the flag of start --quiet");
});

test("something taken away or changed is broken", () => {
  broken((c) => delete c.fields[PROPS].label, "props::Props.label is gone");
  broken((c) => (c.fields[PROPS].label = "number or null"), "props::Props.label took text, and takes number");
  broken((c) => (c.fields[PROPS].label = "text"), "props::Props.label no longer takes null");
  broken((c) => (c.fields[PROPS].label += ", needed"), "props::Props.label must now be there");
  broken((c) => (c.fields[PROPS].blink = "bool, needed"), "props::Props.blink is new and must be there");
  broken((c) => delete c.words["surface::Cursor"].grab, "surface::Cursor no longer knows grab");
  broken((c) => without(c.texts["props::Props.force"], "press"), "props::Props.force no longer knows press");
  broken((c) => without(c.operations, "rv"), "the operation rv is gone");
  broken((c) => (c.requests = c.requests.filter((r) => r.op !== "marks")), "the request marks is gone");
  broken((c) => (c.listen.press = 3), "the listen bit press was 1, and is 3");
  broken((c) => delete c.events.load, "the event load is gone");
  broken((c) => c.events.load.forEach((e) => delete e.width), "the event load no longer has width");
  broken((c) => c.events.load.push({ t: "load", id: 7, width: 1 }), "the event load may now come without height");
  broken((c) => c.events.load.forEach((e) => (e.width = "640")), "the event load's width may now be string");
  broken((c) => c.events.navigate.pop(), "the event navigate's to no longer says forward");
  broken((_, s) => without(s.declaration, "minSize"), "the field of the declaration minSize is gone");
  broken((_, s) => without(s.startLine.start, "--from-bus"), "the flag of start --from-bus is gone");
  broken((_, s) => delete s.functions.pong, "the function pong is gone");
  broken((_, s) => s.node++, `Node was ${NOW.shared.node}, and is ${NOW.shared.node + 1}`);
  broken((_, s) => (s.launchFolder = "launch-2"), "the launch folder's form was launch-1, and is launch-2");
  broken((_, s) => without(s.environment, "KIT_SIZE_ASKED"), "the variable KIT_SIZE_ASKED is gone (KIT_SIZE says it now)", { KIT_SIZE_ASKED: "KIT_SIZE" });
});

test("a type renamed in the code changes nothing; a wider number neither", () => {
  const { added, broken } = seen((c) => {
    c.fields["style::Look"] = c.fields["style::Style"];
    delete c.fields["style::Style"];
    for (const f of Object.values(c.fields)) for (const [n, t] of Object.entries(f)) f[n] = t.replaceAll("style::Style", "style::Look");
    c.fields[PROPS].ev = "u64";
  });
  assert.deepEqual({ added, broken }, { added: [], broken: [] });
});

test("the version is worked out, and only a reason moves the number", () => {
  const none = { added: [], broken: [], unclear: [] };
  const unclear = [{ at: "functions.quit", text: "quit(): void  ->  quit(asks?: boolean): void" }];
  assert.deepEqual(versionFor(undefined, undefined, {}), { version: "1.0", stops: [] });
  assert.equal(versionFor("1.4", none, {}).version, "1.4");
  assert.equal(versionFor("1.4", { ...none, added: ["a", "b"] }, {}).version, "1.5");
  assert.deepEqual(versionFor("1.4", { ...none, broken: ["x"] }, {}), { version: undefined, stops: ["x"] });
  assert.equal(versionFor("1.4", { ...none, broken: ["x"] }, { why: "x had to go" }).version, "2.0");
  assert.equal(versionFor("1.4", { ...none, unclear }, {}).stops.length, 1);
  assert.equal(versionFor("1.4", { ...none, unclear }, { judged: { "functions.quit": "an argument at the end" } }).version, "1.5");
  // A reason given for a change that needs none moves nothing.
  assert.equal(versionFor("1.4", none, { why: "x" }).version, "1.4");
});

test("the line of a bundle: which framework serves it, and who is too old", () => {
  const says = (line) => versionProblem(line, "2.3");
  assert.equal(says("// kit-interface 2.3"), undefined);
  assert.equal(says("// kit-interface 2.0"), undefined);
  assert.match(says("// kit-interface 2.4"), /built for framework interface 2\.4, and this is 2\.3: the framework is too old/);
  assert.match(says("// kit-interface 3.0"), /the framework is too old/);
  assert.match(says("// kit-interface 1.9"), /the app is too old/);
  for (const none of ["", "import x from 'y'", "// kit-interface 2", "// kit-interface 2.3 or so"]) assert.match(says(none), /does not say/, none);
});

test("what a package says of the line, and what the framework's extension says it serves", () => {
  assert.equal(needed("// kit-interface 1.10"), "1.10");
  for (const none of ["", "1.4", "// kit-interface 2", "// kit-interface 2.3 or so", "// kit-interface 2.3.4"]) assert.equal(needed(none), undefined, none);
  assert.equal(served("1.0"), "1.0-1.0");
  assert.equal(served("12.10"), "12.0-12.10");
  // The two ends are served by the launcher's own rule, and what is just outside is not.
  for (const version of ["1.0", "2.10"]) {
    const [first, last] = served(version).split("-");
    const [number, step] = last.split(".").map(Number);
    for (const v of [first, last]) assert.equal(versionProblem(`// kit-interface ${v}`, version), undefined, `${v} on ${version}`);
    for (const v of [`${number}.${step + 1}`, `${number + 1}.0`, `${number - 1}.99`]) assert.ok(versionProblem(`// kit-interface ${v}`, version), `${v} on ${version}`);
  }
  // As the base system's element runs it: by its path, from another folder.
  const ran = spawnSync(process.execPath, [at("serves.mjs")], { cwd: tmpdir(), encoding: "utf8" });
  assert.deepEqual([ran.status, ran.stdout, ran.stderr], [0, `${served(json("version.json").version)}\n`, ""]);
});

test("kit-react build writes the line first, and the launcher reads it from the file", async () => {
  const entry = join(ROOT, "main.ts");
  const outfile = join(ROOT, "app.mjs");
  writeFileSync(entry, "console.log(1);\n");
  await bundle({ entry, outfile });
  const text = readFileSync(outfile, "utf8");
  assert.ok(text.startsWith(interfaceLine()), text.slice(0, 80));
  assert.equal(interfaceLine(), `// kit-interface ${json("version.json").version}\n`);
  assert.equal(bundleProblem(outfile), undefined);
  assert.match(bundleProblem(outfile, "0.9"), /the framework is too old/);
});

test("a number's first publication keeps a bundle, which is only ever added", async () => {
  const here = join(ROOT, "interface");
  const kept = join(here, "published", "1");
  mkdirSync(here);
  for (const f of ["core.json", "shared.json", "version.json"]) copyFileSync(at(f), join(here, f));
  const git = (...args) => execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: here, stdio: "pipe" });
  git("init", "-q");
  const commit = () => (git("add", "-A"), git("commit", "-qm", "a step"));
  const wrong = () => check(here);

  assert.deepEqual(await publish(here, "0123abc"), []);
  assert.deepEqual(wrong(), []);
  const first = readFileSync(join(kept, "app.mjs"));
  const older = JSON.parse(readFileSync(join(kept, "older.json"), "utf8"));
  assert.equal(older.commit, "0123abc");
  assert.match(readFileSync(join(kept, "LICENSES.txt"), "utf8"), /^react\/LICENSE\n\nMIT License/m);
  commit();
  assert.deepEqual(wrong(), []);

  // The next step of the same number leaves it as it is.
  assert.deepEqual(await publish(here, "4567def"), []);
  assert.equal(JSON.parse(readFileSync(join(kept, "older.json"), "utf8")).commit, "0123abc");
  assert.deepEqual(readFileSync(join(kept, "app.mjs")), first);

  // Changed: its sum says so, and git does once the sum is changed with it, committed or not.
  appendFileSync(join(kept, "app.mjs"), "\n");
  const changed = (f) => `published/1/${f} was changed after it was published: a bundle is only ever added`;
  assert.deepEqual(wrong(), ["published/1/app.mjs is not the one published", changed("app.mjs")]);
  rmSync(join(kept, "older.json"));
  assert.deepEqual(wrong(), ["published/1 has no bundle beside its lists", changed("app.mjs"), changed("older.json")]);
  await publish(here, "4567def").then((said) => assert.equal(said.length, 3));
  writeFileSync(join(kept, "older.json"), JSON.stringify({ ...older, sha256: { ...older.sha256, "app.mjs": createHash("sha256").update(readFileSync(join(kept, "app.mjs"))).digest("hex") } }));
  assert.deepEqual(wrong(), [changed("app.mjs"), changed("older.json")]);
  commit();
  assert.deepEqual(wrong(), [changed("app.mjs"), changed("older.json")]);
});
