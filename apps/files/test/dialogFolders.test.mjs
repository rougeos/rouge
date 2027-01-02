// Where an Open or Save dialog begins (T3241): the order of the rules, over real folders, a real
// database and the real dialog request. Only the MIME database is stood in for; the window check
// (test/dialog_folder.py) reads the image's own.
import assert from "node:assert/strict";
import { chmod, mkdir, mkdtemp, rename, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import {
  folderOfChoice, folderOfKind, folderOfMatches, kindFolder, NAME_FILTERS, sampleName, startFolders,
} from "../src/dialogStart.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-start-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "start.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { dialogFolders } from "./src/dialogFolders.ts";
      export { dialogRequest } from "./src/dialogRequest.ts";
      export { FolderCache } from "./src/folderCache.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { LiveDb, dialogFolders, dialogRequest, FolderCache } = await import(pathToFileURL(bundle).href);

// What the MIME database would say, for the names these tests use: which of NAME_FILTERS fit.
const FITS = {
  py: [0, 4], rs: [0, 4], png: [1], svg: [1, 4], mp3: [2], mp4: [3], ts: [3, 4], txt: [4], pdf: [4], docx: [4],
};
const match = async names => ({
  kind: "matched",
  matches: { fits: (name, filter) => !!FITS[names[name].split(".").at(-1)]?.includes(filter) },
});
const ofNames = async names => {
  const { matches } = await match(names);
  return names.map((_, i) => folderOfMatches(NAME_FILTERS.map((_, filter) => matches.fits(i, filter))));
};
const filter = (kinds = [], patterns = []) => ({ name: "f", kinds, patterns });

test("each kind goes to its folder, and code is asked before the text it also is", () => {
  for (const [kind, folder] of [
    ["text/plain", "documents"], ["application/pdf", "documents"], ["application/vnd.oasis.opendocument.text", "documents"],
    ["text/*", "documents"], ["text/x-python", "projects"], ["text/rust", "projects"], ["Text/X-CSRC", "projects"],
    ["image/*", "pictures"], ["image/png", "pictures"], ["audio/flac", "music"], ["video/mp4", "videos"],
    ["application/zip", undefined], ["application/x-made-up", undefined], ["inode/directory", undefined],
  ]) assert.equal(folderOfKind(kind), folder, kind);
  assert.equal(folderOfMatches([true, false, false, false, true]), "projects");
  assert.equal(folderOfMatches([false, true, false, false, true]), "pictures");
  assert.equal(folderOfMatches([false, false, false, true, true]), undefined, ".ts: video or text");
  assert.equal(folderOfMatches([false, false, false, false, false]), undefined);
});

test("a glob gives a name to ask about, unless it is for every name", () => {
  assert.equal(sampleName("*.png"), "x.png");
  assert.equal(sampleName("*.[pP][nN][gG]"), "x.png");
  assert.equal(sampleName("*.[JT]XT"), "x.JXT");
  for (const pattern of ["*", "*.*", "*.[!a]", "??"]) assert.equal(sampleName(pattern), undefined, pattern);
});

test("the current filter says first, then all of them, then the name", async () => {
  const of = (filters, current, name) => kindFolder({ filters, filter: current, name }, ofNames);
  const png = filter([], ["*.png"]);
  const text = filter(["text/plain"]);
  const all = filter([], ["*"]);
  assert.equal(await of([png, text], 1), "documents", "the current one");
  assert.equal(await of([png, text], 0), "pictures");
  assert.equal(await of([png, filter(["image/jpeg"])], undefined), "pictures", "all agree");
  assert.equal(await of([png, text], undefined), undefined, "mixed kinds");
  assert.equal(await of([png, text], undefined, "a.py"), "projects", "mixed kinds leave the name to say");
  assert.equal(await of([filter(["image/png", "text/plain"])], 0), undefined);
  assert.equal(await of([filter(["image/png", "application/x-made-up"])], 0), "pictures", "only the known count");
  assert.equal(await of([all, text], 0), "documents", "All files says nothing");
  assert.equal(await of([all], 0, "a.mp3"), "music");
  assert.equal(await of([filter(["*/*", "image/png"])], 0), undefined);
  assert.equal(await of([filter(["application/octet-stream"])], 0), undefined);
  assert.equal(await of([], undefined, "clip.mp4"), "videos");
  assert.equal(await of([], undefined, "unknown.zzz"), undefined);
  assert.equal(await of([], undefined), undefined);
});

test("the folders to try: the remembered one, the kind's, and Documents for a Save", () => {
  const folders = { documents: "Documents", pictures: "Pictures" };
  assert.deepEqual(startFolders({ remembered: "Work", kind: "pictures", isSaving: true, folders }), ["Work", "Pictures", "Documents"]);
  assert.deepEqual(startFolders({ remembered: undefined, kind: "pictures", isSaving: false, folders }), ["Pictures"]);
  assert.deepEqual(startFolders({ remembered: undefined, kind: "music", isSaving: false, folders }), [], "not set");
  assert.deepEqual(startFolders({ remembered: undefined, kind: "music", isSaving: true, folders }), ["Documents"]);
  assert.deepEqual(startFolders({ remembered: "", kind: undefined, isSaving: true, folders }), ["", "Documents"], "Files itself was last");
  assert.deepEqual(startFolders({ remembered: undefined, kind: undefined, isSaving: true, folders: {} }), []);
});

test("the remembered folder is the one that holds the choice, and never the Trash", () => {
  assert.equal(folderOfChoice("Work/Deep/a.txt"), "Work/Deep");
  assert.equal(folderOfChoice("Work"), "");
  assert.equal(folderOfChoice("/trash/a"), undefined);
  assert.equal(folderOfChoice(".Trash-1000/files/a"), undefined);
});

// The rules are under test here, not the deadline, on a machine that may be busy.
const PATIENT_MS = 60_000;

let accounts = 0;
// An account as spec 04 lays it out, this process's own from now on.
async function account(t, { userDirs, make = ["Documents", "Projects", "Pictures", "Music", "Videos"] } = {}) {
  const base = join(dir, `account-${++accounts}`);
  const home = join(base, "files");
  const config = join(base, "config");
  await mkdir(config, { recursive: true });
  await mkdir(home);
  for (const folder of [...make, "Work/Deep"]) await mkdir(join(home, folder), { recursive: true });
  await writeFile(join(home, "Work/Deep/note.txt"), "");
  const names = { DOCUMENTS: "Documents", PROJECTS: "Projects", PICTURES: "Pictures", MUSIC: "Music", VIDEOS: "Videos" };
  await writeFile(join(config, "user-dirs.dirs"), userDirs
    ?? Object.entries(names).map(([kind, name]) => `XDG_${kind}_DIR="$HOME/files/${name}"\n`).join(""));
  process.env.HOME = base;
  process.env.XDG_CONFIG_HOME = config;

  let db = await LiveDb.open(join(base, "windows.sqlite"));
  db.raw.exec("PRAGMA user_version = 8");
  let cache = new FolderCache(home);
  t.after(() => { cache.close(); db.raw.close(); });

  // A dialog as the app `asker` asks for it, shown, and answered: confirmed in `folder`, cancelled, or left.
  async function ask(dialog, asker, { confirm, cancel } = {}) {
    const memory = dialogFolders(db, match);
    const request = dialogRequest(cache, dialog, new AbortController().signal, match, undefined,
      signal => memory.candidates(dialog, asker, signal), PATIENT_MS);
    const began = await listed(request);
    if (cancel) request.cancel();
    else if (confirm !== undefined) {
      request.update(request.get(), { path: confirm });
      const shown = await listed(request);
      if (shown.name === undefined) request.update(shown, { selected: dialog.picks === "folders" ? [] : ["note.txt"] });
      await request.confirm(request.get());
      const result = await request.result;
      assert.equal(result.kind, "confirmed");
      memory.remember(asker, "targets" in result ? result.targets[0] : result.target);
    } else request.dispose();
    return began.path;
  }
  async function restart() {
    cache.close();
    db.raw.close();
    db = await LiveDb.open(join(base, "windows.sqlite"));
    cache = new FolderCache(home);
  }
  return { home, ask, restart };
}

function listed(request) {
  return new Promise(resolve => {
    let stop;
    function check() {
      const state = request.get();
      if (!state?.snapshot || state.isMatching) return;
      stop?.();
      resolve(state);
    }
    stop = request.subscribe(check);
    check();
  });
}

const save = { kind: "save", name: "a.txt" };
const open = { kind: "open", picks: "files", allowsSeveral: false };
const folders = { kind: "open", picks: "folders", allowsSeveral: false, allowsCurrentFolder: true };

test("an app gets the folder it last confirmed in, for Open and Save together, and keeps it over a restart", async t => {
  const { ask, restart } = await account(t);
  assert.equal(await ask(save, "a", { confirm: "Work/Deep" }), "Documents", "nothing remembered yet");
  assert.equal(await ask(save, "a"), "Work/Deep");
  assert.equal(await ask(open, "a"), "Work/Deep");
  assert.equal(await ask(open, "b", { confirm: "Work/Deep" }), "");
  await ask(save, "b", { confirm: "Work" });
  assert.equal(await ask(open, "b"), "Work", "two apps do not mix");
  assert.equal(await ask(open, "a"), "Work/Deep");
  await restart();
  assert.equal(await ask(open, "a"), "Work/Deep");
});

test("choosing a folder remembers the folder that holds the chosen one", async t => {
  const { ask } = await account(t);
  assert.equal(await ask(folders, "a", { confirm: "Work/Deep" }), "Projects", "a folder asked for is a project");
  assert.equal(await ask(folders, "a"), "Work");
});

test("Cancel writes nothing, and an app with no id has no memory", async t => {
  const { ask } = await account(t);
  await ask(save, "a", { cancel: true });
  assert.equal(await ask(save, "a"), "Documents");
  for (const asker of [undefined, ""]) {
    await ask(save, asker, { confirm: "Work" });
    assert.equal(await ask(save, asker), "Documents");
  }
});

test("a folder the app names comes before the memory, and one outside Files does not", async t => {
  const { home, ask } = await account(t);
  await ask(save, "a", { confirm: "Work" });
  assert.equal(await ask({ ...save, folder: join(home, "Music") }, "a"), "Music");
  assert.equal(await ask({ ...save, file: join(home, "Videos/new.txt") }, "a"), "Videos");
  assert.equal(await ask({ ...save, folder: "/usr" }, "a"), "Work");
});

test("a remembered folder that is gone or cannot be read is passed over and not forgotten", async t => {
  const { home, ask } = await account(t);
  await ask(save, "a", { confirm: "Work" });
  await rename(join(home, "Work"), join(home, "Away"));
  assert.equal(await ask(save, "a"), "Documents");
  assert.equal(await ask(open, "a"), "");
  await rename(join(home, "Away"), join(home, "Work"));
  assert.equal(await ask(save, "a"), "Work", "a disk comes back");
  await chmod(join(home, "Work"), 0);
  t.after(() => chmod(join(home, "Work"), 0o700));
  if (process.getuid() !== 0) assert.equal(await ask(save, "a"), "Documents");
  await chmod(join(home, "Work"), 0o700);
  assert.equal(await ask(save, "a"), "Work");
});

test("without a memory the kind says, through user-dirs.dirs", async t => {
  const { ask } = await account(t);
  const of = kinds => ({ ...open, filters: [filter(kinds)] });
  assert.equal(await ask(of(["application/pdf"]), "a"), "Documents");
  assert.equal(await ask(of(["text/x-python"]), "a"), "Projects");
  assert.equal(await ask(of(["image/*"]), "a"), "Pictures");
  assert.equal(await ask(of(["audio/*"]), "a"), "Music");
  assert.equal(await ask(of(["video/*"]), "a"), "Videos");
  assert.equal(await ask({ kind: "save", name: "x.rs" }, "a"), "Projects");
  assert.equal(await ask({ kind: "save", file: "/elsewhere/x.png" }, "a"), "Pictures");
  assert.equal(await ask({ ...save, name: "x.zzz" }, "a"), "Documents", "Save with nothing known");
  assert.equal(await ask(of(["image/*", "text/plain"]), "a"), "", "Open with mixed kinds");
  assert.equal(await ask(open, "a"), "");
});

test("a user folder that is unset, missing or Files itself counts as not there", async t => {
  const { ask } = await account(t, {
    make: ["Documents"],
    userDirs: 'XDG_DOCUMENTS_DIR="$HOME/files/Documents"\nXDG_PICTURES_DIR="$HOME/files"\nXDG_MUSIC_DIR="$HOME/files/Music"\n',
  });
  const of = kind => ({ ...open, filters: [filter([kind])] });
  for (const kind of ["image/png", "audio/mpeg", "video/mp4", "text/rust"]) {
    assert.equal(await ask(of(kind), "a"), "", kind);
    assert.equal(await ask({ kind: "save", filters: [filter([kind])] }, "a"), "Documents", kind);
  }
  assert.equal(await ask(folders, "a"), "", "no Projects to pick in");
});

test("with no Documents a Save begins in Files, and a linked folder is its real place", async t => {
  const { home, ask } = await account(t, { make: [] });
  assert.equal(await ask(save, "a"), "");
  await symlink("Work/Deep", join(home, "Pictures"));
  assert.equal(await ask({ ...open, filters: [filter(["image/png"])] }, "a"), "Work/Deep");
});

test("finding the folder never holds the dialog for long", async t => {
  const { home } = await account(t);
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const began = Date.now();
  const request = dialogRequest(cache, open, new AbortController().signal, match, undefined, () => new Promise(() => {}));
  assert.equal((await listed(request)).path, "");
  assert.ok(Date.now() - began < 10_000);
  request.cancel();
  await delay(0);
});
