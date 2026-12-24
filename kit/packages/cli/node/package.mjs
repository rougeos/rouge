// `kit-react package`: the folder an app's Flatpak is made from, written from the app's own
// declaration (T656; docs/proposals/app-skeleton.md, section 4, "What the packaging step hands
// over"). It is the layout `flatpak build-export` reads: `metadata`, `files/` (what the app sees
// at /app), `export/` (what the system sees of it) and `branch`. The base system's element turns it
// into a commit and adds nothing.
//
//   kit-react package --framework framework.json --arch x86_64|aarch64 --out DIR [--id ID]
//
// `--id` is for a trial build of one of our apps (T883): on Rouge an id of ours starts from the
// image alone (T527), so a build that a developer installs in an account needs another. The
// packaged declaration then says that id, and all that is named after the app follows it. Its name
// gets "(Trial)" after it, so that nobody takes one for the other in a list of apps.
//
// Run in the app's folder. It builds the bundle itself, so that the package never holds a stale
// one and the licenses are those of what the bundle holds. It uses no Flatpak tool and no
// network, reads no key and signs nothing. The same input gives the same bytes: no date, sorted
// lists, fixed modes, and an architecture that is always named.
//
// The names of the framework's extension, its branch and its paths are the base system's: they
// are read from framework.json, which its element writes, and are spelled nowhere here.
//
// Before the folder is handed over, `checkPackage` reads it back from the disk and compares it
// with the declaration; a folder that fails is removed.
import { chmodSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { APP_ID_NAMESPACE, appIdProblem, readDeclaration, refuseUnknownFields } from "./declaration.mjs";
import { firstLine, needed } from "./interface-line.mjs";
import { mimeTypes, oneLine, opensReadOnly } from "./service-files.mjs";

/** The architectures an app is packaged for, as Flatpak names them. */
export const ARCHES = ["x86_64", "aarch64"];

/** Where the app is, under /app. */
const APP_DIR = "lib/app";
const START = "files/bin/start";
/** A path of framework.json: relative, of plain characters (it goes in a shell script). */
const PATH = /^[A-Za-z0-9_-][A-Za-z0-9._-]*(\/[A-Za-z0-9_-][A-Za-z0-9._-]*)*$/;
const BRANCH = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;
/** What framework.json says, each with the form it must have. */
const FRAMEWORK = {
  extension: /^[A-Za-z_][A-Za-z0-9_-]*(\.[A-Za-z_][A-Za-z0-9_-]*){2,}$/,
  branch: BRANCH,
  platform: BRANCH,
  directory: PATH,
  libraries: PATH,
  start: PATH,
  app_branch: BRANCH,
};
const LICENSE_FILE = /^(LICEN[SC]E|COPYING|NOTICE)/i;

const byName = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const xml = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
/** A text as a desktop entry's value holds it: a backslash is written twice. */
const entryText = (s) => s.replaceAll("\\", "\\\\");

/** What the base system's framework.json says of the framework's extension, checked. */
export function readFramework(file) {
  let said;
  try {
    said = JSON.parse(readFileSync(file, "utf8"));
  } catch (e) {
    throw new Error(`--framework ${file}: ${e.message}`);
  }
  const framework = {};
  for (const [key, form] of Object.entries(FRAMEWORK)) {
    const v = said?.[key];
    if (typeof v !== "string" || !form.test(v)) throw new Error(`--framework ${file}: "${key}" is ${v === undefined ? "missing" : `not valid: ${JSON.stringify(v)}`}`);
    framework[key] = v;
  }
  const { directory } = framework;
  if (["bin", "share", "lib"].includes(directory) || `${directory}/`.startsWith(`${APP_DIR}/`)) {
    throw new Error(`--framework ${file}: "directory" ${directory} would cover the app's own files`);
  }
  return framework;
}

/** The app in `dir` as its package.json declares it, with all that a package needs; `packageJson`:
 *  the bytes the package carries of it. `trialId`: the id it is packaged under instead of its own. */
function readApp(dir, trialId) {
  const file = join(dir, "package.json");
  if (!existsSync(file)) throw new Error(`${file} is missing: run the command in the app's folder`);
  const pkg = JSON.parse(readFileSync(file, "utf8"));
  const decl = readDeclaration(dir);
  if (!decl.id) throw new Error(`${file}: kit.id is missing`);
  // Flatpak lets an installed app take any name on the bus that begins with its own id and a dot
  // (seen with 1.18.6, T661), and refuses an id of fewer than three parts. So no app can take the
  // name of one whose id has exactly three. Another author's longer id is the store's to judge.
  if (decl.id.startsWith(`${APP_ID_NAMESPACE}.`) && decl.id.split(".").length !== 3) {
    throw new Error(`${file}: kit.id ${decl.id}: an id of ours has exactly three parts, ${APP_ID_NAMESPACE}.<Name>: another installed app could take the name of a longer one`);
  }
  if (pkg.kit.permissions !== undefined) throw new Error(`${file}: kit.permissions: no permission can be declared yet; an app gets its window and the graphics card (D184)`);
  refuseUnknownFields(file, pkg.kit);
  if (decl.hasWindow === false) throw new Error(`${file}: kit.hasWindow is false: a piece of the desktop ships in the image, not as a package`);
  if (decl.links?.length) throw new Error(`${file}: kit.links: a link reaches an app that ships in the image, by the bus, and not a package`);
  for (const key of ["name", "summary", "description", "icon"]) if (!decl[key]?.trim()) throw new Error(`${file}: kit.${key} is missing`);
  for (const key of ["name", "summary", "description"]) oneLine(`kit.${key}`, decl[key]);
  if (typeof pkg.license !== "string" || !pkg.license) throw new Error(`${file}: license is missing`);
  const app = { ...decl, license: oneLine("license", pkg.license), packageJson: readFileSync(file) };
  if (trialId === undefined) return app;
  const problem = appIdProblem(trialId);
  if (problem) throw new Error(`--id ${trialId}: ${problem}`);
  if (trialId.startsWith(`${APP_ID_NAMESPACE}.`)) throw new Error(`--id ${trialId}: a trial build takes an id outside ${APP_ID_NAMESPACE}: on Rouge an app under it starts only from the image`);
  const name = `${app.name} (Trial)`;
  Object.assign(pkg.kit, { id: trialId, name });
  return { ...app, id: trialId, name, packageJson: Buffer.from(`${JSON.stringify(pkg, null, 2)}\n`) };
}

/** The icon's drawing: an SVG inside the app's folder. */
function readIcon(dir, icon) {
  const file = resolve(dir, icon);
  if (!existsSync(file)) throw new Error(`kit.icon: ${icon} is not there`);
  if (!realpathSync(file).startsWith(realpathSync(dir) + sep)) throw new Error(`kit.icon: ${icon} is outside the app's folder`);
  const drawing = readFileSync(file);
  if (!isSvg(drawing)) throw new Error(`kit.icon: ${icon} is not an SVG drawing`);
  // Flatpak's export refuses an icon that is not square (seen, 1.18.6).
  if (!isSquare(drawing)) throw new Error(`kit.icon: ${icon} is not square: its <svg> gives a width and a height that are equal, or a viewBox whose sides are`);
  return drawing;
}

const isSvg = (bytes) => /^\uFEFF?\s*(<\?xml[^>]*\?>\s*)?(<!--[\s\S]*?-->\s*)*<svg[\s>]/.test(bytes.toString("utf8"));

/** Whether a drawing's own `<svg>` says it is square: by its width and height when it has both,
 *  and by its viewBox when it has one. */
function isSquare(bytes) {
  const tag = /<svg[\s>][^>]*/.exec(bytes.toString("utf8"))[0];
  const of = (name) => new RegExp(`\\s${name}\\s*=\\s*["']([^"']*)["']`).exec(tag)?.[1].trim();
  const [width, height] = [of("width"), of("height")];
  const box = of("viewBox")?.split(/[\s,]+/).map(Number);
  if (width !== height || (width === undefined && !box)) return false;
  return !box || (box.length === 4 && box[2] > 0 && box[2] === box[3]);
}

/** Why a file of the app's locales/ cannot be packaged, or undefined. Its messages are not
 *  compared with the app's: nothing extracts them yet (localization's stage 4). */
function localeProblem(name, bytes) {
  const language = /^(.+)\.json$/.exec(name)?.[1];
  let canonical;
  try { [canonical] = Intl.getCanonicalLocales(language ?? ""); } catch {}
  if (!language || canonical !== language) return "its name is not <language>.json, the language as BCP 47 writes it (fr.json, pt-BR.json)";
  let messages;
  try { messages = JSON.parse(bytes.toString("utf8")); } catch (e) { return `it is not JSON: ${e.message}`; }
  if (typeof messages !== "object" || messages === null || Array.isArray(messages) || !Object.keys(messages).length) return "it holds no messages";
  return undefined;
}

function readLocales(dir) {
  const from = join(dir, "locales");
  if (!existsSync(from)) return {};
  const locales = {};
  for (const name of readdirSync(from).sort(byName)) {
    const file = join(from, name);
    const problem = lstatSync(file).isFile() ? localeProblem(name, readFileSync(file)) : "it is not a plain file";
    if (problem) throw new Error(`locales/${name}: ${problem}`);
    locales[name] = readFileSync(file);
  }
  return locales;
}

/**
 * The licenses of the source files `inputs` (absolute paths): for each, the license files of the
 * nearest folder above it that has some, `{ "<name>/<file>": bytes }`. A package of npm's is
 * looked at up to its own folder only; one with no license stops the packaging.
 */
export function licensesOf(inputs) {
  const from = new Map();
  for (const input of inputs) {
    const real = realpathSync(input);
    const npm = /^(.*\/node_modules\/((?:@[^/]+\/)?[^/]+))\//.exec(real);
    let dir = dirname(real);
    let files = [];
    for (;;) {
      files = readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile() && LICENSE_FILE.test(e.name)).map((e) => e.name).sort(byName);
      if (files.length || dir === npm?.[1] || dir === dirname(dir)) break;
      dir = dirname(dir);
    }
    if (!files.length) throw new Error(`${npm ? `the npm package ${npm[2]}` : real} has no license file, and the bundle holds code of it`);
    // The repository's own folder may have any name on a machine: its license is the project's.
    const name = npm ? npm[2].replace("/", "__") : existsSync(join(dir, "package-lock.json")) ? "rouge" : basename(dir);
    if ((from.get(name)?.dir ?? dir) !== dir) throw new Error(`two folders of licenses are both named ${name}: ${from.get(name).dir} and ${dir}`);
    from.set(name, { dir, files });
  }
  const out = {};
  for (const name of [...from.keys()].sort(byName)) {
    const { dir, files } = from.get(name);
    for (const f of files) out[`${name}/${f}`] = readFileSync(join(dir, f));
  }
  return out;
}

// The last group is ours: Flatpak carries it and gives it no meaning. The base system's apps service
// reads it before a download, against the framework that will be there (docs/interface-number.md).
const metadata = (app, framework, arch, needs) => `[Application]
name=${app.id}
runtime=org.freedesktop.Platform/${arch}/${framework.platform}
sdk=org.freedesktop.Sdk/${arch}/${framework.platform}
command=start

[Context]
sockets=wayland;
devices=dri;

[Extension ${framework.extension}]
directory=${framework.directory}
version=${framework.branch}
add-ld-path=${framework.libraries}
no-autodownload=false
autodelete=false

[Rouge Framework]
needs=${needs}
`;

const startScript = (framework) => `#!/bin/sh
exec /app/${framework.directory}/${framework.start} /app/${APP_DIR} "$@"
`;

// Not DBusActivatable: Flatpak drops SystemdService from the bus service files it exports.
const desktopEntry = (app) => [
  "[Desktop Entry]",
  "Type=Application",
  `Name=${entryText(app.name)}`,
  `Comment=${entryText(app.summary)}`,
  `Icon=${app.id}`,
  `Exec=start${app.opens?.length ? " --files %F" : ""}`,
  ...mimeTypes(app),
  ...opensReadOnly(app),
  "",
].join("\n");

// No release: one needs a date, which comes with publishing.
const metainfo = (app) => `<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>${app.id}</id>
  <metadata_license>${xml(app.license)}</metadata_license>
  <project_license>${xml(app.license)}</project_license>
  <name>${xml(app.name)}</name>
  <summary>${xml(app.summary)}</summary>
  <description>
    <p>${xml(app.description)}</p>
  </description>
  <launchable type="desktop-id">${app.id}.desktop</launchable>
</component>
`;

/** The files that follow from the declaration, framework.json, the architecture and the interface
 *  that the bundle needs. */
function writtenFiles(app, framework, arch, needs) {
  return {
    metadata: metadata(app, framework, arch, needs),
    branch: `${framework.app_branch}\n`,
    [START]: startScript(framework),
    [`export/share/applications/${app.id}.desktop`]: desktopEntry(app),
    [`export/share/metainfo/${app.id}.metainfo.xml`]: metainfo(app),
  };
}

const iconPath = (app) => `export/share/icons/hicolor/scalable/apps/${app.id}.svg`;
const licensesPath = (app) => `files/share/licenses/${app.id}/`;
const localesPath = `files/${APP_DIR}/locales/`;

function parents(path) {
  const out = [];
  for (let p = dirname(path); p !== "."; p = dirname(p)) out.push(p);
  return out;
}

/** Every entry under `dir`, relative to it, sorted, links not followed. */
function walk(dir, under = "") {
  const out = [];
  for (const name of readdirSync(join(dir, under)).sort(byName)) {
    const path = under ? `${under}/${name}` : name;
    const stat = lstatSync(join(dir, path));
    out.push({ path, stat });
    if (stat.isDirectory()) out.push(...walk(dir, path));
  }
  return out;
}

/**
 * Compares the package in `out` with the declaration of the app in `dir`; throws with every
 * difference, a line each. It reads the folder as it is on the disk: what kinds of files, their
 * modes and paths, the app's id in each file that names it, and the text of what is written.
 * `id`: the trial build's, as for `packageApp`.
 */
export function checkPackage({ dir, out, framework, arch, id: trialId }) {
  const app = readApp(dir, trialId);
  const problems = [];
  const isFile = (path) => !!lstatSync(join(out, path), { throwIfNoEntry: false })?.isFile();
  const said = isFile("metadata") ? /^needs=(.*)$/m.exec(readFileSync(join(out, "metadata"), "utf8"))?.[1] : undefined;
  const written = writtenFiles(app, framework, arch, said);
  const copied = {
    [`files/${APP_DIR}/package.json`]: app.packageJson,
    [iconPath(app)]: readIcon(dir, app.icon),
    ...Object.fromEntries(Object.entries(readLocales(dir)).map(([name, bytes]) => [localesPath + name, bytes])),
  };
  const bundle = `files/${APP_DIR}/dist/app.mjs`;
  const mount = `files/${framework.directory}`;
  const files = new Set([...Object.keys(written), ...Object.keys(copied), bundle]);
  const folders = new Set([mount, ...parents(mount), ...parents(`${licensesPath(app)}x`), ...[...files].flatMap(parents)]);
  const isLicense = (path) => path.startsWith(licensesPath(app));

  const found = new Set();
  let licenses = 0;
  for (const { path, stat } of walk(out)) {
    const mode = stat.mode & 0o7777;
    const want = stat.isDirectory() || path === START ? 0o755 : 0o644;
    if (stat.isSymbolicLink()) { problems.push(`${path} is a link: a package holds none`); continue; }
    if (!stat.isDirectory() && !stat.isFile()) { problems.push(`${path} is not a plain file or a folder`); continue; }
    if (mode !== want) problems.push(`${path} has the mode ${mode.toString(8)}, not ${want.toString(8)}`);
    if (stat.isDirectory()) {
      if (!folders.has(path) && !isLicense(path)) problems.push(`${path} is a folder outside the layout`);
      continue;
    }
    if (isLicense(path)) licenses++;
    else if (!files.has(path)) problems.push(`${path} is a file outside the layout`);
    found.add(path);
  }
  for (const path of [...files].sort(byName)) if (!found.has(path)) problems.push(`${path} is missing`);
  if (!existsSync(join(out, mount))) problems.push(`${mount} is missing: the framework is mounted there`);
  if (!licenses) problems.push(`${licensesPath(app)} holds no license`);

  const text = (path) => (found.has(path) ? readFileSync(join(out, path), "utf8") : undefined);
  // The id first, by name: the difference that matters most, said plainly.
  let packaged;
  try { packaged = JSON.parse(text(`files/${APP_DIR}/package.json`) ?? "{}").kit?.id; } catch {}
  for (const [path, id] of [
    [`files/${APP_DIR}/package.json`, packaged],
    ["metadata", /^name=(.*)$/m.exec(text("metadata") ?? "")?.[1]],
    [`export/share/applications/${app.id}.desktop`, /^Icon=(.*)$/m.exec(text(`export/share/applications/${app.id}.desktop`) ?? "")?.[1]],
    [`export/share/metainfo/${app.id}.metainfo.xml`, /<id>(.*)<\/id>/.exec(text(`export/share/metainfo/${app.id}.metainfo.xml`) ?? "")?.[1]],
  ]) {
    if (found.has(path) && id !== app.id) problems.push(`${path} names the app ${id}, not ${app.id}`);
  }
  for (const [path, want] of [...Object.entries(written), ...Object.entries(copied)]) {
    if (found.has(path) && !readFileSync(join(out, path)).equals(Buffer.from(want))) problems.push(`${path} is not what the declaration gives`);
  }
  if (found.has(bundle) && !lstatSync(join(out, bundle)).size) problems.push(`${bundle} is empty`);
  else if (found.has(bundle)) {
    // What the launcher will read at each start has the word, not what built it.
    const needs = needed(firstLine(join(out, bundle)));
    if (!needs) problems.push(`${bundle} does not say which framework interface it was built for`);
    else if (found.has("metadata") && said !== needs) problems.push(`metadata ${said ? `says that the app needs the interface ${said}` : "does not say which interface the app needs"}, and its bundle was built for ${needs}`);
  }
  if (problems.length) throw new Error(`the package of ${app.id} is refused:\n  ${problems.join("\n  ")}`);
}

/** `kit-react package`: the package of the app in `dir`, written in the new folder `out`. `id`:
 *  another id than the app's own, for a trial build. Returns the id it is packaged under. */
export async function packageApp({ dir, out, framework: frameworkFile, arch, id }) {
  if (!frameworkFile) throw new Error("--framework FILE is missing: the base system's framework.json");
  if (!ARCHES.includes(arch)) throw new Error(`--arch ${arch ?? ""}: name one of ${ARCHES.join(", ")}`);
  if (!out) throw new Error("--out DIR is missing: the folder to write");
  if (existsSync(out)) throw new Error(`--out ${out} exists: a package is written in a new folder`);
  const app = readApp(dir, id);
  const framework = readFramework(frameworkFile);
  const icon = readIcon(dir, app.icon);
  const locales = readLocales(dir);

  // Imported here, never at the top of the file: this module is part of the one file the image's
  // launcher is bundled into, which leaves the build command out (os/elements/kit/launcher.bst).
  const { bundle } = await import("./build.mjs");
  const built = await bundle({ entry: join(dir, "src/main.tsx"), outfile: join(out, "app.mjs"), css: join(dir, "src/app.css"), metafile: true, write: false });
  const code = built.outputFiles.find((f) => f.path.endsWith("app.mjs"));
  const inputs = Object.values(built.metafile.outputs)
    .flatMap((o) => Object.entries(o.inputs))
    .filter(([, { bytesInOutput }]) => bytesInOutput > 0)
    .map(([path]) => resolve(path));

  const files = {
    ...writtenFiles(app, framework, arch, needed(code.text.split("\n", 1)[0])),
    [`files/${APP_DIR}/package.json`]: app.packageJson,
    [`files/${APP_DIR}/dist/app.mjs`]: code.contents,
    [iconPath(app)]: icon,
    ...Object.fromEntries(Object.entries(locales).map(([name, bytes]) => [localesPath + name, bytes])),
    ...Object.fromEntries(Object.entries(licensesOf(inputs)).map(([name, bytes]) => [licensesPath(app) + name, bytes])),
  };
  try {
    mkdirSync(join(out, "files", framework.directory), { recursive: true });
    for (const [path, content] of Object.entries(files)) {
      mkdirSync(dirname(join(out, path)), { recursive: true });
      writeFileSync(join(out, path), content);
    }
    // Every mode is set, whatever the machine's umask.
    chmodSync(out, 0o755);
    for (const { path, stat } of walk(out)) chmodSync(join(out, path), stat.isDirectory() || path === START ? 0o755 : 0o644);
    checkPackage({ dir, out, framework, arch, id });
  } catch (e) {
    rmSync(out, { recursive: true, force: true });
    throw e;
  }
  return app.id;
}
