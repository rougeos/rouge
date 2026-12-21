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
  assert.deepEqual(withApp({ id: "io.rouge.Dock", name: "Dock", hasWindow: false }, readDeclaration), { id: "io.rouge.Dock", name: "Dock", hasWindow: false, hasSurfaces: true });
  assert.equal(withApp({ id: "io.rouge.Painter", hasWindow: false, hasSurfaces: false }, readDeclaration).hasSurfaces, false);
  assert.throws(() => withApp({ hasSurfaces: false }, readDeclaration), /hasSurfaces is false only/);
  assert.throws(() => withApp({ hasWindow: false, hasSurfaces: "no" }, readDeclaration), /hasSurfaces must/);
  assert.equal(withApp({ name: "Tasks" }, readDeclaration).hasWindow, true);
  assert.throws(() => withApp({ id: "Dock" }, readDeclaration), /not an application id/);
  assert.throws(() => withApp({ hasWindow: "no" }, readDeclaration), /hasWindow/);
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
  } finally {
    process.env = saved;
  }
});
