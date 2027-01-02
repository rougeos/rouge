// `kit-react package`: the folder an app's Flatpak is made from, written from the app's own
// declaration (T656; docs/proposals/app-skeleton.md, section 4, "What the packaging step hands
// over"). It is the layout `flatpak build-export` reads: `metadata`, `files/` (what the app sees
// at /app), `export/` (what the system sees of it) and `branch`. The base system's element turns it
// into a commit and adds nothing.
//
//   kit-react package --framework framework.json --arch x86_64|aarch64 --out DIR [--id ID]
//                    [--helper FILE --helper-licenses DIR]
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
// `--helper` is the one compiled program an app may carry, which its declaration names (kit.helper,
// T2067, docs/app-helper.md). It is compiled elsewhere, for `--arch`, and copied as it is. The
// folder of its licenses goes along, whole.
//
// The names of the framework's extension, its branch and its paths are the base system's: they
// are read from framework.json, which its element writes, and are spelled nowhere here.
//
// Before the folder is handed over, `checkPackage` reads it back from the disk and compares it
// with the declaration; a folder that fails is removed.
import { chmodSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { plainText } from "../../intl/src/messageFormat.ts";
import { APP_ID_NAMESPACE, appIdProblem, helperPath, readDeclaration, reasonId, refuseUnknownFields } from "./declaration.mjs";
import { iconPath, readIcon } from "./icon.mjs";
import { firstLine, needed } from "./interface-line.mjs";
import { mimeTypes, oneLine, opensReadOnly } from "./service-files.mjs";

/** The architectures an app is packaged for, as Flatpak names them. */
export const ARCHES = ["x86_64", "aarch64"];

/** Where the app is, under /app. */
const APP_DIR = "lib/app";
const START = "files/bin/start";
/** For each architecture, the number an ELF file has for it and the loader its programs name. */
const ELF = {
  x86_64: { machine: 62, loader: "/lib64/ld-linux-x86-64.so.2" },
  aarch64: { machine: 183, loader: "/lib/ld-linux-aarch64.so.1" },
};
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
/** The web engine's extension, which only an app with a web view names (T1662). A framework.json
 *  may lack all three. */
const WEB_ENGINE = {
  web_engine: FRAMEWORK.extension,
  web_engine_branch: BRANCH,
  web_engine_directory: PATH,
};
/** An app has a web view when it depends on this package. A developer writes nothing else. */
const WEB_PACKAGE = "@rouge-kit/web";
const LICENSE_FILE = /^(LICEN[SC]E|COPYING|NOTICE)/i;

/** The sockets of the system's that a package may ask of its sandbox, each for its own field of the
 *  declaration: kit.usesAppsService, the apps service's; kit.usesEnvironmentSessions, the sessions of
 *  the development environments (the socket itself, not its folder). The paths and the mode are written
 *  here and nowhere else. */
const SOCKETS = {
  usesAppsService: "xdg-run/rouge-apps/apps:ro",
  usesEnvironmentSessions: "xdg-run/rouge-environments/sessions.sock:ro",
};
const filesystems = (app) => Object.keys(SOCKETS).filter((field) => app[field]).map((field) => `${SOCKETS[field]};`).join("");

/** For each language we write a reason in, what its key is called in Flatpak's metadata (D450): a
 *  locale as key files and desktop entries write them, one a language. A new one takes a row. */
export const KEY_LANGUAGES = { de: "de", es: "es", fr: "fr", it: "it", ko: "ko", "pt-BR": "pt_BR", "zh-Hans": "zh_CN", "zh-Hant": "zh_TW" };

const byName = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const xml = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
/** A text as a desktop entry's value holds it: a backslash is written twice. */
const entryText = (s) => s.replaceAll("\\", "\\\\");

/** A value of a key file: a backslash is written twice, and a space at the start as \s, which
 *  would be dropped otherwise. */
const keyValue = (s) => s.replaceAll("\\", "\\\\").replace(/^ +/, (spaces) => "\\s".repeat(spaces.length));

/** The languages other than English that the app says it ships in. */
const shipped = (app) => [...new Set(app.languages ?? [])].filter((l) => new Intl.Locale(l).language !== "en");

/** The group of ours in `metadata` that says why the app wants each thing (D450), or nothing.
 *  `catalogs`: for each language, the app's compiled messages by id. The line without a language is
 *  the English of the declaration. */
function permissionsGroup(app, catalogs) {
  const lines = Object.entries(app.permissions ?? {}).flatMap(([word, { reason }]) => [
    `${word}=${keyValue(reason)}`,
    ...shipped(app)
      .filter((language) => catalogs[language]?.[reasonId(word)] !== undefined)
      .map((language) => `${word}[${KEY_LANGUAGES[language]}]=${keyValue(plainText(catalogs[language][reasonId(word)]))}`)
      .sort(byName),
  ]);
  return lines.length ? `[X-Sandbox-Permissions]\n${lines.join("\n")}\n\n` : "";
}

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
  if (Object.keys(WEB_ENGINE).some((key) => said[key] !== undefined)) {
    for (const [key, form] of Object.entries(WEB_ENGINE)) {
      if (typeof said[key] !== "string" || !form.test(said[key])) throw new Error(`--framework ${file}: "${key}" is ${said[key] === undefined ? "missing" : `not valid: ${JSON.stringify(said[key])}`}`);
      framework[key] = said[key];
    }
  }
  for (const key of ["directory", "web_engine_directory"]) {
    const directory = framework[key];
    if (["bin", "share", "lib"].includes(directory) || `${directory}/`.startsWith(`${APP_DIR}/`)) {
      throw new Error(`--framework ${file}: "${key}" ${directory} would cover the app's own files`);
    }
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
  refuseUnknownFields(file, pkg.kit);
  if (decl.hasWindow === false) throw new Error(`${file}: kit.hasWindow is false: a piece of the desktop ships in the image, not as a package`);
  if (decl.links?.length) throw new Error(`${file}: kit.links: a link reaches an app that ships in the image, and not a package`);
  for (const key of ["name", "summary", "description", "icon"]) if (!decl[key]?.trim()) throw new Error(`${file}: kit.${key} is missing`);
  for (const key of ["name", "summary", "description"]) oneLine(`kit.${key}`, decl[key]);
  const unnamed = Object.keys(decl.permissions ?? {}).length ? shipped(decl).find((language) => !Object.hasOwn(KEY_LANGUAGES, language)) : undefined;
  if (unnamed) throw new Error(`${file}: kit.languages: ${unnamed} has no name in the package's metadata yet, so a permission's reason cannot be written in it (KEY_LANGUAGES, node/package.mjs)`);
  if (typeof pkg.license !== "string" || !pkg.license) throw new Error(`${file}: license is missing`);
  const app = { ...decl, license: oneLine("license", pkg.license), packageJson: readFileSync(file), hasWebView: pkg.dependencies?.[WEB_PACKAGE] !== undefined };
  if (trialId === undefined) return app;
  const problem = appIdProblem(trialId);
  if (problem) throw new Error(`--id ${trialId}: ${problem}`);
  if (trialId.startsWith(`${APP_ID_NAMESPACE}.`)) throw new Error(`--id ${trialId}: a trial build takes an id outside ${APP_ID_NAMESPACE}: on Rouge an app under it starts only from the image`);
  const name = `${app.name} (Trial)`;
  Object.assign(pkg.kit, { id: trialId, name });
  // Those sockets are for ids of ours: a trial neither says that it uses one nor asks for it.
  for (const field of [...Object.keys(SOCKETS), "hasSettings"]) delete pkg.kit[field];
  return { ...app, id: trialId, name, usesAppsService: false, usesEnvironmentSessions: false, hasSettings: false, packageJson: Buffer.from(`${JSON.stringify(pkg, null, 2)}\n`) };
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
    const name = npm ? npm[2].replace("/", "__") : existsSync(join(dir, "yarn.lock")) ? "rouge" : basename(dir);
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

/** The extensions an app names, each with where it is mounted: the framework, and the web engine
 *  for an app with a web view. */
function extensions(app, framework) {
  const out = [{ name: framework.extension, directory: framework.directory, version: framework.branch, libraries: framework.libraries }];
  if (!app.hasWebView) return out;
  if (!framework.web_engine) throw new Error(`the app depends on ${WEB_PACKAGE}, and this framework.json names no web engine`);
  return [...out, { name: framework.web_engine, directory: framework.web_engine_directory, version: framework.web_engine_branch }];
}

const extensionGroup = ({ name, directory, version, libraries }) => `[Extension ${name}]
directory=${directory}
version=${version}
${libraries ? `add-ld-path=${libraries}\n` : ""}no-autodownload=false
autodelete=false
`;

// The last group is ours: Flatpak carries it and gives it no meaning. The base system's apps service
// reads it before a download, against the framework that will be there (docs/interface-number.md).
// Every app built with the framework follows the person's key for shortcuts itself (D257): the
// compositor tells such an app what is held, and translates nothing for it.
// An app that only shows files (`kit.opensReadOnly`, D239) has a tag that says so: Flatpak drops the
// line of ours from the entry that it installs, and writes these tags into it (`X-Flatpak-Tags`,
// read by kit_core::entries::opens_read_only).
// Every app may see the desktop's reader of menus, so that it knows who may ask for its own (D489;
// docs/proposals/app-commands-on-the-desktop.md, "Who may ask an app"). It may see it only: no call.
const metadata = (app, framework, arch, needs, catalogs) => `[Application]
name=${app.id}
runtime=org.freedesktop.Platform/${arch}/${framework.platform}
sdk=org.freedesktop.Sdk/${arch}/${framework.platform}
command=start
${app.opensReadOnly ? "tags=opens-read-only;\n" : ""}
[Context]${app.usesNetwork ? "\nshared=network;" : ""}
sockets=wayland;${app.playsSound ? "pulseaudio;" : ""}
devices=dri;
${filesystems(app) ? `filesystems=${filesystems(app)}\n` : ""}
[Session Bus Policy]
com.rougeos.Menus=see
${app.hasSettings ? "com.rougeos.AppSettings=talk\n" : ""}
${extensions(app, framework).map(extensionGroup).join("\n")}
[X-Rouge]
follows-shortcut-key=true

${permissionsGroup(app, catalogs)}[Rouge Framework]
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
function writtenFiles(app, framework, arch, needs, catalogs) {
  return {
    metadata: metadata(app, framework, arch, needs, catalogs),
    branch: `${framework.app_branch}\n`,
    [START]: startScript(framework),
    [`export/share/applications/${app.id}.desktop`]: desktopEntry(app),
    [`export/share/metainfo/${app.id}.metainfo.xml`]: metainfo(app),
  };
}

/** Why a file of the package's translations is not one the build writes, or undefined. */
function catalogProblem(name, text) {
  if (!/^[A-Za-z0-9-]+\.json$/.test(name)) return "its name is not <language>.json";
  try {
    const { messages } = JSON.parse(text);
    if (typeof messages === "object" && messages !== null && Object.values(messages).every((m) => typeof m === "string")) return undefined;
  } catch {}
  return "it is not a compiled catalog";
}

/** Why `bytes` are not a program for `arch`, or undefined. A program names its loader, which a
 *  library does not. Which libraries it needs is the base system's to check: it knows the platform's. */
export function programProblem(bytes, arch) {
  if (bytes.length < 64 || bytes.readUInt32BE(0) !== 0x7f454c46 || bytes[4] !== 2 || bytes[5] !== 1) return "it is not a compiled program for Linux (ELF, 64 bits)";
  const { machine, loader } = ELF[arch];
  const its = bytes.readUInt16LE(18);
  if (its !== machine) return `it is built for ${ARCHES.find((a) => ELF[a].machine === its) ?? `another processor (${its})`}, not ${arch}`;
  try {
    const [table, size, count] = [Number(bytes.readBigUInt64LE(32)), bytes.readUInt16LE(54), bytes.readUInt16LE(56)];
    for (let i = 0, at = table; i < count; i++, at += size) {
      if (bytes.readUInt32LE(at) !== 3) continue; // PT_INTERP
      const [from, length] = [8, 32].map((field) => Number(bytes.readBigUInt64LE(at + field)));
      const named = bytes.toString("latin1", from, from + length).replace(/\0$/, "");
      return named === loader ? undefined : `it names the loader ${JSON.stringify(named)}, not ${loader}`;
    }
  } catch {
    return "it is cut short";
  }
  return "it names no loader: a library, or a program linked in another way than the platform's";
}

/** Where the app's helper lies in a package, if it declares one. */
const helperIn = (app) => app.helper && `files/${APP_DIR}/${helperPath(app.helper.name)}`;
const modeOf = (app, path, stat) => (stat.isDirectory() || path === START || path === helperIn(app) ? 0o755 : 0o644);

const licensesPath = (app) => `files/share/licenses/${app.id}/`;
const localesPath = `files/${APP_DIR}/dist/app.locales/`;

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
  // The reasons' translations are read back from the catalogs that the package carries.
  const carried = {};
  for (const language of Object.keys(app.permissions ?? {}).length ? shipped(app) : []) {
    try {
      carried[language] = JSON.parse(readFileSync(join(out, localesPath, `${language}.json`), "utf8")).messages;
    } catch {}
    for (const word of Object.keys(app.permissions)) {
      if (carried[language]?.[reasonId(word)] === undefined) problems.push(`metadata: the reason for ${word} is missing in ${language}: the package's catalog does not have it`);
    }
  }
  const written = writtenFiles(app, framework, arch, said, carried);
  const copied = {
    [`files/${APP_DIR}/package.json`]: app.packageJson,
    [`export/share/${iconPath(app.id)}`]: readIcon(dir, app.icon),
  };
  const bundle = `files/${APP_DIR}/dist/app.mjs`;
  const mounts = extensions(app, framework).map(({ directory }) => `files/${directory}`);
  // The compiled translations: which there are is the build's to say, so each is read for its form.
  const locales = existsSync(join(out, localesPath)) ? readdirSync(join(out, localesPath)).map((name) => localesPath + name) : [];
  for (const path of locales) {
    const problem = catalogProblem(basename(path), readFileSync(join(out, path), "utf8"));
    if (problem) problems.push(`${path}: ${problem}`);
  }
  const helper = helperIn(app);
  const files = new Set([...Object.keys(written), ...Object.keys(copied), ...locales, bundle, ...(helper ? [helper] : [])]);
  const folders = new Set([...mounts, ...mounts.flatMap(parents), ...parents(`${licensesPath(app)}x`), ...[...files].flatMap(parents)]);
  const isLicense = (path) => path.startsWith(licensesPath(app));

  const found = new Set();
  let licenses = 0;
  for (const { path, stat } of walk(out)) {
    const mode = stat.mode & 0o7777;
    const want = modeOf(app, path, stat);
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
  for (const mount of mounts) if (!existsSync(join(out, mount))) problems.push(`${mount} is missing: an extension is mounted there`);
  if (!licenses) problems.push(`${licensesPath(app)} holds no license`);

  if (helper && found.has(helper)) {
    const problem = programProblem(readFileSync(join(out, helper)), arch);
    if (problem) problems.push(`${helper}: ${problem}`);
  }
  if (helper && ![...found].some((path) => path.startsWith(`${licensesPath(app)}${app.helper.name}/`))) problems.push(`${licensesPath(app)}${app.helper.name}/ holds no license of the helper`);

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

/** The files of the app's helper: the program `file` and all that is in the folder `licenses`, as the
 *  package holds them. What they are is checkPackage's to judge, in the package. */
function readHelper(app, file, licenses) {
  if (!app.helper) {
    if (file !== undefined || licenses !== undefined) throw new Error("--helper: the app declares no helper (kit.helper)");
    return {};
  }
  const { name } = app.helper;
  if (!file) throw new Error(`--helper FILE is missing: the program ${name}, which kit.helper declares`);
  if (!licenses) throw new Error(`--helper-licenses DIR is missing: the licenses of what ${name} is built from`);
  if (!lstatSync(file).isFile()) throw new Error(`--helper ${file} is not a plain file`);
  const files = { [helperIn(app)]: readFileSync(file) };
  for (const { path, stat } of walk(licenses)) {
    if (stat.isDirectory()) continue;
    if (!stat.isFile()) throw new Error(`--helper-licenses ${licenses}: ${path} is not a plain file`);
    files[`${licensesPath(app)}${name}/${path}`] = readFileSync(join(licenses, path));
  }
  return files;
}

/** `kit-react package`: the package of the app in `dir`, written in the new folder `out`. `id`:
 *  another id than the app's own, for a trial build. `helper` and `helperLicenses`: the program that
 *  the app declares and the folder of its licenses. Returns the id it is packaged under. */
export async function packageApp({ dir, out, framework: frameworkFile, arch, id, helper, helperLicenses }) {
  if (!frameworkFile) throw new Error("--framework FILE is missing: the base system's framework.json");
  if (!ARCHES.includes(arch)) throw new Error(`--arch ${arch ?? ""}: name one of ${ARCHES.join(", ")}`);
  if (!out) throw new Error("--out DIR is missing: the folder to write");
  if (existsSync(out)) throw new Error(`--out ${out} exists: a package is written in a new folder`);
  const app = readApp(dir, id);
  const helperFiles = readHelper(app, helper, helperLicenses);
  const framework = readFramework(frameworkFile);
  const icon = readIcon(dir, app.icon);

  // Imported here, never at the top of the file: this module is part of the one file the image's
  // launcher is bundled into, which leaves the build command out (os/elements/kit/launcher.bst).
  const { bundle, catalogFiles } = await import("./build.mjs");
  const built = await bundle({ entry: join(dir, "src/main.tsx"), outfile: join(out, "app.mjs"), css: join(dir, "src/app.css"), write: false });
  const code = built.outputFiles.find((f) => f.path.endsWith("app.mjs"));
  const inputs = Object.values(built.metafile.outputs)
    .flatMap((o) => Object.entries(o.inputs))
    .filter(([, { bytesInOutput }]) => bytesInOutput > 0)
    .map(([path]) => resolve(path));

  const licenses = licensesOf(inputs);
  if (app.helper && Object.keys(licenses).some((path) => path.startsWith(`${app.helper.name}/`))) throw new Error(`kit.helper.name ${app.helper.name} is the name of a package in the bundle: their licenses would share a folder`);

  const files = {
    ...writtenFiles(app, framework, arch, needed(code.text.split("\n", 1)[0]), Object.fromEntries(Object.entries(built.catalogs).map(([language, c]) => [language, c.messages]))),
    [`files/${APP_DIR}/package.json`]: app.packageJson,
    [`files/${APP_DIR}/dist/app.mjs`]: code.contents,
    [`export/share/${iconPath(app.id)}`]: icon,
    ...catalogFiles(localesPath, built.catalogs),
    ...Object.fromEntries(Object.entries(licenses).map(([name, bytes]) => [licensesPath(app) + name, bytes])),
    ...helperFiles,
  };
  try {
    for (const { directory } of extensions(app, framework)) mkdirSync(join(out, "files", directory), { recursive: true });
    for (const [path, content] of Object.entries(files)) {
      mkdirSync(dirname(join(out, path)), { recursive: true });
      writeFileSync(join(out, path), content);
    }
    // Every mode is set, whatever the machine's umask.
    chmodSync(out, 0o755);
    for (const { path, stat } of walk(out)) chmodSync(join(out, path), modeOf(app, path, stat));
    checkPackage({ dir, out, framework, arch, id });
  } catch (e) {
    rmSync(out, { recursive: true, force: true });
    throw e;
  }
  return app.id;
}
