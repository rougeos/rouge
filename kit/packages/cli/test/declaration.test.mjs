// The app's declaration (node/declaration.mjs): the id's rules, the namespace, what the launcher
// sets from it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { APP_ID_NAMESPACE, DEFAULT_SIZE, DECLARED_FIELDS, MAX_OPENS, PERMISSIONS, PLACES, appIdProblem, refuseUnknownFields, kindProblem, readDeclaration, applyDeclaration, windowOf } from "../node/declaration.mjs";

test("ids follow Flatpak's rules for an application id", () => {
  for (const ok of ["com.rougeos.Dock", "com.rougeos.shell_background", "org.example.App-Name", "a.b.c"]) assert.equal(appIdProblem(ok), undefined, ok);
  for (const [bad, why] of [["com.rougeos", "three"], ["com..rougeos.Dock", "empty"], ["com.rougeos.2Dock", "digit"], ["com.rouge-os.Dock", "not the last"], ["com.rougeos.Dö", "character"], ["", "string"], [`com.rougeos.${"x".repeat(250)}`, "255"]]) {
    assert.match(appIdProblem(bad), new RegExp(why), bad);
  }
});

test("the namespace is ours", () => {
  assert.equal(APP_ID_NAMESPACE, "com.rougeos");
});

function withApp(kit, f) {
  const dir = mkdtempSync(join(tmpdir(), "kit-decl-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "x", ...(kit === undefined ? {} : { kit }) }));
    return f(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("an id outside our namespace is said by the build, never by a start or a package (T883)", () => {
  withApp({ id: "org.example.NotesTrial" }, (dir) => {
    const said = (...args) => spawnSync(process.execPath, args, { cwd: dir, encoding: "utf8" }).stderr;
    const read = `import(${JSON.stringify(new URL("../node/declaration.mjs", import.meta.url).href)}).then((m) => m.readDeclaration())`;
    assert.equal(said("-e", read), "");
    // The folder has no entry file: the build says the id first, and then fails.
    assert.match(said(fileURLToPath(new URL("../node/cli.mjs", import.meta.url)), "build"), /^kit-react build: kit\.id org\.example\.NotesTrial is outside com\.rougeos, our apps' namespace$/m);
  });
});

test("the declaration is read and checked", () => {
  assert.deepEqual(withApp(undefined, readDeclaration), {});
  assert.deepEqual(withApp({ id: "com.rougeos.Dock", name: "Dock", hasWindow: false }, readDeclaration), { id: "com.rougeos.Dock", name: "Dock", hasWindow: false, hasSurfaces: true, readsShellFeed: false, takesSystemKeys: false, runsWithoutWindow: false });
  assert.equal(withApp({ id: "com.rougeos.Painter", hasWindow: false, hasSurfaces: false }, readDeclaration).hasSurfaces, false);
  assert.throws(() => withApp({ hasSurfaces: false }, readDeclaration), /hasSurfaces is false only/);
  assert.throws(() => withApp({ hasWindow: false, hasSurfaces: "no" }, readDeclaration), /hasSurfaces must/);
  // Whether the canvas lists the package's entries (T1654): a field, so packaging takes it.
  assert.throws(() => withApp({ isListedInCanvas: "no" }, readDeclaration), /isListedInCanvas must/);
  assert.doesNotThrow(() => refuseUnknownFields("package.json", { isListedInCanvas: false }));
  // The compositor's feed, only for a piece that asks (T431).
  assert.equal(withApp({ id: "com.rougeos.MenuBar", hasWindow: false, readsShellFeed: true }, readDeclaration).readsShellFeed, true);
  assert.throws(() => withApp({ readsShellFeed: true }, readDeclaration), /readsShellFeed is only for a piece/);
  assert.throws(() => withApp({ hasWindow: true, readsShellFeed: true }, readDeclaration), /readsShellFeed is only for a piece/);
  assert.throws(() => withApp({ hasWindow: false, readsShellFeed: "yes" }, readDeclaration), /readsShellFeed must/);
  // The system keys, on that feed only (T555).
  assert.equal(withApp({ id: "com.rougeos.MenuBar", hasWindow: false, readsShellFeed: true, takesSystemKeys: true }, readDeclaration).takesSystemKeys, true);
  assert.throws(() => withApp({ hasWindow: false, takesSystemKeys: true }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ hasWindow: false, readsShellFeed: true, takesSystemKeys: "yes" }, readDeclaration), /takesSystemKeys must/);
  // Ending itself when it hangs, for a piece only (T2211): an app that hangs is the person's to end.
  assert.equal(withApp({ hasWindow: false, endsWhenHung: true }, readDeclaration).endsWhenHung, true);
  assert.throws(() => withApp({ endsWhenHung: true }, readDeclaration), /endsWhenHung is only for a piece/);
  assert.throws(() => withApp({ hasWindow: false, endsWhenHung: "yes" }, readDeclaration), /endsWhenHung must/);
  // Who locks the screen, asked for on that feed (T1516).
  assert.equal(withApp({ id: "com.rougeos.Lock", hasWindow: false, drawsLock: true }, readDeclaration).drawsLock, true);
  assert.throws(() => withApp({ drawsLock: true }, readDeclaration), /drawsLock is only for a piece/);
  assert.throws(() => withApp({ hasWindow: false, drawsLock: "yes" }, readDeclaration), /drawsLock must/);
  assert.throws(() => withApp({ hasWindow: false, drawsLock: true, readsShellFeed: true }, readDeclaration), /is told nothing else/);
  assert.equal(withApp({ id: "com.rougeos.Setup", hasWindow: false, drawsPersonalSetup: true }, readDeclaration).drawsPersonalSetup, true);
  assert.throws(() => withApp({ drawsPersonalSetup: true }, readDeclaration), /drawsPersonalSetup is only for a piece/);
  assert.throws(() => withApp({ hasWindow: false, drawsPersonalSetup: true, readsShellFeed: true }, readDeclaration), /a line of its own/);
  const locks = { hasWindow: false, readsShellFeed: true, locksScreen: true };
  assert.equal(withApp(locks, readDeclaration).locksScreen, true);
  assert.throws(() => withApp({ ...locks, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...locks, locksScreen: "yes" }, readDeclaration), /locksScreen must/);
  const ends = { hasWindow: false, readsShellFeed: true, ordersSessionEnd: true };
  assert.equal(withApp(ends, readDeclaration).ordersSessionEnd, true);
  assert.throws(() => withApp({ ...ends, readsShellFeed: false }, readDeclaration), /ordersSessionEnd is said/);
  assert.equal(withApp({ id: "com.rougeos.Shell", hasWindow: false, readsShellFeed: true, readsAppStates: true }, readDeclaration).readsAppStates, true);
  assert.throws(() => withApp({ hasWindow: false, readsAppStates: true }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ hasWindow: false, readsShellFeed: true, readsAppStates: 1 }, readDeclaration), /readsAppStates must/);
  // Who shows the menus of the app in front, told on that feed (T741).
  const menus = { hasWindow: false, readsShellFeed: true, showsAppMenus: true };
  assert.equal(withApp(menus, readDeclaration).showsAppMenus, true);
  assert.throws(() => withApp({ ...menus, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...menus, showsAppMenus: "yes" }, readDeclaration), /showsAppMenus must/);
  // The launcher's panel, told on that feed what became of it (T972).
  const launcher = { id: "com.rougeos.Shell", hasWindow: false, readsShellFeed: true, launcherSurface: "launcher" };
  assert.equal(withApp(launcher, readDeclaration).launcherSurface, "launcher");
  assert.throws(() => withApp({ ...launcher, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...launcher, id: undefined }, readDeclaration), /needs kit.id/);
  for (const name of ["", "the launcher", true]) assert.throws(() => withApp({ ...launcher, launcherSurface: name }, readDeclaration), /launcherSurface must/);
  // Who shows what keeps the screen on, told on that feed (T868).
  const awake = { hasWindow: false, readsShellFeed: true, showsAwakeApps: true };
  assert.equal(withApp(awake, readDeclaration).showsAwakeApps, true);
  assert.throws(() => withApp({ ...awake, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...awake, showsAwakeApps: "yes" }, readDeclaration), /showsAwakeApps must/);
  // The column's surface, shown as the compositor moves the desktop's edge (T1732).
  const area = { ...launcher, launcherSurface: undefined, areaSurface: "column" };
  assert.equal(withApp(area, readDeclaration).areaSurface, "column");
  assert.throws(() => withApp({ ...area, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...area, id: undefined }, readDeclaration), /needs kit.id/);
  assert.throws(() => withApp({ ...area, areaSurface: "the column" }, readDeclaration), /areaSurface must/);
  // The dock's surface, for the piece that is told of the person's windows (T2390).
  const dock = { ...launcher, launcherSurface: undefined, dockSurface: "dock" };
  assert.equal(withApp(dock, readDeclaration).dockSurface, "dock");
  assert.throws(() => withApp({ ...dock, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...dock, id: undefined }, readDeclaration), /needs kit.id/);
  for (const name of ["", "the dock", true]) assert.throws(() => withApp({ ...dock, dockSurface: name }, readDeclaration), /dockSurface must/);
  // The surface of the question when memory runs out (T2487).
  const memory = { ...launcher, launcherSurface: undefined, memorySurface: "memory" };
  assert.equal(withApp(memory, readDeclaration).memorySurface, "memory");
  assert.throws(() => withApp({ ...memory, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...memory, id: undefined }, readDeclaration), /needs kit.id/);
  for (const name of ["", "the memory", true]) assert.throws(() => withApp({ ...memory, memorySurface: name }, readDeclaration), /memorySurface must/);
  // The notifications' surface, for the key that goes to what waits (T2431).
  const banners = { ...launcher, launcherSurface: undefined, bannerSurface: "banners" };
  assert.equal(withApp(banners, readDeclaration).bannerSurface, "banners");
  assert.throws(() => withApp({ ...banners, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...banners, id: undefined }, readDeclaration), /needs kit.id/);
  for (const name of ["", "the banners", true]) assert.throws(() => withApp({ ...banners, bannerSurface: name }, readDeclaration), /bannerSurface must/);
  // The list of words, for the piece that is told what a typing method offers (T1922).
  const words = { ...launcher, launcherSurface: undefined, wordsSurface: "words" };
  assert.equal(withApp(words, readDeclaration).wordsSurface, "words");
  assert.throws(() => withApp({ ...words, readsShellFeed: false }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ ...words, id: undefined }, readDeclaration), /needs kit.id/);
  for (const name of ["", "the words", true]) assert.throws(() => withApp({ ...words, wordsSurface: name }, readDeclaration), /wordsSurface must/);
  // The surfaces that keep space from windows, which the session's start waits for (T780).
  const reserving = { id: "com.rougeos.Shell", hasWindow: false, reservingSurfaces: ["menu-bar", "dock"] };
  assert.deepEqual(withApp(reserving, readDeclaration).reservingSurfaces, ["menu-bar", "dock"]);
  assert.throws(() => withApp({ ...reserving, hasWindow: undefined }, readDeclaration), /only for a piece of the desktop/);
  assert.throws(() => withApp({ ...reserving, id: undefined }, readDeclaration), /need kit.id/);
  assert.throws(() => withApp({ ...reserving, drawsLock: true }, readDeclaration), /keeps no space/);
  for (const names of [[], "dock", ["the dock"], [""], [1]]) assert.throws(() => withApp({ ...reserving, reservingSurfaces: names }, readDeclaration), /reservingSurfaces must/);
  assert.equal(withApp({ name: "Tasks" }, readDeclaration).hasWindow, true);
  assert.throws(() => withApp({ id: "Dock" }, readDeclaration), /not an application id/);
  assert.throws(() => withApp({ hasWindow: "no" }, readDeclaration), /hasWindow/);
  assert.deepEqual(withApp({ name: "Files", minSize: [840, 420] }, readDeclaration).minSize, [840, 420]);
  for (const bad of [[840], [840, 420, 1], ["840", 420], [840.5, 420], [0, 420], [840, 10001], "840x420", {}]) {
    assert.throws(() => withApp({ minSize: bad }, readDeclaration), /kit.minSize must be \[width, height\]/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ hasWindow: false, minSize: [100, 100] }, readDeclaration), /minSize is for an app with a window/);
  // An app that runs without a window (T486), only with a window to close.
  assert.equal(withApp({ id: "com.rougeos.Files", hasSettings: true }, readDeclaration).hasSettings, true);
  assert.equal(withApp({ id: "com.rougeos.Files" }, readDeclaration).hasSettings, undefined);
  assert.throws(() => withApp({ id: "com.rougeos.Files", hasSettings: "yes" }, readDeclaration), /hasSettings must/);
  assert.throws(() => withApp({ id: "org.example.Files", hasSettings: true }, readDeclaration), /hasSettings is for our own apps/);
  assert.equal(withApp({ id: "com.rougeos.Files", runsWithoutWindow: true }, readDeclaration).runsWithoutWindow, true);
  assert.equal(withApp({ id: "com.rougeos.Tasks" }, readDeclaration).runsWithoutWindow, false);
  assert.throws(() => withApp({ runsWithoutWindow: "yes" }, readDeclaration), /runsWithoutWindow must/);
  assert.throws(() => withApp({ hasWindow: false, runsWithoutWindow: true }, readDeclaration), /runsWithoutWindow is for an app with a window/);
});

test("the window's first size and title bar are declared, and checked (T561)", () => {
  const decl = withApp({ id: "com.rougeos.Files", minSize: [680, 360], size: [980, 600], titleBar: "hidden" }, readDeclaration);
  assert.deepEqual([decl.size, decl.titleBar], [[980, 600], "hidden"]);
  assert.equal(withApp({ titleBar: "shown" }, readDeclaration).titleBar, "shown");
  const none = withApp({ id: "com.rougeos.Tasks" }, readDeclaration);
  assert.deepEqual([none.size, none.titleBar], [undefined, undefined]);
  for (const bad of [[980], [980, 600, 1], ["980", 600], [980.5, 600], [0, 600], [980, 10001], "980x600", {}]) {
    assert.throws(() => withApp({ size: bad }, readDeclaration), /kit.size must be \[width, height\]/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ minSize: [680, 360], size: [600, 600] }, readDeclaration), /kit.size \[600,600\] is smaller than kit.minSize/);
  assert.throws(() => withApp({ minSize: [680, 360], size: [700, 300] }, readDeclaration), /kit.size .* is smaller than kit.minSize/);
  assert.equal(withApp({ minSize: [680, 360], size: [680, 360] }, readDeclaration).size[0], 680);
  for (const bad of ["Hidden", "none", true, ""]) {
    assert.throws(() => withApp({ titleBar: bad }, readDeclaration), /kit.titleBar must be "shown" or "hidden"/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ hasWindow: false, size: [100, 100] }, readDeclaration), /kit.size is for an app with a window/);
  assert.throws(() => withApp({ hasWindow: false, titleBar: "hidden" }, readDeclaration), /kit.titleBar is for an app with a window/);
});

test("a flag goes over the declaration, the declaration over the environment, then kit's default (T561)", () => {
  const decl = { size: [980, 600], titleBar: "hidden" };
  assert.deepEqual(windowOf(decl), { size: [980, 600], titleBar: "hidden" });
  assert.deepEqual(windowOf(decl, { size: "640x480", titleBar: "shown" }), { size: [640, 480], titleBar: "shown" });
  assert.deepEqual(windowOf(decl, {}, "shown"), { size: [980, 600], titleBar: "hidden" });
  assert.deepEqual(windowOf({}, {}, "hidden"), { size: DEFAULT_SIZE, titleBar: "hidden" });
  assert.deepEqual(windowOf({}), { size: [1000, 760], titleBar: undefined });
  for (const bad of ["980", "980x", "x600", "980x600x1", "0x600", "980x10001", "-1x600", "980.5x600", " 980x600"]) {
    assert.throws(() => windowOf({}, { size: bad }), /--size: expected WIDTHxHEIGHT/, bad);
  }
  assert.throws(() => windowOf({}, { titleBar: "none" }), /--title-bar: expected "shown" or "hidden"/);
});

test("what an app opens is declared, and checked (T558)", () => {
  assert.deepEqual(withApp({ id: "com.rougeos.Files", opens: ["inode/directory"] }, readDeclaration).opens, ["inode/directory"]);
  assert.deepEqual(withApp({ opens: ["image/*", "text/plain", "application/vnd.oasis.opendocument.text", "Image/SVG+XML"] }, readDeclaration).opens, ["image/*", "text/plain", "application/vnd.oasis.opendocument.text", "Image/SVG+XML"]);
  // None, or an empty list: the app opens nothing.
  assert.equal(withApp({ id: "com.rougeos.Tasks" }, readDeclaration).opens, undefined);
  assert.equal(withApp({ opens: [] }, readDeclaration).opens, undefined);
  assert.throws(() => withApp({ opens: "inode/directory" }, readDeclaration), /kit.opens must be a list of MIME types/);
  for (const [bad, why] of [["*/*", "wildcard"], ["*", "type/subtype"], ["text", "type/subtype"], ["text/plain/x", "type/subtype"], ["text/", "subtype"], ["/plain", "type"],
    ["text/pla*", "subtype"], ["image/*.png", "subtype"], ["text/ plain", "subtype"], [".text/plain", "type"], [`text/${"a".repeat(128)}`, "subtype"], [7, "string"], [null, "string"]]) {
    assert.throws(() => withApp({ opens: [bad] }, readDeclaration), new RegExp(`kit.opens: .* is not a MIME type: .*${why.replace("*", "\\*")}`), JSON.stringify(bad));
  }
  assert.throws(() => withApp({ opens: ["text/plain", "Text/Plain"] }, readDeclaration), /Text\/Plain is named twice/);
  assert.throws(() => withApp({ hasWindow: false, opens: ["text/plain"] }, readDeclaration), /kit.opens is for an app with a window/);
  // At most as many kinds as the native side takes (crates/core/src/opens.rs, MAX_DECLARED).
  const many = (n) => Array.from({ length: n }, (_, i) => `application/x-test-${i}`);
  assert.equal(withApp({ opens: many(MAX_OPENS) }, readDeclaration).opens.length, MAX_OPENS);
  assert.throws(() => withApp({ opens: many(MAX_OPENS + 1) }, readDeclaration), new RegExp(`kit.opens names ${MAX_OPENS + 1} kinds; an app declares at most ${MAX_OPENS}`));
  const rust = readFileSync(new URL("../../../crates/core/src/opens.rs", import.meta.url), "utf8");
  assert.match(rust, new RegExp(`pub const MAX_DECLARED: usize = ${MAX_OPENS};`), "the native side's bound is this one");
  assert.equal(kindProblem(`text/${"a".repeat(127)}`), undefined);
});

test("the place an app opens files and folders in is declared by a word, and checked (T630)", () => {
  const files = { id: "com.rougeos.Files", opens: ["inode/directory"] };
  assert.equal(withApp({ ...files, opensWithin: "home" }, readDeclaration).opensWithin, "home");
  assert.equal(withApp(files, readDeclaration).opensWithin, undefined);
  for (const bad of ["Home", "", "~", "/home/user", "documents", ["home"], true, null]) {
    assert.throws(() => withApp({ ...files, opensWithin: bad }, readDeclaration), /kit.opensWithin must be "home", not /, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ opensWithin: "home" }, readDeclaration), /kit.opensWithin is for an app that opens files or folders/);
  assert.throws(() => withApp({ opens: [], opensWithin: "home" }, readDeclaration), /kit.opensWithin is for an app that opens files or folders/);
  // The native side knows every word of the launcher's.
  const rust = readFileSync(new URL("../../../crates/core/src/opens.rs", import.meta.url), "utf8");
  for (const place of PLACES) assert.match(rust, new RegExp(`^            "${place}" => Ok\\(Within\\(`, "m"), place);
});

test("an app says with true that it only shows files, with or without kinds it opens (D239, T920)", () => {
  const viewer = { id: "com.rougeos.Preview", opens: ["image/png"] };
  assert.equal(withApp({ ...viewer, opensReadOnly: true }, readDeclaration).opensReadOnly, true);
  assert.equal(withApp({ id: "com.rougeos.Mail", opensReadOnly: true }, readDeclaration).opensReadOnly, true);
  for (const editor of [viewer, { ...viewer, opensReadOnly: false }]) assert.ok(!("opensReadOnly" in withApp(editor, readDeclaration)));
  for (const bad of ["true", "", 1, null, ["image/png"]]) {
    assert.throws(() => withApp({ ...viewer, opensReadOnly: bad }, readDeclaration), /kit.opensReadOnly must be true or false/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ hasWindow: false, opensReadOnly: true }, readDeclaration), /kit.opensReadOnly is for an app with a window/);
});

test("only Settings declares the links to its pages, and no app another scheme (T646)", () => {
  const settings = { id: "com.rougeos.Settings", links: ["rouge-settings"] };
  assert.deepEqual(withApp(settings, readDeclaration).links, ["rouge-settings"]);
  for (const id of ["com.rougeos.Settings", "com.rougeos.Files"]) {
    assert.throws(() => withApp({ id, links: [] }, readDeclaration), /kit.links names no scheme/, id);
  }
  for (const id of ["com.rougeos.Files", "com.rougeos.Settings.Other", undefined]) {
    assert.throws(() => withApp({ id, links: ["rouge-settings"] }, readDeclaration), /kit.links: rouge-settings belongs to com.rougeos.Settings/, id);
  }
  for (const bad of ["https", "file", "Rouge-Settings", "rouge-settings:", "", "toString", 7, null, ["rouge-settings"]]) {
    assert.throws(() => withApp({ ...settings, links: [bad] }, readDeclaration), /kit.links: .* is not a scheme an app may take/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ ...settings, links: "rouge-settings" }, readDeclaration), /kit.links must be a list/);
  assert.throws(() => withApp({ ...settings, links: ["rouge-settings", "rouge-settings"] }, readDeclaration), /named twice/);
  assert.throws(() => withApp({ ...settings, hasWindow: false }, readDeclaration), /kit.links is for an app with a window/);
  // Nor as a kind of file it opens, which would put it in the desktop entry all the same.
  for (const kind of ["x-scheme-handler/https", "X-Scheme-Handler/rouge-settings", "x-scheme-handler/*"]) {
    assert.throws(() => withApp({ opens: [kind] }, readDeclaration), /is a scheme of links/, kind);
  }
});

test("the app's one compiled helper has a plain name and a purpose (T2067)", () => {
  const helper = { name: "catalog-reader", purpose: "Reads the catalog of apps" };
  assert.deepEqual(withApp({ helper }, readDeclaration).helper, helper);
  assert.equal(withApp({}, readDeclaration).helper, undefined);
  for (const name of [undefined, "", "Reader", "-reader", "reader-", "a--b", "../reader", "a/b", "a.b", "a b", "1st", "a".repeat(33), ["a"]]) {
    assert.throws(() => withApp({ helper: { ...helper, name } }, readDeclaration), /kit\.helper\.name must be/, String(name));
  }
  for (const purpose of [undefined, "", " ", "a\nb", 1]) assert.throws(() => withApp({ helper: { ...helper, purpose } }, readDeclaration), /kit\.helper\.purpose must be one line/);
  for (const none of [null, "catalog-reader", [helper, helper]]) assert.throws(() => withApp({ helper: none }, readDeclaration), /kit\.helper\.name must be/);
  assert.throws(() => withApp({ helper: { ...helper, args: [] } }, readDeclaration), /a field other than name and purpose: args/);
  assert.throws(() => withApp({ helper, hasWindow: false }, readDeclaration), /kit\.helper is for an app with a window/);
});

test("the launcher names the app's helper where it lies, and none that is not there", () => {
  const helper = { name: "catalog-reader", purpose: "Reads the catalog of apps" };
  const saved = { ...process.env };
  const dir = mkdtempSync(join(tmpdir(), "kit-helper-"));
  const put = (path) => { mkdirSync(dirname(join(dir, path)), { recursive: true }); writeFileSync(join(dir, path), ""); return join(dir, path); };
  const told = (decl) => { applyDeclaration({ id: "com.rougeos.Tasks", ...decl }, { dir }); return process.env.KIT_APP_HELPER; };
  try {
    process.env.KIT_APP_HELPER = "/usr/bin/true"; // from outside: never believed
    assert.equal(told({ helper }), undefined);
    const built = put("catalog-reader/target/release/catalog-reader");
    assert.equal(told({ helper }), built);
    const packaged = put("bin/catalog-reader");
    assert.equal(told({ helper }), packaged);
    assert.equal(told({}), undefined);
  } finally {
    process.env = saved;
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the launcher's environment follows the declaration", () => {
  const saved = { ...process.env };
  try {
    delete process.env.KIT_APP_ID;
    delete process.env.KIT_SHELL;
    delete process.env.KIT_TITLE;
    applyDeclaration({ id: "com.rougeos.Dock", name: "Dock", hasWindow: false }, { dev: true });
    assert.equal(process.env.KIT_APP_ID, "com.rougeos.Dock.Devel");
    assert.equal(process.env.KIT_SHELL, "1");
    assert.equal(process.env.KIT_TITLE, "Dock");
    delete process.env.KIT_SHELL;
    applyDeclaration({ id: "com.rougeos.Tasks", hasWindow: true });
    assert.equal(process.env.KIT_APP_ID, "com.rougeos.Tasks");
    assert.equal(process.env.KIT_SHELL, undefined);
    assert.equal(process.env.KIT_MIN_SIZE, undefined);
    applyDeclaration({ id: "com.rougeos.prototypes.Files", minSize: [840, 420] });
    assert.equal(process.env.KIT_MIN_SIZE, "840x420");
    applyDeclaration({ id: "com.rougeos.Tasks" });
    assert.equal(process.env.KIT_MIN_SIZE, undefined);
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, undefined);
    applyDeclaration({ id: "com.rougeos.Files", runsWithoutWindow: true });
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, "1");
    applyDeclaration({ id: "com.rougeos.Tasks", runsWithoutWindow: false });
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, undefined);
    assert.equal(process.env.KIT_OPENS, undefined);
    applyDeclaration({ id: "com.rougeos.Files", opens: ["inode/directory", "image/*"] });
    assert.equal(process.env.KIT_OPENS, "inode/directory,image/*");
    assert.equal(process.env.KIT_OPENS_WITHIN, undefined);
    applyDeclaration({ id: "com.rougeos.Files", opens: ["inode/directory"], opensWithin: "home" });
    assert.equal(process.env.KIT_OPENS_WITHIN, "home");
    assert.equal(process.env.KIT_LINKS, undefined);
    applyDeclaration({ id: "com.rougeos.Settings", links: ["rouge-settings"] });
    for (const none of [{}, { links: [] }]) {
      assert.equal((applyDeclaration({ id: "com.rougeos.Settings", links: ["rouge-settings"] }), process.env.KIT_LINKS), "rouge-settings");
      applyDeclaration({ id: "com.rougeos.Settings", ...none });
      assert.equal(process.env.KIT_LINKS, undefined);
    }
    applyDeclaration({ id: "com.rougeos.Tasks" });
    assert.equal(process.env.KIT_OPENS, undefined);
    assert.equal(process.env.KIT_OPENS_WITHIN, undefined);
  } finally {
    process.env = saved;
  }
});

test("an id whose unit name would be over systemd's 255 bytes is refused when the app is built or started", () => {
  assert.throws(() => withApp({ id: `com.rougeos.a${"-b".repeat(60)}` }, readDeclaration), /255/);
  assert.equal(withApp({ id: `com.rougeos.${"a".repeat(230)}` }, readDeclaration).id.length, 242);
});

test("kit.usesNetwork: a boolean, and not one of the permissions", () => {
  const read = (kit) => withApp(kit, readDeclaration);
  assert.equal(read({ usesNetwork: true }).usesNetwork, true);
  assert.equal(read({ usesNetwork: false }).usesNetwork, undefined);
  assert.equal(read({}).usesNetwork, undefined);
  for (const wrong of ["yes", 1, null]) assert.throws(() => read({ usesNetwork: wrong }), /kit\.usesNetwork must be true or false/, String(wrong));
  assert.ok(DECLARED_FIELDS.includes("usesNetwork"));
  assert.ok(!PERMISSIONS.includes("network"));
});

test("kit.playsSound: a boolean", () => {
  const read = (kit) => withApp(kit, readDeclaration);
  assert.equal(read({ playsSound: true }).playsSound, true);
  assert.equal(read({ playsSound: false }).playsSound, undefined);
  assert.throws(() => read({ playsSound: "yes" }), /playsSound must be true or false/);
});

test("kit.usesEnvironmentSessions: a boolean, for Terminal alone, with a window", () => {
  const read = (kit) => withApp(kit, readDeclaration);
  assert.equal(read({ id: "com.rougeos.Terminal", usesEnvironmentSessions: true }).usesEnvironmentSessions, true);
  assert.equal(read({ id: "com.rougeos.Terminal", usesEnvironmentSessions: false }).usesEnvironmentSessions, undefined);
  assert.throws(() => read({ id: "com.rougeos.Terminal", usesEnvironmentSessions: "yes" }), /usesEnvironmentSessions must be true or false/);
  assert.throws(() => read({ id: "com.rougeos.Terminal", hasWindow: false, usesEnvironmentSessions: true }), /usesEnvironmentSessions is for an app with a window/);
  for (const id of ["com.rougeos.Software", "com.rougeos.terminal", "com.rougeos.Terminal.Extra", "org.example.Terminal", undefined]) {
    assert.throws(() => read({ id, usesEnvironmentSessions: true }), /usesEnvironmentSessions is for com\.rougeos\.Terminal alone/, String(id));
  }
});

test("kit.usesAppsService: a boolean, for an app of ours with a window", () => {
  const read = (kit) => withApp(kit, readDeclaration);
  assert.equal(read({ id: "com.rougeos.Software", usesAppsService: true }).usesAppsService, true);
  assert.equal(read({ id: "com.rougeos.Software", usesAppsService: false }).usesAppsService, undefined);
  assert.throws(() => read({ id: "com.rougeos.Software", usesAppsService: "xdg-run/x" }), /usesAppsService must be true or false/);
  assert.throws(() => read({ id: "com.rougeos.Software", hasWindow: false, usesAppsService: true }), /usesAppsService is for an app with a window/);
  for (const id of ["org.example.Software", "com.rougeosx.Software", undefined]) {
    assert.throws(() => read({ id, usesAppsService: true }), /usesAppsService is for our own apps/, String(id));
  }
});
