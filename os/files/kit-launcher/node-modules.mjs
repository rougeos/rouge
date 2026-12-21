// The node_modules a build of kit's JavaScript needs in the sandbox (task
// T257, stage 3), with no network: kit's own workspace packages linked as npm
// links them, and every other package from the build tools' elements
// (kit/tools/*.bst, under LIBDIR/rouge-kit-build/node_modules).
//
//   node node-modules.mjs KIT_DIR TOOLS_NODE_MODULES
import { mkdirSync, readFileSync, readdirSync, symlinkSync, existsSync } from "node:fs";
import { dirname, join, relative } from "node:path";

const [kit, tools] = process.argv.slice(2);
const nm = join(kit, "node_modules");
if (existsSync(nm)) throw new Error(`${nm} exists: the tree must come without one`);
const link = (target, name) => {
  const at = join(nm, name);
  mkdirSync(dirname(at), { recursive: true });
  symlinkSync(relative(dirname(at), target), at);
};
const root = JSON.parse(readFileSync(join(kit, "package.json"), "utf8"));
let own = 0, theirs = 0;
for (const w of root.workspaces ?? []) {
  if (w.includes("*")) throw new Error(`workspace ${w}: a pattern; kit lists each folder`);
  const pj = join(kit, w, "package.json");
  if (!existsSync(pj)) throw new Error(`workspace ${w}: no package.json`);
  link(join(kit, w), JSON.parse(readFileSync(pj, "utf8")).name); own++;
}
for (const e of readdirSync(tools)) {
  if (e.startsWith("@")) for (const s of readdirSync(join(tools, e))) { link(join(tools, e, s), `${e}/${s}`); theirs++; }
  else { link(join(tools, e), e); theirs++; }
}
console.log(`node_modules: ${own} of kit's packages linked, ${theirs} from the build tools`);
