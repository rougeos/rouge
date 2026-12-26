// kit-react create (node/create.mjs): the copy of the template app, what changes in it, what is
// refused, and that the copy bundles. Starting the copy in a window and driving it is the behaviour
// part `template` (packages/cli/test/template.sh), which needs a display.
import { test, after } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmdirSync, rmSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { APPS, createApp, KIT, TEMPLATE } from "../node/create.mjs";
import { bundle } from "../node/build.mjs";

// Inside kit/, where the packages are found too; tests/run is the tests' own gitignored folder.
mkdirSync(join(KIT, "tests", "run"), { recursive: true });
const ROOT = mkdtempSync(join(KIT, "tests", "run", "create-"));
// And one in the repository's apps/, where our apps live, removed after.
const SIBLING = join(APPS, `create-test-${process.pid}`);
const hadApps = existsSync(APPS);
after(() => {
  rmSync(ROOT, { recursive: true, force: true });
  rmSync(SIBLING, { recursive: true, force: true });
  if (!hadApps) try { rmdirSync(APPS); } catch {} // only when empty
});

/** The files under `dir`, relative to it, without what a build or an install makes. */
const walk = (dir) => {
  const out = [];
  const go = (d) => {
    for (const e of readdirSync(d)) {
      if (e === "dist" || e === "node_modules") continue;
      const p = join(d, e);
      if (statSync(p).isDirectory()) go(p);
      else out.push(relative(dir, p));
    }
  };
  go(dir);
  return out.sort();
};

test("a new app is the template with its own id, name, files and canvas group", async () => {
  const dir = createApp({ folder: join(ROOT, "hello-notes"), id: "com.rougeos.HelloNotes", name: "Hello Notes" });
  const made = walk(dir);
  assert.deepEqual(made, walk(TEMPLATE).map((f) => f.replace(/\btemplate\b/g, "helloNotes")).sort());
  assert.ok(made.includes(join("src", "helloNotes.tsx")) && made.includes(join("src", "helloNotes.canvas.tsx")));

  const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  const tpl = JSON.parse(readFileSync(join(TEMPLATE, "package.json"), "utf8"));
  assert.equal(pkg.name, "@rouge-apps/hello-notes");
  assert.deepEqual(pkg.kit, { ...tpl.kit, id: "com.rougeos.HelloNotes", name: "Hello Notes" });
  assert.deepEqual(pkg.scripts, tpl.scripts);
  assert.deepEqual(pkg.dependencies, tpl.dependencies);

  // Nothing of the template's name is left, in any file.
  for (const f of made) assert.doesNotMatch(readFileSync(join(dir, f), "utf8"), /template/i, f);
  const window = readFileSync(join(dir, "src", "helloNotes.tsx"), "utf8");
  assert.match(window, /export interface HelloNotesProps/);
  assert.match(window, /export const HelloNotes: FC<HelloNotesProps> = props =>/);
  assert.match(window, /<WindowFrame title=\{t`Hello Notes`\}/);
  assert.match(readFileSync(join(dir, "src", "helloNotes.canvas.tsx"), "utf8"), /const GROUP = "Apps\/Hello Notes";/);
  assert.match(readFileSync(join(dir, "src", "appWindow.tsx"), "utf8"), /import \{ HelloNotes \} from "\.\/helloNotes\.tsx";/);

  // The paths that climb to kit/ reach it from the new folder's depth.
  const extended = JSON.parse(readFileSync(join(dir, "tsconfig.json"), "utf8")).extends;
  assert.equal(resolve(dir, extended), join(KIT, "tsconfig.json"));
  const theme = readFileSync(join(dir, "src", "app.css"), "utf8").match(/@import "([^"]*design\/theme\.css)"/)[1];
  assert.equal(resolve(dir, "src", theme), join(KIT, "design", "theme.css"));
  assert.ok(existsSync(resolve(dir, "src", theme)));

  // It bundles, as `npm run build` in its folder does.
  await bundle({ entry: join(dir, "src", "main.tsx"), outfile: join(dir, "dist", "app.mjs"), css: join(dir, "src", "app.css") });
  assert.ok(statSync(join(dir, "dist", "app.mjs")).size > 10_000);
});

test("an app in the repository's apps/ climbs to kit/ from there, and bundles", async () => {
  const dir = createApp({ folder: SIBLING, id: "com.rougeos.Sibling", name: "Sibling" });
  assert.equal(dir, SIBLING);
  assert.equal(JSON.parse(readFileSync(join(dir, "tsconfig.json"), "utf8")).extends, "../../kit/tsconfig.json");
  const theme = readFileSync(join(dir, "src", "app.css"), "utf8").match(/@import "([^"]*design\/theme\.css)"/)[1];
  assert.equal(theme, "../../../kit/design/theme.css");
  assert.ok(existsSync(resolve(dir, "src", theme)));
  await bundle({ entry: join(dir, "src", "main.tsx"), outfile: join(dir, "dist", "app.mjs"), css: join(dir, "src", "app.css") });
  assert.ok(statSync(join(dir, "dist", "app.mjs")).size > 10_000);
});

test("the command line creates an app and says what to type next", () => {
  const folder = join(ROOT, "notes");
  const r = spawnSync(process.execPath, [join(KIT, "packages", "cli", "node", "cli.mjs"), "create", folder, "--id", "com.rougeos.Notes", "--name", "Notes"], { encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stdout, /Created Notes \(com\.rougeos\.Notes\)/);
  assert.equal(JSON.parse(readFileSync(join(folder, "package.json"), "utf8")).kit.name, "Notes");
  const again = spawnSync(process.execPath, [join(KIT, "packages", "cli", "node", "cli.mjs"), "create", folder, "--id", "com.rougeos.Notes", "--name", "Notes"], { encoding: "utf8" });
  assert.equal(again.status, 1);
  assert.match(again.stderr, /^kit-react create: .* exists/);
});

test("what is refused, each with its reason", () => {
  const at = (name) => join(ROOT, name);
  const refused = [
    [{ folder: undefined, id: "com.rougeos.A", name: "A" }, /name the folder/],
    [{ folder: ROOT, id: "com.rougeos.A", name: "A" }, /exists/],
    [{ folder: join(dirname(KIT), "outside-kit-app"), id: "com.rougeos.A", name: "A" }, /not a folder of the repository's apps\//],
    [{ folder: join(APPS, "group", "inner"), id: "com.rougeos.A", name: "A" }, /not a folder of the repository's apps\//],
    [{ folder: join(TEMPLATE, "inner"), id: "com.rougeos.A", name: "A" }, /not a folder of the repository's apps\//],
    [{ folder: at("a"), id: "notes", name: "Notes" }, /not an application id: it has fewer than three/],
    [{ folder: at("b"), id: undefined, name: "Notes" }, /not an application id/],
    [{ folder: at("c"), id: "com.rougeos.Notes", name: "" }, /not an app's name/],
    [{ folder: at("d"), id: "com.rougeos.Notes", name: "2 Notes" }, /not an app's name/],
    [{ folder: at("e"), id: "com.rougeos.Notes", name: "Notes!" }, /not an app's name/],
    [{ folder: at("f"), id: "com.rougeos.Notes", name: "Notes  App" }, /not an app's name/],
    [{ folder: at("g"), id: "com.rougeos.Button", name: "Button" }, /already uses/],
    [{ folder: at("h"), id: "com.rougeos.WindowFrame", name: "Window Frame" }, /already uses/],
  ];
  for (const [args, why] of refused) {
    assert.throws(() => createApp(args), why, JSON.stringify(args));
    if (args.folder && args.folder !== ROOT) assert.ok(!existsSync(args.folder), `${args.folder} was left behind`);
  }
});
