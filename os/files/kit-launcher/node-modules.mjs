// The node_modules a build of the framework's JavaScript needs in the sandbox
// (task T257, stage 3), with no network: the workspace's own packages linked
// as npm links them, and every other package from the build tools' elements
// (kit/tools/*.bst, under LIBDIR/rouge-kit-build/node_modules).
//
// A workspace is a folder, or one trailing `/*` (T244): each folder under it,
// sorted, each of which must hold a package.json; none when the folder is
// missing. Any other pattern is refused. Tests: os/tests/test_node_modules.py.
//
//   node node-modules.mjs WORKSPACE_DIR TOOLS_NODE_MODULES
import { mkdirSync, readFileSync, readdirSync, symlinkSync, existsSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";

const [ws, tools] = process.argv.slice(2);
const nm = join(ws, "node_modules");
if (existsSync(nm)) throw new Error(`${nm} exists: the tree must come without one`);
const link = (target, name) => {
  const at = join(nm, name);
  mkdirSync(dirname(at), { recursive: true });
  symlinkSync(relative(dirname(at), target), at);
};
const folders = w => {
  if (!w.includes("*")) return [w];
  const base = w.slice(0, -2);
  if (!w.endsWith("/*") || base.includes("*") || base === "") throw new Error(`workspace ${w}: a pattern other than one trailing /*`);
  const dir = join(ws, base);
  const found = existsSync(dir)
    ? readdirSync(dir).filter(n => !n.startsWith(".") && statSync(join(dir, n)).isDirectory()).sort().map(n => `${base}/${n}`)
    : [];
  console.log(`${w}: ${found.join(" ") || "none"}`);
  return found;
};
const root = JSON.parse(readFileSync(join(ws, "package.json"), "utf8"));
let own = 0, theirs = 0;
for (const w of root.workspaces ?? []) {
  for (const f of folders(w)) {
    const pj = join(ws, f, "package.json");
    if (!existsSync(pj)) throw new Error(`workspace ${f}: no package.json`);
    link(join(ws, f), JSON.parse(readFileSync(pj, "utf8")).name); own++;
  }
}
for (const e of readdirSync(tools)) {
  if (e.startsWith("@")) for (const s of readdirSync(join(tools, e))) { link(join(tools, e, s), `${e}/${s}`); theirs++; }
  else { link(join(tools, e), e); theirs++; }
}
console.log(`node_modules: ${own} of the workspace's packages linked, ${theirs} from the build tools`);
