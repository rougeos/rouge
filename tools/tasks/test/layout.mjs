// The Tasks app's layout in the canvas's windows (T150), from the trees of the snapshots of
// tools/tasks:
//
//   node ../tools/tasks/test/layout.mjs <snapshot folder>
//
// In every window with a sidebar and a task list that shows a row: the sidebar's first row is
// level with the first row inside the panels (a task, a grouped list's first header, or the
// Reports section's first day), not with the panels' top edge. The app run for real is held to
// the same by the behaviour check tasks.sidebar-level-with-first-row. The exit status is the
// number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const [dir] = process.argv.slice(2);
let failed = 0, seen = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

for (const file of readdirSync(dir).filter((f) => f.endsWith(".tree.json"))) {
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const all = [];
  (function walk(n) { all.push(n); for (const c of n.children ?? []) walk(c); })(tree);
  // Each window: a tree whose id ends in "-sidebar"; its prefix names the window's list.
  for (const side of all.filter((n) => n.role === "tree" && /-sidebar$/.test(n.id ?? ""))) {
    const prefix = side.id.slice(0, -"-sidebar".length);
    const items = all.filter((n) => n.role === "treeitem" && (n.id ?? "").startsWith(`${prefix}-sidebar-`));
    // A task's row or a group's header, or a day's row in the Reports section.
    const rows = all.filter((n) => ((n.id ?? "").startsWith(`${prefix}-list-`)
      && (n.role === "option" || (n.id ?? "").startsWith(`${prefix}-list-group:`)))
      || ((n.id ?? "").startsWith(`${prefix}-days-`) && n.role === "option"));
    if (!items.length || !rows.length) continue;
    seen++;
    const s = Math.min(...items.map((n) => n.bounds[1])), r = Math.min(...rows.map((n) => n.bounds[1]));
    check(`tasks-layout.${file.replace(/\.tree\.json$/, "")}.${prefix}.sidebar-level-with-first-row`, Math.abs(s - r) < 0.5,
      `the sidebar's first row at ${s}, the list's first row at ${r}`);
  }
}
check("tasks-layout.found", seen > 0, `${seen} windows with a sidebar and a list's row`);
process.exitCode = failed;
