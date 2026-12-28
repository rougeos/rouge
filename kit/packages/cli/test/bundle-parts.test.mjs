// What an app's bundle holds of the library: only what it uses. Our packages say that importing a
// module of theirs does nothing ("sideEffects"), so the bundler leaves out what is not used; a
// module that did something by being imported alone would be left out too, without a word.
import { test, after } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { parseSync } from "oxc-parser";
import { bundle } from "../node/build.mjs";
import { KIT } from "../node/create.mjs";

mkdirSync(join(KIT, "tests", "run"), { recursive: true });
const ROOT = mkdtempSync(join(KIT, "tests", "run", "parts-"));
after(() => rmSync(ROOT, { recursive: true, force: true }));

test("an app with one button holds no list, table, sidebar or drawn icon", async () => {
  writeFileSync(join(ROOT, "main.tsx"), `
    import { Button, WindowFrame } from "@rouge-kit/components";
    import { render, Window } from "@rouge-kit/react";
    render(<Window title="One"><WindowFrame><Button onPress={() => {}}>Press</Button></WindowFrame></Window>);
  `);
  const { metafile } = await bundle({ entry: join(ROOT, "main.tsx"), outfile: join(ROOT, "one.mjs"), write: false });
  const held = Object.values(metafile.outputs).flatMap((o) => Object.entries(o.inputs))
    .filter(([, i]) => i.bytesInOutput > 0).map(([path]) => path);
  const has = (name) => held.some((path) => path.endsWith(`components/src/${name}`));
  assert.ok(has("button.tsx"), "the button is there");
  for (const name of ["list.tsx", "table.tsx", "sidebar.tsx", "iconGrid.tsx", "fileIcon.tsx", "folderIcon.tsx", "drawn-icons.ts", "file-drawing.ts", "folder-drawing.ts"]) {
    assert.ok(!has(name), `${name} is in a bundle that does not use it`);
  }
});

// The statements that run when a module is imported, and that are no declaration: each is here with
// why it may be left out with its module.
const RUNS = {
  // Fills the object that only this module's own functions reach.
  "react/src/reconciler.ts": 2,
};

function sources(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? sources(join(folder, e.name)) : /\.tsx?$/.test(e.name) && !e.name.endsWith(".d.ts") ? [join(folder, e.name)] : []);
}

test("no module of a package that says so does something by being imported", () => {
  const packages = join(KIT, "packages");
  const found = {};
  for (const name of readdirSync(packages)) {
    if (JSON.parse(readFileSync(join(packages, name, "package.json"), "utf8")).sideEffects === undefined) continue;
    if (name === "icons") continue;
    for (const file of sources(join(packages, name, "src"))) {
      const { program } = parseSync(file, readFileSync(file, "utf8"));
      const runs = program.body.filter((s) =>
        (s.type === "ImportDeclaration" && !s.specifiers.length) || /^(\w+Statement)$/.test(s.type) && !/^(Variable|Empty)/.test(s.type));
      if (runs.length) found[relative(packages, file)] = runs.length;
    }
  }
  assert.deepEqual(found, RUNS);
});
