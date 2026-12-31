// The folders of an app started in dev mode (node/dev-folders.mjs, T894), read as an app reads
// them: with appFolders() of @rouge-kit/system.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { giveDevFolders } from "../node/dev-folders.mjs";
import { appFolders } from "../../system/src/appFolders.ts";

const ID = "com.rougeos.Files.Devel";

/** `f` with a new Home, as `home`; `giveDevFolders` on Linux unless said. */
function withHome(f) {
  const home = realpathSync(mkdtempSync(join(tmpdir(), "kit-dev-folders-")));
  const give = (env, platform = "linux") => {
    giveDevFolders(env, { id: ID, home, platform });
    return env;
  };
  try {
    f(home, give);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

/** What an app with `env` finds. */
function foldersOf(env) {
  const names = ["KIT_APP_ID", "XDG_DATA_HOME", "XDG_CACHE_HOME"];
  const before = names.map((name) => process.env[name]);
  const set = (name, value) => { if (value === undefined) delete process.env[name]; else process.env[name] = value; };
  try {
    for (const name of names) set(name, { KIT_APP_ID: ID, ...env }[name]);
    const { data, cache } = appFolders();
    return { data, cache };
  } finally {
    names.forEach((name, i) => set(name, before[i]));
  }
}

test("a clean Home: the app has a data and a cache folder of its own, the person's alone", () => withHome((home, give) => {
  const env = give({});
  assert.deepEqual(foldersOf(env), { data: join(home, ".local/share", ID, "data"), cache: join(home, ".cache", ID, "cache") });
  assert.equal(env.ROUGE_RESERVED_DIR, join(home, ".local/share", ID, "reserved"), "for LiveDb.openState");
  for (const folder of [env.XDG_DATA_HOME, env.XDG_CACHE_HOME, env.ROUGE_RESERVED_DIR]) assert.equal(statSync(folder).mode & 0o777, 0o700);
  assert.deepEqual([env.HOST_XDG_DATA_HOME, env.HOST_XDG_CACHE_HOME], ["", ""], "the session has none, said");
  assert.equal(env.XDG_DATA_DIRS, `${join(home, ".local/share")}:/usr/local/share:/usr/share`);
  assert.equal(existsSync(join(home, "apps")), false, "the system's folder is not touched");
}));

test("the shared folders of the session: the app's own inside them, and the session's values beside", () => withHome((home, give) => {
  const [data, cache] = [join(home, "shared data"), join(home, "shared cache")];
  assert.deepEqual(foldersOf({ XDG_DATA_HOME: data, XDG_CACHE_HOME: cache }), { data: undefined, cache: undefined }, "what the task found");
  const env = give({ XDG_DATA_HOME: data, XDG_CACHE_HOME: cache, XDG_DATA_DIRS: `/a:${data}:/b` });
  assert.deepEqual(foldersOf(env), { data: join(data, ID, "data"), cache: join(cache, ID, "cache") });
  assert.deepEqual([env.HOST_XDG_DATA_HOME, env.HOST_XDG_CACHE_HOME], [data, cache]);
  assert.equal(env.XDG_DATA_DIRS, `${data}:/a:/b`);
}));

test("a second start finds the same folders, with what the first left in them", () => withHome((_, give) => {
  const env = give({});
  writeFileSync(join(env.XDG_DATA_HOME, "windows.sqlite"), "kept");
  assert.equal(give({}).XDG_DATA_HOME, env.XDG_DATA_HOME);
  assert.deepEqual(give({ ...env }), env, "nor does a start with the first's environment change it");
  assert.ok(existsSync(join(env.XDG_DATA_HOME, "windows.sqlite")));
}));

test("a folder of this app's that the environment names is used as it is", () => withHome((home, give) => {
  const data = join(home, "check", ID, "data");
  mkdirSync(data, { recursive: true });
  const env = give({ XDG_DATA_HOME: data });
  assert.equal(foldersOf(env).data, data);
  assert.equal(env.HOST_XDG_DATA_HOME, undefined);
}));

test("started from an app with folders of its own, the installed one among them: never inside those", () => withHome((home, give) => {
  const [installed, person] = [join(home, "apps/com.rougeos.Files/data"), join(home, "person")];
  const env = give({ XDG_DATA_HOME: installed, HOST_XDG_DATA_HOME: person });
  assert.equal(foldersOf(env).data, join(person, ID, "data"));
  assert.equal(env.HOST_XDG_DATA_HOME, person);
  assert.equal(give({ XDG_DATA_HOME: installed, HOST_XDG_DATA_HOME: "" }).XDG_DATA_HOME, join(home, ".local/share", ID, "data"));
  assert.equal(existsSync(installed), false);
}));

test("no cache can be made: the app keeps its data folder and has no cache", (t) => withHome((home, give) => {
  t.mock.method(process.stderr, "write", () => true);
  writeFileSync(join(home, ".cache"), "a file where the folder would be");
  const env = give({});
  assert.deepEqual(foldersOf(env), { data: join(home, ".local/share", ID, "data"), cache: undefined });
  assert.equal(env.XDG_CACHE_HOME, undefined);
  assert.match(process.stderr.write.mock.calls[0].arguments[0], /no cache folder of its own/);
}));

test("on a Mac, nothing in the home folder: only where the environment names one", () => withHome((home, give) => {
  assert.deepEqual(give({}, "darwin"), {});
  assert.deepEqual([".local", ".cache"].map((name) => existsSync(join(home, name))), [false, false]);
  assert.equal(foldersOf(give({ XDG_DATA_HOME: join(home, "build") }, "darwin")).data, join(home, "build", ID, "data"));
}));
