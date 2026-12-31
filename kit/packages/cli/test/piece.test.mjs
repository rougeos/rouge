// A shell piece's file (node/piece.mjs): what kit-react shell-piece writes for the compositor.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, rmSync, readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { shellPiece, shellPieceOf, pathProblem, DEFAULT_LAUNCHER } from "../node/piece.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const background = join(here, "..", "..", "..", "..", "desktop", "apps", "shell-background");
const cli = join(here, "..", "node", "cli.mjs");

test("the background's piece is made from its own package.json", () => {
  const text = shellPieceOf(background, { name: "background", installed: "/usr/lib/rouge/apps/background", order: 10 });
  assert.equal(
    text,
    [
      "# Background (com.rougeos.Background): written by kit-react shell-piece from the app's package.json; do not edit.",
      `command = ${DEFAULT_LAUNCHER} start --app /usr/lib/rouge/apps/background --bundle /usr/lib/rouge/apps/background/dist/app.mjs`,
      "order = 10",
      "",
    ].join("\n"),
  );
});

test("the file is in the compositor's format: command and order, nothing else", () => {
  const text = shellPiece({ hasWindow: false, name: "Dock" }, { name: "dock", installed: "/opt/dock/", launcher: "/opt/bin/kit-react" });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order"]);
  assert.match(text, /^command = \/opt\/bin\/kit-react start --app \/opt\/dock --bundle \/opt\/dock\/dist\/app\.mjs$/m);
  assert.match(text, /^order = 500$/m);
});

test("a piece that keeps space from windows says so (T351)", () => {
  const text = shellPiece({ hasWindow: false, name: "Strip" }, { name: "dev-strip", installed: "/opt/strip", launcher: "/opt/bin/kit-react", order: 90, reserves: true });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "reserves"]);
  assert.match(text, /^reserves = yes$/m);
});

test("a piece names its surfaces that keep space, each as the compositor knows it (T780)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", reservingSurfaces: ["menu-bar", "dock"] };
  // Said by the declaration alone, and once with the flag too.
  for (const reserves of [false, true]) {
    const lines = shellPiece(decl, { name: "shell", installed: "/opt/shell", order: 20, reserves }).split("\n");
    assert.deepEqual(lines.filter((l) => /^(reserves|zones) /.test(l)), ["reserves = yes", "zones = com.rougeos.Shell.menu-bar com.rougeos.Shell.dock"]);
  }
  assert.doesNotMatch(shellPiece({ ...decl, reservingSurfaces: undefined }, { name: "shell", installed: "/opt/shell", reserves: true }), /zones/);
});

test("a piece that reads the compositor's feed says so, and only that one (T431)", () => {
  const text = shellPiece({ hasWindow: false, name: "Menu bar", readsShellFeed: true }, { name: "menu-bar", installed: "/opt/bar", launcher: "/opt/bin/kit-react", order: 20, reserves: true });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "reserves", "feed"]);
  assert.match(text, /^feed = yes$/m);
  assert.doesNotMatch(shellPiece({ hasWindow: false, name: "Strip", readsShellFeed: false }, { name: "dev-strip", installed: "/opt/strip" }), /feed/);
  assert.doesNotMatch(shellPieceOf(background, { name: "background", installed: "/usr/lib/rouge/apps/background" }), /feed/);
});

test("the piece that takes the system keys says so after its feed (T555)", () => {
  const text = shellPiece({ hasWindow: false, name: "Menu bar", readsShellFeed: true, takesSystemKeys: true }, { name: "menu-bar", installed: "/opt/bar", launcher: "/opt/bin/kit-react", order: 20, reserves: true });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "reserves", "feed", "keys"]);
  assert.match(text, /^keys = system$/m);
  assert.doesNotMatch(shellPiece({ hasWindow: false, name: "Menu bar", readsShellFeed: true }, { name: "menu-bar", installed: "/opt/bar" }), /keys/);
});

test("the piece whose menu locks the screen says so after its feed (T1516)", () => {
  const decl = { hasWindow: false, name: "Desktop", readsShellFeed: true, locksScreen: true };
  const text = shellPiece(decl, { name: "shell", installed: "/opt/shell", launcher: "/opt/bin/kit-react", order: 20 });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "feed", "may_lock"]);
  assert.match(text, /^may_lock = yes$/m);
  assert.match(shellPiece({ ...decl, ordersSessionEnd: true }, { name: "shell", installed: "/opt/shell" }), /^ends = yes$/m);
  assert.doesNotMatch(shellPiece({ ...decl, locksScreen: undefined }, { name: "shell", installed: "/opt/shell" }), /lock/);
});

test("the piece that draws the locked screen says so, and keeps no space (T2218)", () => {
  const decl = { hasWindow: false, name: "Lock", drawsLock: true };
  const text = shellPiece(decl, { name: "lock", installed: "/opt/lock", launcher: "/opt/bin/kit-react", order: 30 });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "lock"]);
  assert.match(text, /^lock = yes$/m);
  assert.throws(() => shellPiece(decl, { name: "lock", installed: "/opt/lock", reserves: true }), /keeps no space/);
});

test("the piece that draws personal setup says so (T2964)", () => {
  const text = shellPiece({ hasWindow: false, name: "Setup", drawsPersonalSetup: true }, { name: "setup", installed: "/opt/setup" });
  assert.match(text, /^personal_setup = yes$/m);
  assert.doesNotMatch(text, /^feed|^lock/m);
});

test("the piece that starts the last session's apps says so (T426)", () => {
  const decl = { hasWindow: false, name: "Desktop", readsShellFeed: true, restoresApps: true };
  const text = shellPiece(decl, { name: "shell", installed: "/opt/shell", launcher: "/opt/bin/kit-react", order: 20 });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "feed", "restores"]);
  assert.match(text, /^restores = yes$/m);
  assert.doesNotMatch(shellPiece({ ...decl, restoresApps: undefined }, { name: "shell", installed: "/opt/shell" }), /restores/);
});

test("the piece that shows what keeps the screen on says so (T868)", () => {
  const decl = { hasWindow: false, name: "Desktop", readsShellFeed: true, showsAwakeApps: true };
  const text = shellPiece(decl, { name: "shell", installed: "/opt/shell", launcher: "/opt/bin/kit-react", order: 20 });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "feed", "awake"]);
  assert.match(text, /^awake = yes$/m);
  assert.doesNotMatch(shellPiece({ ...decl, showsAwakeApps: undefined }, { name: "shell", installed: "/opt/shell" }), /awake/);
});

test("the piece that is told how each app is says so (T662)", () => {
  const decl = { hasWindow: false, name: "Desktop", readsShellFeed: true, readsAppStates: true };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\napps = yes$/m);
  assert.doesNotMatch(shellPiece({ ...decl, readsAppStates: undefined }, { name: "shell", installed: "/opt/shell" }), /apps =/);
});

test("the piece that shows the menus of the app in front says so (T741)", () => {
  const decl = { hasWindow: false, name: "Desktop", readsShellFeed: true, showsAppMenus: true };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\napp_menus = yes$/m);
  assert.doesNotMatch(shellPiece({ ...decl, showsAppMenus: undefined }, { name: "shell", installed: "/opt/shell" }), /app_menus/);
});

test("the piece with the launcher names its panel as the compositor knows it (T972)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", readsShellFeed: true, takesSystemKeys: true, launcherSurface: "launcher", areaSurface: "column" };
  const text = shellPiece(decl, { name: "shell", installed: "/opt/shell", launcher: "/opt/bin/kit-react", order: 20, reserves: true });
  const keys = text.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.split("=")[0].trim());
  assert.deepEqual(keys, ["command", "order", "reserves", "feed", "keys", "launcher", "area"]);
  assert.match(text, /^area = com\.rougeos\.Shell\.column$/m);
  assert.match(text, /^launcher = com\.rougeos\.Shell\.launcher$/m);
  assert.doesNotMatch(shellPiece({ ...decl, launcherSurface: undefined }, { name: "shell", installed: "/opt/shell" }), /^launcher/m);
});

test("the piece that shows the dock names it as the compositor knows it, and no other says anything of it (T2390)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", readsShellFeed: true, dockSurface: "dock" };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\ndock = com\.rougeos\.Shell\.dock$/m);
  assert.doesNotMatch(shellPiece({ ...decl, dockSurface: undefined }, { name: "shell", installed: "/opt/shell" }), /^dock/m);
});

test("the piece that shows notifications names their surface as the compositor knows it (T2431)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", readsShellFeed: true, bannerSurface: "banners" };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\nbanners = com\.rougeos\.Shell\.banners$/m);
  assert.doesNotMatch(shellPiece({ ...decl, bannerSurface: undefined }, { name: "shell", installed: "/opt/shell" }), /^banners/m);
});

test("the piece that shows the words of a typing method names the surface, and no other says anything of it (T1922)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", readsShellFeed: true, wordsSurface: "words" };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\nwords = com\.rougeos\.Shell\.words$/m);
  assert.doesNotMatch(shellPiece({ ...decl, wordsSurface: undefined }, { name: "shell", installed: "/opt/shell" }), /^words/m);
});

test("the piece that asks when memory runs out names its surface, and no other says anything of it (T2487)", () => {
  const decl = { id: "com.rougeos.Shell", hasWindow: false, name: "Desktop", readsShellFeed: true, memorySurface: "memory" };
  assert.match(shellPiece(decl, { name: "shell", installed: "/opt/shell" }), /^feed = yes\nmemory = com\.rougeos\.Shell\.memory$/m);
  assert.doesNotMatch(shellPiece({ ...decl, memorySurface: undefined }, { name: "shell", installed: "/opt/shell" }), /^memory/m);
});

test("an app with a window gets no piece", () => {
  assert.throws(() => shellPiece({ hasWindow: true }, { name: "tasks", installed: "/opt/tasks" }), /has a window/);
  assert.throws(() => shellPiece({}, { name: "tasks", installed: "/opt/tasks" }), /has a window/);
});

test("paths must be absolute and hold no blank; the reason is given", () => {
  const decl = { hasWindow: false };
  assert.throws(() => shellPiece(decl, { name: "bg", installed: "apps/bg" }), /--installed "apps\/bg" is not an absolute path/);
  assert.throws(() => shellPiece(decl, { name: "bg", installed: "/opt/my apps/bg" }), /--installed .* holds a blank/);
  assert.throws(() => shellPiece(decl, { name: "bg", installed: "/opt/bg", launcher: "kit-react" }), /--launcher "kit-react" is not an absolute path/);
  assert.throws(() => shellPiece(decl, { name: "bg", installed: "/opt/bg", bundle: "dist/my app.mjs" }), /the bundle .* holds a blank/);
  assert.throws(() => shellPiece(decl, { name: "bg" }), /--installed is missing/);
  assert.equal(pathProblem("x", "/a/b"), undefined);
});

test("name and order are checked as the compositor checks them", () => {
  const decl = { hasWindow: false };
  assert.throws(() => shellPiece(decl, { name: "menu bar", installed: "/opt/m" }), /--name/);
  assert.throws(() => shellPiece(decl, { name: "", installed: "/opt/m" }), /--name/);
  assert.throws(() => shellPiece(decl, { name: "m", installed: "/opt/m", order: 1000 }), /--order/);
  assert.throws(() => shellPiece(decl, { name: "m", installed: "/opt/m", order: "1.5" }), /--order/);
  assert.match(shellPiece(decl, { name: "m", installed: "/opt/m", order: "0" }), /^order = 0$/m);
});

test("kit-react shell-piece writes the file, and refuses with the reason", () => {
  const dir = mkdtempSync(join(tmpdir(), "kit-piece-"));
  try {
    const out = join(dir, "background.shell");
    execFileSync(process.execPath, [cli, "shell-piece", "--name", "background", "--installed", "/usr/lib/rouge/apps/background", "--order", "10", "--out", out], { cwd: background });
    assert.match(readFileSync(out, "utf8"), /^command = \/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/background /m);
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "tasks", kit: { id: "com.rougeos.Tasks" } }));
    let err;
    try {
      execFileSync(process.execPath, [cli, "shell-piece", "--name", "tasks", "--installed", "/opt/tasks"], { cwd: dir, stdio: "pipe" });
    } catch (e) {
      err = e;
    }
    assert.equal(err?.status, 1);
    assert.match(String(err.stderr), /kit-react shell-piece: the app has a window/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
