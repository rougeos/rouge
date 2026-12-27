// Finding entry files (`*.canvas.tsx`) under the folders the canvas is pointed at, and the
// module that lists them for the canvas app. Plain Node; unit-tested in test/discover.test.mjs.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, relative, resolve, sep } from "node:path";

export const ENTRY_FILE = /\.canvas\.tsx$/;
/** Folders never searched: build output, dependencies, and hidden folders. */
const SKIP = new Set(["node_modules", "dist", "target", "build"]);

/** Whether a folder's package keeps its entries out of a search from above ("isListedInCanvas":
 *  false in its package.json's "kit" block). A package.json that cannot be read says nothing. */
function isLeftOut(dir) {
  try { return JSON.parse(readFileSync(join(dir, "package.json"), "utf8")).kit?.isListedInCanvas === false; } catch { return false; }
}

/**
 * Every entry file under these folders (or these files), sorted, as absolute paths. A package
 * that keeps out of the list is found when its folder, or one inside it, is named; and in a
 * focused preview, which shows only the entries asked for by title.
 */
export function findEntryFiles(folders) {
  const isFocused = process.env.KIT_CANVAS_MODE === "focus";
  const out = new Set();
  const walk = (dir) => {
    let names;
    try { names = readdirSync(dir, { withFileTypes: true }); } catch { return; }
    for (const d of names) {
      if (d.name.startsWith(".") || SKIP.has(d.name)) continue;
      const p = join(dir, d.name);
      if (d.isDirectory()) { if (isFocused || !isLeftOut(p)) walk(p); }
      else if (d.isFile() && ENTRY_FILE.test(d.name)) out.add(p);
    }
  };
  for (const f of folders) {
    const abs = resolve(f);
    let st;
    try { st = statSync(abs); } catch { throw new Error(`no such folder: ${f}`); }
    if (st.isDirectory()) walk(abs);
    else if (ENTRY_FILE.test(abs)) out.add(abs);
  }
  return [...out].sort();
}

/** Whether `file` lies inside `folder` (both absolute). */
export function isInside(file, folder) {
  const rel = relative(folder, file);
  return rel === "" || (!rel.startsWith("..") && !rel.startsWith(sep) && !/^[a-zA-Z]:/.test(rel));
}

/**
 * How a file is shown: its path relative to the folder it was found in, and the default group of
 * its entries (the file's name without `.canvas.tsx`, under the folder's name when the canvas is
 * pointed at several folders).
 */
export function describeFile(file, folders) {
  const roots = folders.map((f) => resolve(f));
  const root = roots.filter((r) => isInside(file, r)).sort((a, b) => b.length - a.length)[0] ?? roots[0];
  const rel = relative(root, file).split(sep).join("/");
  const name = basename(file).replace(ENTRY_FILE, "");
  const group = roots.length > 1 ? `${basename(root)}/${name}` : name;
  return { file, root, rel, group };
}

/** An entry's id: stable across reloads, unique across files. */
export function entryId(rel, exportName) {
  return `${rel}#${exportName}`;
}

/**
 * Whether an entry matches an `--only` pattern: a case-insensitive text with `*` wildcards,
 * matched against "group/title" and against the id. Several patterns are separated by commas.
 */
export function matchesOnly(pattern, { id, group, title }) {
  if (!pattern) return true;
  return pattern.split(",").map((p) => p.trim()).filter(Boolean).some((p) => {
    const re = new RegExp(p.split("*").map((s) => s.replace(/[.+?^${}()|[\]\\]/g, "\\$&")).join(".*"), "i");
    return re.test(`${group}/${title}`) || re.test(id);
  });
}

/** Turns an export name into a title: `PrimaryButton` -> "Primary button". */
export function titleFromExport(name) {
  const words = name.replace(/_/g, " ").replace(/([a-z0-9])([A-Z])/g, "$1 $2").trim().split(/\s+/);
  return words.map((w, i) => (i === 0 ? w[0].toUpperCase() + w.slice(1) : /^[A-Z0-9]+$/.test(w) ? w : w.toLowerCase())).join(" ");
}

/**
 * The source of the module the canvas imports to find its entries: one lazy import per file, so
 * a file that fails to load is reported on its own and does not take the others down. With
 * `hot`, the module accepts its own updates and hands the new list to the running canvas.
 */
export function entriesModule(folders, { hot = true } = {}) {
  const files = findEntryFiles(folders).map((f) => describeFile(f, folders));
  const lines = files.map((f) => `  { file: ${JSON.stringify(f.file)}, rel: ${JSON.stringify(f.rel)}, group: ${JSON.stringify(f.group)}, load: () => import(${JSON.stringify(f.file)}) },`);
  let code = `export const roots = ${JSON.stringify(folders.map((f) => resolve(f)))};\nexport const files = [\n${lines.join("\n")}\n];\n`;
  // The list as last read is kept where the canvas finds it when it mounts again (a hot update
  // of its own components remounts it): the list it was first given may be out of date (T192).
  if (hot) code += `if (import.meta.hot) { globalThis.__canvasFileList = files; import.meta.hot.accept((m) => { if (m) globalThis.__canvasFiles?.(m.files); }); }\n`;
  return code;
}
