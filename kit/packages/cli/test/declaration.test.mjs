// The app's declaration (node/declaration.mjs): the id's rules, the namespace, what the launcher
// sets from it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { APP_ID_NAMESPACE, appIdProblem, readDeclaration, applyDeclaration } from "../node/declaration.mjs";

test("ids follow Flatpak's rules for an application id", () => {
  for (const ok of ["io.rouge.Dock", "io.rouge.shell_background", "org.example.App-Name", "a.b.c"]) assert.equal(appIdProblem(ok), undefined, ok);
  for (const [bad, why] of [["io.rouge", "three"], ["io..rouge.Dock", "empty"], ["io.rouge.2Dock", "digit"], ["io.rou-ge.Dock", "not the last"], ["io.rouge.Dö", "character"], ["", "string"], [`io.rouge.${"x".repeat(250)}`, "255"]]) {
    assert.match(appIdProblem(bad), new RegExp(why), bad);
  }
});

test("the namespace is ours", () => {
  assert.equal(APP_ID_NAMESPACE, "io.rouge");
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

test("the declaration is read and checked", () => {
  assert.deepEqual(withApp(undefined, readDeclaration), {});
  assert.deepEqual(withApp({ id: "io.rouge.Dock", name: "Dock", hasWindow: false }, readDeclaration), { id: "io.rouge.Dock", name: "Dock", hasWindow: false, hasSurfaces: true, readsShellFeed: false, takesSystemKeys: false, runsWithoutWindow: false });
  assert.equal(withApp({ id: "io.rouge.Painter", hasWindow: false, hasSurfaces: false }, readDeclaration).hasSurfaces, false);
  assert.throws(() => withApp({ hasSurfaces: false }, readDeclaration), /hasSurfaces is false only/);
  assert.throws(() => withApp({ hasWindow: false, hasSurfaces: "no" }, readDeclaration), /hasSurfaces must/);
  // The compositor's feed, only for a piece that asks (T431).
  assert.equal(withApp({ id: "io.rouge.MenuBar", hasWindow: false, readsShellFeed: true }, readDeclaration).readsShellFeed, true);
  assert.throws(() => withApp({ readsShellFeed: true }, readDeclaration), /readsShellFeed is only for a piece/);
  assert.throws(() => withApp({ hasWindow: true, readsShellFeed: true }, readDeclaration), /readsShellFeed is only for a piece/);
  assert.throws(() => withApp({ hasWindow: false, readsShellFeed: "yes" }, readDeclaration), /readsShellFeed must/);
  // The system keys, on that feed only (T555).
  assert.equal(withApp({ id: "io.rouge.MenuBar", hasWindow: false, readsShellFeed: true, takesSystemKeys: true }, readDeclaration).takesSystemKeys, true);
  assert.throws(() => withApp({ hasWindow: false, takesSystemKeys: true }, readDeclaration), /needs kit.readsShellFeed/);
  assert.throws(() => withApp({ hasWindow: false, readsShellFeed: true, takesSystemKeys: "yes" }, readDeclaration), /takesSystemKeys must/);
  assert.equal(withApp({ name: "Tasks" }, readDeclaration).hasWindow, true);
  assert.throws(() => withApp({ id: "Dock" }, readDeclaration), /not an application id/);
  assert.throws(() => withApp({ hasWindow: "no" }, readDeclaration), /hasWindow/);
  assert.deepEqual(withApp({ name: "Files", minSize: [840, 420] }, readDeclaration).minSize, [840, 420]);
  for (const bad of [[840], [840, 420, 1], ["840", 420], [840.5, 420], [0, 420], [840, 10001], "840x420", {}]) {
    assert.throws(() => withApp({ minSize: bad }, readDeclaration), /kit.minSize must be \[width, height\]/, JSON.stringify(bad));
  }
  assert.throws(() => withApp({ hasWindow: false, minSize: [100, 100] }, readDeclaration), /minSize is for an app with a window/);
  // An app that runs without a window (T486), only with a window to close.
  assert.equal(withApp({ id: "io.rouge.Files", runsWithoutWindow: true }, readDeclaration).runsWithoutWindow, true);
  assert.equal(withApp({ id: "io.rouge.Tasks" }, readDeclaration).runsWithoutWindow, false);
  assert.throws(() => withApp({ runsWithoutWindow: "yes" }, readDeclaration), /runsWithoutWindow must/);
  assert.throws(() => withApp({ hasWindow: false, runsWithoutWindow: true }, readDeclaration), /runsWithoutWindow is for an app with a window/);
});

test("the launcher's environment follows the declaration", () => {
  const saved = { ...process.env };
  try {
    delete process.env.KIT_APP_ID;
    delete process.env.KIT_SHELL;
    delete process.env.KIT_TITLE;
    applyDeclaration({ id: "io.rouge.Dock", name: "Dock", hasWindow: false }, { dev: true });
    assert.equal(process.env.KIT_APP_ID, "io.rouge.Dock.Devel");
    assert.equal(process.env.KIT_SHELL, "1");
    assert.equal(process.env.KIT_TITLE, "Dock");
    delete process.env.KIT_SHELL;
    applyDeclaration({ id: "io.rouge.Tasks", hasWindow: true });
    assert.equal(process.env.KIT_APP_ID, "io.rouge.Tasks");
    assert.equal(process.env.KIT_SHELL, undefined);
    assert.equal(process.env.KIT_MIN_SIZE, undefined);
    applyDeclaration({ id: "io.rouge.prototypes.Files", minSize: [840, 420] });
    assert.equal(process.env.KIT_MIN_SIZE, "840x420");
    applyDeclaration({ id: "io.rouge.Tasks" });
    assert.equal(process.env.KIT_MIN_SIZE, undefined);
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, undefined);
    applyDeclaration({ id: "io.rouge.Files", runsWithoutWindow: true });
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, "1");
    applyDeclaration({ id: "io.rouge.Tasks", runsWithoutWindow: false });
    assert.equal(process.env.KIT_RUNS_WITHOUT_WINDOW, undefined);
  } finally {
    process.env = saved;
  }
});

test("an id whose unit name would be over systemd's 255 bytes is refused when the app is built or started", () => {
  assert.throws(() => withApp({ id: `io.rouge.a${"-b".repeat(60)}` }, readDeclaration), /255/);
  assert.equal(withApp({ id: `io.rouge.${"a".repeat(230)}` }, readDeclaration).id.length, 239);
});
