// The app's own folders (src/appFolders.ts), over accounts made for the test: two apps each get
// their own, a helper gets what its app gets, and everything else is none, with nothing made on
// disk. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appFolders } from "../src/index.ts";

const NOTES = "com.example.Notes";
const PICTURES = "com.example.Pictures";
const top = realpathSync(mkdtempSync(join(tmpdir(), "kit-app-folders-test-")));
process.on("exit", () => rmSync(top, { recursive: true, force: true }));
let made = 0;

/** A Home as the system lays it out, with each app's folders and the person's shared ones. */
function home() {
  const root = join(top, `home-${++made}`);
  for (const id of [NOTES, PICTURES]) {
    for (const name of ["data", "cache", "reserved", "tmp"]) mkdirSync(join(root, "apps", id, name), { recursive: true, mode: 0o700 });
  }
  mkdirSync(join(root, "config/cache"), { recursive: true });
  mkdirSync(join(root, "config/xdg/data"), { recursive: true });
  return root;
}

const own = (root, id) => ({ data: join(root, "apps", id, "data"), cache: join(root, "apps", id, "cache"), reserved: join(root, "apps", id, "reserved"), temporary: join(root, "apps", id, "tmp") });

/** This process is the app `id` from now on, told these folders. */
function be(id, { data, cache, reserved, temporary }) {
  const env = { KIT_APP_ID: id, XDG_DATA_HOME: data, XDG_CACHE_HOME: cache, ROUGE_RESERVED_DIR: reserved, TMPDIR: temporary };
  for (const [name, value] of Object.entries(env)) {
    if (value === undefined) delete process.env[name];
    else process.env[name] = value;
  }
}

const everything = (root) => readdirSync(root, { recursive: true }).sort();

test("two apps each get their own four folders", () => {
  const root = home();
  for (const id of [NOTES, PICTURES]) {
    be(id, own(root, id));
    assert.deepEqual(appFolders(), own(root, id));
  }
});

test("a helper the app starts gets the same four", () => {
  const root = home();
  be(NOTES, own(root, NOTES));
  const index = new URL("../src/index.ts", import.meta.url).href;
  const said = execFileSync(process.execPath, ["--input-type=module", "-e", `import { appFolders } from ${JSON.stringify(index)}; console.log(JSON.stringify(appFolders()));`], { encoding: "utf8" });
  assert.deepEqual(JSON.parse(said), appFolders());
});

test("a cache that is not the app's own is none, and nothing is made", () => {
  const root = home();
  const { data, cache, temporary } = own(root, NOTES);
  const app = join(root, "apps", NOTES);
  mkdirSync(join(data, "cache"));
  mkdirSync(join(root, "linked", NOTES), { recursive: true });
  symlinkSync(join(root, "config/cache"), join(root, "linked", NOTES, "cache"));
  mkdirSync(join(root, "elsewhere"));
  symlinkSync(app, join(root, "elsewhere", NOTES));
  mkdirSync(join(root, "file", NOTES), { recursive: true });
  writeFileSync(join(root, "file", NOTES, "cache"), "");
  const before = everything(root);
  const cases = {
    "not named": undefined,
    "empty": "",
    "the person's shared one": join(root, "config/cache"),
    "the other app's": own(root, PICTURES).cache,
    "inside the app's data, as a sandboxed app has it today": join(data, "cache"),
    "the app's data": data,
    "missing": join(root, "nowhere", NOTES, "cache"),
    "a link": join(root, "linked", NOTES, "cache"),
    "a link with a slash at its end": `${join(root, "linked", NOTES, "cache")}/`,
    "in a folder that is a link": join(root, "elsewhere", NOTES, "cache"),
    "a file": join(root, "file", NOTES, "cache"),
    "not absolute": join("apps", NOTES, "cache"),
    "not in its plain form": `${cache}/../cache`,
  };
  for (const [what, path] of Object.entries(cases)) {
    be(NOTES, { data, cache: path, temporary });
    assert.deepEqual(appFolders(), { data, cache: undefined, reserved: undefined, temporary }, what);
  }
  assert.deepEqual(everything(root), before, "nothing was made");
});

test("the reserved folder counts by the same rule", () => {
  const root = home();
  const folders = own(root, NOTES);
  const linked = join(root, "linked", NOTES, "reserved");
  mkdirSync(join(root, "linked", NOTES), { recursive: true });
  symlinkSync(folders.reserved, linked);
  for (const path of [undefined, "", folders.data, own(root, PICTURES).reserved, linked, `${folders.reserved}/`]) {
    be(NOTES, { ...folders, reserved: path });
    assert.deepEqual(appFolders(), { ...folders, reserved: undefined }, String(path));
  }
});

test("the person's shared data is not the app's, whatever its cache is", () => {
  const root = home();
  const { cache, temporary } = own(root, NOTES);
  be(NOTES, { data: join(root, "config/xdg/data"), cache, temporary });
  assert.deepEqual(appFolders(), { data: undefined, cache, reserved: undefined, temporary });
});

test("a cache that goes away while the app runs is none from then on", () => {
  const root = home();
  const folders = own(root, NOTES);
  be(NOTES, folders);
  assert.equal(appFolders().cache, folders.cache);
  rmSync(folders.cache, { recursive: true });
  assert.equal(appFolders().cache, undefined);
  assert.equal(appFolders().data, folders.data);
});

test("an app with no id, and a development start, have none", () => {
  const root = home();
  for (const id of [undefined, "", `${NOTES}.Devel`]) {
    be(id, own(root, NOTES));
    assert.deepEqual(appFolders(), { data: undefined, cache: undefined, reserved: undefined, temporary: own(root, NOTES).temporary }, String(id));
  }
});

test("a folder another user owns is none", { skip: process.getuid() === 0 && "root owns every folder here" }, (t) => {
  const root = home();
  const folders = own(root, NOTES);
  be(NOTES, folders);
  const uid = process.getuid();
  t.mock.method(process, "getuid", () => uid + 1);
  assert.deepEqual(appFolders(), { ...folders, data: undefined, cache: undefined, reserved: undefined });
});

test("a folder that cannot be looked at is none", { skip: process.getuid() === 0 && "root may look anywhere" }, (t) => {
  const root = home();
  const folders = own(root, NOTES);
  be(NOTES, folders);
  chmodSync(join(root, "apps"), 0);
  t.after(() => chmodSync(join(root, "apps"), 0o700));
  assert.deepEqual(appFolders(), { ...folders, data: undefined, cache: undefined, reserved: undefined });
});
