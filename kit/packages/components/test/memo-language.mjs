// A `useMemo` that makes words or formats by the app's language names the language among its
// dependencies: `const { language } = useLocale();` (T3130). Without it the memo keeps what it made
// in the language before a change.
//
// A function makes words when it, or a function it names that is declared in the same file or
// imported from a file beside it, uses `t`, `t.string`, `plural`, `select`, `ordinal`,
// `formatDate`, `formatTime` or `formatSize` of @rouge-kit/intl. A dependency counts when it names
// `language` or `locale`.
//
// What it cannot see: words kept in a ref, in state, in a module's constant or by `useCallback` and
// `memo()`; a formatter or a collator made at module load; what a method or another package's
// function formats; a function handed in as a value; and whether the memo's words are drawn as
// messages, which would follow by themselves (it asks for the language all the same).
//
// `node kit/packages/components/test/memo-language.mjs <folder>...` lists what it finds.
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { parseSync } from "oxc-parser";

const MAKERS = new Set(["t", "plural", "select", "ordinal", "formatDate", "formatTime", "formatSize"]);

export function sources(dir, out = []) {
  for (const name of readdirSync(dir).sort()) {
    if (["node_modules", "dist", "target", "build", "test", "dev"].includes(name) || name.startsWith(".")) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) sources(path, out);
    else if (/\.tsx?$/.test(name) && !/\.(canvas|d|test)\.tsx?$/.test(name)) out.push(path);
  }
  return out;
}

function walk(node, visit) {
  if (Array.isArray(node)) {
    for (const child of node) walk(child, visit);
  } else if (node && typeof node.type === "string") {
    visit(node);
    for (const key in node) walk(node[key], visit);
  }
}

const parsed = new Map();

/** The file's tree, the words' functions it imports, and what each of its names stands for. */
function read(path) {
  let file = parsed.get(path);
  if (file) return file;
  const { program } = parseSync(path, readFileSync(path, "utf8"), { lang: path.endsWith("x") ? "tsx" : "ts", sourceType: "module" });
  file = { path, program, makers: new Set(), imports: new Map(), locals: new Map() };
  parsed.set(path, file);
  walk(program, node => {
    if (node.type === "ImportDeclaration") {
      const from = node.source.value;
      for (const specifier of node.specifiers) {
        const name = specifier.imported?.name;
        if (from === "@rouge-kit/intl" && MAKERS.has(name)) file.makers.add(specifier.local.name);
        if (from.startsWith(".") && name) file.imports.set(specifier.local.name, { from: resolve(dirname(path), from), name });
      }
    } else if (node.type === "FunctionDeclaration" && node.id) {
      file.locals.set(node.id.name, node.body);
    } else if (node.type === "VariableDeclarator" && node.id.type === "Identifier"
      && ["ArrowFunctionExpression", "FunctionExpression"].includes(node.init?.type)) {
      file.locals.set(node.id.name, node.init.body);
    }
  });
  return file;
}

/** The name a callee or a tag begins with: `t` of `t.string` and of `t({ ... })`. */
function first(node) {
  if (node.type === "MemberExpression") return first(node.object);
  if (node.type === "CallExpression") return first(node.callee);
  return node.type === "Identifier" ? node.name : undefined;
}

/** The names `body` calls, uses as a tag, or hands to a call as a function. */
function used(body) {
  const out = new Set();
  walk(body, node => {
    if (node.type === "CallExpression") {
      out.add(first(node.callee));
      for (const argument of node.arguments) if (argument.type === "Identifier") out.add(argument.name);
    } else if (node.type === "TaggedTemplateExpression") {
      out.add(first(node.tag));
    }
  });
  out.delete(undefined);
  return out;
}

/** The first thing in `body` that makes words, as a name to report; undefined for none. */
function makes(file, body, seen = new Set()) {
  for (const name of used(body)) {
    if (file.makers.has(name)) return name;
    const imported = file.imports.get(name);
    const [home, local] = imported && existsSync(imported.from) ? [read(imported.from), imported.name] : [file, name];
    const key = `${home.path}:${local}`;
    if (home.locals.has(local) && !seen.has(key)) {
      seen.add(key);
      if (makes(home, home.locals.get(local), seen)) return name;
    }
  }
  return undefined;
}

/** `path:line: useMemo makes words with X` for each that names no language. */
export function check(path, root = process.cwd()) {
  const file = read(resolve(path));
  const out = [];
  const src = readFileSync(file.path, "utf8");
  walk(file.program, node => {
    if (node.type !== "CallExpression" || node.callee.name !== "useMemo") return;
    const [fn, deps] = node.arguments;
    if (!fn || deps?.type !== "ArrayExpression") return;
    const maker = makes(file, fn.body ?? fn);
    if (!maker) return;
    let isNamed = false;
    walk(deps, dep => {
      if (dep.type === "Identifier" && /^(language|locale)$/.test(dep.name)) isNamed = true;
    });
    if (!isNamed) out.push(`${relative(root, file.path)}:${src.slice(0, node.start).split("\n").length}: useMemo makes words with ${maker}, and its dependencies name no language`);
  });
  return out;
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  for (const folder of process.argv.slice(2)) for (const path of sources(resolve(folder))) for (const line of check(path)) console.log(line);
}
