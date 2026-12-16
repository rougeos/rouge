// Entry discovery: which files are found, how they are described, ids, --only patterns, titles
// and the module the canvas imports.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { findEntryFiles, describeFile, entryId, matchesOnly, titleFromExport, entriesModule, isInside } from "../node/discover.mjs";

function tree() {
  const root = mkdtempSync(join(tmpdir(), "canvas-discover-"));
  const files = {
    "app/src/Button.canvas.tsx": "",
    "app/src/screens/Inbox.canvas.tsx": "",
    "app/src/Button.tsx": "",
    "app/src/notes.canvas.ts": "",
    "app/node_modules/pkg/x.canvas.tsx": "",
    "app/dist/y.canvas.tsx": "",
    "app/.hidden/z.canvas.tsx": "",
    "other/Thing.canvas.tsx": "",
  };
  for (const [p, c] of Object.entries(files)) {
    mkdirSync(join(root, p, ".."), { recursive: true });
    writeFileSync(join(root, p), c);
  }
  return root;
}

test("finds *.canvas.tsx under folders, skipping dependencies, output and hidden folders", () => {
  const root = tree();
  try {
    const found = findEntryFiles([join(root, "app")]).map((f) => f.slice(root.length + 1));
    assert.deepEqual(found, ["app/src/Button.canvas.tsx", "app/src/screens/Inbox.canvas.tsx"]);
    const both = findEntryFiles([join(root, "app"), join(root, "other"), join(root, "app/src")]);
    assert.equal(both.length, 3, "a file found through two folders is listed once");
    const one = findEntryFiles([join(root, "other/Thing.canvas.tsx")]);
    assert.equal(one.length, 1, "a file can be named directly");
    assert.throws(() => findEntryFiles([join(root, "missing")]), /no such folder/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("describes a file relative to the folder it was found in, with a default group", () => {
  const root = tree();
  try {
    const app = join(root, "app"), other = join(root, "other");
    const f = join(app, "src/screens/Inbox.canvas.tsx");
    assert.deepEqual(describeFile(f, [app]), { file: f, root: app, rel: "src/screens/Inbox.canvas.tsx", group: "Inbox" });
    assert.equal(describeFile(f, [app, other]).group, "app/Inbox", "several folders: the folder's name comes first");
    assert.equal(describeFile(f, [root, app]).root, app, "the closest folder wins");
    assert.ok(isInside(f, root) && !isInside(other, app));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("ids, --only patterns and titles", () => {
  assert.equal(entryId("src/Button.canvas.tsx", "Primary"), "src/Button.canvas.tsx#Primary");
  const e = { id: "src/Button.canvas.tsx#Primary", group: "Components/Button", title: "Primary" };
  assert.ok(matchesOnly(undefined, e));
  assert.ok(matchesOnly("button", e), "case-insensitive substring of group/title");
  assert.ok(matchesOnly("components/*/primary", e), "wildcards");
  assert.ok(matchesOnly("Button.canvas.tsx#", e), "the id");
  assert.ok(matchesOnly("nothing, primary", e), "a list");
  assert.ok(!matchesOnly("dialog", e));
  assert.ok(!matchesOnly("a.c", { id: "x", group: "abc", title: "t" }), "dots are literal");
  assert.equal(titleFromExport("PrimaryButton"), "Primary button");
  assert.equal(titleFromExport("with_URL"), "With URL");
});

test("the entries module lists every file with a lazy import, and accepts hot updates", () => {
  const root = tree();
  try {
    const code = entriesModule([join(root, "app")]);
    assert.match(code, /export const files = \[/);
    assert.equal((code.match(/load: \(\) => import\(/g) ?? []).length, 2);
    assert.match(code, /import\.meta\.hot\.accept/);
    assert.doesNotMatch(entriesModule([join(root, "app")], { hot: false }), /import\.meta\.hot/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
