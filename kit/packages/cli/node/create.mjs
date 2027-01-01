// `kit-react create`: a new app, copied from the template app (apps/template), with its own id,
// name, component, files and canvas group (kit/docs/making-an-app.md).
//
//   kit-react create <folder> --id com.rougeos.Notes --name "Notes"
//
// What changes in the copy, and nothing else:
// - package.json: the package's name and description, and the declaration's `id` and `name`;
// - the name "Template" (the window's title, a message, and the canvas subgroup) becomes the
//   app's name, and the identifier `Template` (the window's component and its props) the name in
//   PascalCase; a message's id is made from its text when the app is built (@rouge-kit/intl), so
//   the copy's title has an id of its own and no id is written in a file;
// - the word `template` (the window's file names, the imports of them, test ids) becomes the name
//   in lower camel case;
// - the paths that climb to the framework's folder (tsconfig.json's `extends`, app.css's design
//   tokens) are made right for the new folder's depth.
//
// An app of ours is a folder of the repository's apps/ (apps/<name>): every folder there is a
// package of the Yarn workspace at the repository's root (its pattern apps/*), so it is linked and
// in the lock after `tools/yarn install` at the root. A folder inside the framework's (kit/) is allowed
// too, for the framework's own checks; anywhere else, the framework's packages are not found.
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { appIdProblem, readDeclaration } from "./declaration.mjs";

/** The framework's folder (kit/), the template app in it, and the repository's apps/. */
export const KIT = realpathSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../.."));
export const TEMPLATE = join(KIT, "apps", "template");
export const APPS = join(dirname(KIT), "apps");

/** What is not copied: what a build or an install makes. */
const SKIPPED = new Set(["dist", "node_modules"]);
/** Files whose text is changed; anything else is copied as it is. */
const TEXT = /\.(tsx?|mjs|css|json|py|md)$/;
/** An app's name: words of ASCII letters and digits, starting with a letter. */
const NAME = /^[A-Za-z][A-Za-z0-9]*( [A-Za-z0-9]+)*$/;

const posix = (p) => p.split(sep).join("/");

/** A folder that does not exist yet, through the real path of its nearest existing parent (kit/
 *  may be reached through a link, as in the build containers). */
function realFolder(dir) {
  const rest = [];
  let at = dir;
  while (!existsSync(at)) {
    rest.unshift(basename(at));
    at = dirname(at);
  }
  return join(realpathSync(at), ...rest);
}

/** The files of the template, relative to it, in a stable order. */
function templateFiles(dir = TEMPLATE, out = []) {
  for (const e of readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    if (SKIPPED.has(e.name) || e.name.startsWith(".")) continue;
    const p = join(dir, e.name);
    if (e.isDirectory()) templateFiles(p, out);
    else out.push(relative(TEMPLATE, p));
  }
  return out;
}

/** The capitalized identifiers the template's code already uses (its comments and its strings
 *  left out), which the app's component may not take as its name. */
function templateIdentifiers() {
  const names = new Set();
  for (const f of templateFiles()) {
    if (!/\.tsx?$/.test(f)) continue;
    const code = readFileSync(join(TEMPLATE, f), "utf8")
      .replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, "")
      .replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`/g, "");
    for (const m of code.matchAll(/\b[A-Z][A-Za-z0-9_]*\b/g)) names.add(m[0]);
  }
  names.delete("Template");
  names.delete("TemplateProps");
  return names;
}

/**
 * Makes a new app in `folder` from the template; returns the folder. Throws, with a one-line
 * reason, when the folder exists, is neither a folder of apps/ nor inside kit/, or the id or the
 * name is not one.
 */
export function createApp({ folder, id, name }) {
  if (!folder) throw new Error("name the folder to create: kit-react create <folder> --id <id> --name <Name>");
  if (existsSync(folder)) throw new Error(`${folder} exists: an app is created in a new folder`);
  const dir = realFolder(resolve(folder));
  const inApps = dirname(dir) === APPS;
  if ((!inApps && !dir.startsWith(KIT + sep)) || dir === TEMPLATE || dir.startsWith(TEMPLATE + sep)) {
    throw new Error(`${folder} is not a folder of the repository's apps/ (${APPS}/<name>), where an app's packages are found (kit/docs/making-an-app.md)`);
  }
  const idProblem = appIdProblem(id);
  if (idProblem) throw new Error(`--id ${JSON.stringify(id ?? "")} is not an application id: ${idProblem}`);
  if (typeof name !== "string" || !NAME.test(name)) {
    throw new Error(`--name ${JSON.stringify(name ?? "")} is not an app's name: words of letters and digits, starting with a letter`);
  }
  const words = name.split(" ");
  const pascal = words.map((w) => w[0].toUpperCase() + w.slice(1)).join("");
  const camel = pascal[0].toLowerCase() + pascal.slice(1);
  const kebab = words.map((w) => w.toLowerCase()).join("-");
  if (templateIdentifiers().has(pascal)) throw new Error(`--name ${JSON.stringify(name)} would name the window's component ${pascal}, which the template's code already uses`);

  const climb = (from, to) => posix(relative(from, join(KIT, to)));
  for (const f of templateFiles()) {
    const target = join(dir, f.replace(/\btemplate\b/g, camel));
    mkdirSync(dirname(target), { recursive: true });
    const raw = readFileSync(join(TEMPLATE, f));
    if (!TEXT.test(f)) { writeFileSync(target, raw); continue; }
    let text = raw.toString("utf8");
    if (f === "package.json") {
      const pkg = JSON.parse(text);
      pkg.name = `@rouge-apps/${kebab}`;
      pkg.description = `${name}: an app made with kit-react create (kit/docs/making-an-app.md)`;
      pkg.kit = { ...pkg.kit, id, name };
      text = JSON.stringify(pkg, null, 2) + "\n";
    } else {
      text = text
        .replaceAll('"Template"', JSON.stringify(name))
        .replaceAll('"Apps/Template"', JSON.stringify(`Apps/${name}`))
        .replaceAll("t`Template`", `t\`${name}\``)
        .replace(/\bTemplate/g, pascal)
        .replace(/\btemplate\b/g, camel);
      if (f === "tsconfig.json") text = text.replace('"../../tsconfig.json"', JSON.stringify(climb(dir, "tsconfig.json")));
      if (f === join("src", "app.css")) text = text.replace('"../../../design/theme.css"', JSON.stringify(climb(join(dir, "src"), join("design", "theme.css"))));
    }
    writeFileSync(target, text);
  }
  readDeclaration(dir);
  return dir;
}
