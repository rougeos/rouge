// The part of the interface that is not in the core (docs/interface-number.md): what an installed
// app relies on in the launcher, the native module's functions and Node. `shared.json` is this
// list, made from the code; the core's own is `core.json` (crates/core/tests/interface).
//
// Two tables are written by hand, because nothing in the code holds them. The check below reads the
// code and fails on a name that stands in neither (`gaps`).
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { DECLARED_FIELDS } from "../node/declaration.mjs";
import { FONT_FILES } from "../node/fonts.mjs";

const KIT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const read = (path) => readFileSync(join(KIT, path), "utf8");

/** The variables an app's bundle reads, each with what it says. */
export const ENVIRONMENT = {
  KIT_ADDON: "the native module's path",
  KIT_APP_HELPER: "the path of the app's own compiled program (kit.helper)",
  KIT_APP_ID: "the app's id",
  KIT_HAS_SETTINGS: "1: the app declares kit.hasSettings",
  KIT_LANG: "the language, given from outside",
  KIT_LAUNCHED_AT: "when the start began, in wall-clock milliseconds",
  KIT_RUNS_WITHOUT_WINDOW: "1: the app declares kit.runsWithoutWindow",
  KIT_SIZE_ASKED: "1: this start was given a size",
  KIT_WINDOWLESS: "1: this start opens no window",
};

/** A variable that was in ENVIRONMENT and is not set any more: what says it now. A line stays as
 *  long as a published number has the variable. */
export const REPLACED = {};

/** The variables a bundle reads that no installed app depends on. */
export const NOT_THE_INTERFACE = {
  KIT_DEBUG: "a trace",
  KIT_DEBUG_DB: "a trace",
  KIT_FAKE_BATTERY_PLAN: "a test's: what startFakeBattery's stand-in says",
  KIT_FAKE_COMPUTER_PLAN: "a test's: what startFakeComputer's stand-in begins with",
  KIT_SYSTEM_HELPER: "a checkout's own helper; the start scripts clear it",
  KIT_TRACE: "a trace",
  KIT_TRACE_NATIVE: "a trace",
  KIT_TRACE_WINDOW: "a trace",
  KIT_VLIST_MAX: "a measurement's setting",
};

/** What an app's exported files say to the start script and the launcher. */
export const START_LINE = {
  start: ["--app", "--bundle", "--files", "--from-bus", "--uris", "--windowless"],
  "did-not-start": [],
};

/** The packages that never go into an app's bundle. A new package is read until it stands here. */
const NOT_BUNDLED = new Set(["canvas", "cli", "inspect"]);

function sources(dir) {
  return readdirSync(dir).flatMap((name) => {
    const at = join(dir, name);
    if (statSync(at).isDirectory()) return name === "test" || name === "node_modules" ? [] : sources(at);
    return /\.[cm]?[jt]sx?$/.test(name) && !/\.(canvas|test)\./.test(name) ? [at] : [];
  });
}

/** The code without its comments, as far as a line can tell. */
const code = (text) => text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|\s)\/\/.*$/gm, "");

/** Every `KIT_` variable the bundled packages name, with a file that does. */
function variables() {
  const found = {};
  for (const name of readdirSync(join(KIT, "packages"))) {
    const src = join(KIT, "packages", name, "src");
    if (NOT_BUNDLED.has(name) || !statSync(src, { throwIfNoEntry: false })) continue;
    for (const file of sources(src)) for (const [v] of code(readFileSync(file, "utf8")).matchAll(/\bKIT_[A-Z_]+\b/g)) found[v] ??= relative(KIT, file);
  }
  return found;
}

/** The members of `interface NAME`, as `{ name: text }`, one space between words. */
function members(text, name) {
  const from = text.indexOf(`export interface ${name} {`);
  if (from < 0) return undefined;
  const body = text.slice(text.indexOf("{", from) + 1, text.indexOf("\n}", from));
  const all = {};
  let depth = 0;
  let start = 0;
  for (let i = 0; i < body.length; i++) {
    if ("({[<".includes(body[i])) depth++;
    else if (")}]".includes(body[i]) || (body[i] === ">" && body[i - 1] !== "=")) depth--;
    else if (body[i] === ";" && depth === 0) {
      const member = body.slice(start, i).replace(/\s+/g, " ").replace(/([(<{[]) /g, "$1").replace(/,? ([)>}\]])/g, "$1").trim();
      start = i + 1;
      all[member.match(/^(?:readonly )?(\w+)/)[1]] = member;
    }
  }
  return all;
}

/** The native module's functions as the bundle calls them, and the forms they name. */
function functions() {
  const text = code(read("packages/react/src/platform.ts"));
  const own = members(text, "NativeHost");
  const forms = {};
  const visit = (said) => {
    for (const [name] of said.matchAll(/\b[A-Z]\w+\b/g)) {
      const form = forms[name] ? undefined : members(text, name);
      if (!form) continue;
      forms[name] = form;
      Object.values(form).forEach(visit);
    }
  };
  Object.values(own).forEach(visit);
  return { functions: own, forms };
}

/** What the native module exports, from its source: a function or a class marked `#[napi]`. */
function exported() {
  const names = new Set();
  const dir = join(KIT, "crates/node-host/src");
  for (const file of readdirSync(dir)) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const m of text.matchAll(/^#\[napi(.*)\]\n(?:(?:#\[.*\]|\/\/.*)\n)*pub (?:async )?(fn|struct) (\w+)/gm)) {
      const given = m[1]?.match(/js_name = "(\w+)"/)?.[1];
      names.add(given ?? (m[2] === "fn" ? m[3].replace(/_(\w)/g, (_, c) => c.toUpperCase()) : m[3]));
    }
  }
  return names;
}

/** The list. */
export function shared() {
  const { functions: own, forms } = functions();
  return {
    about: "Made from the code by kit/packages/cli/interface (node interface.mjs write); docs/interface-number.md. Never by hand.",
    declaration: [...DECLARED_FIELDS].sort(),
    environment: Object.keys(ENVIRONMENT).sort(),
    fonts: Object.keys(FONT_FILES).sort(),
    forms,
    functions: own,
    // What the launcher leaves for the bundle in the process itself.
    given: given(),
    launchFolder: read("crates/core/src/copies.rs").match(/^const FORM: &str = "([^"]+)";$/m)?.[1],
    node: Number(read("tests/ci/setup-fedora.sh").match(/^node_version=(\d+)\./m)?.[1]),
    startLine: START_LINE,
  };
}

function given() {
  const launcher = code(read("packages/cli/node/launch.mjs"));
  const platform = code(read("packages/react/src/platform.ts"));
  const globals = [...new Set(launcher.match(/__kit\w+/g))].filter((n) => platform.includes(n));
  const handed = [...platform.matchAll(/workerData as \{ (\w+)/g)].map((m) => `workerData.${m[1]}`);
  return [...globals, ...handed].sort();
}

/** What the code has and the tables do not, or the tables and not the code: none, when the list is
 *  whole. */
export function gaps() {
  const wrong = [];
  const list = shared();
  const found = variables();
  const known = { ...ENVIRONMENT, ...NOT_THE_INTERFACE };
  for (const [v, file] of Object.entries(found)) {
    if (REPLACED[v]) wrong.push(`${file} reads ${v}, which was replaced: ${REPLACED[v]}`);
    else if (!(v in known)) wrong.push(`${file} reads ${v}, which stands in neither table of packages/cli/interface/shared.mjs`);
  }
  for (const v of Object.keys(known)) if (!(v in found)) wrong.push(`no package that goes into a bundle reads ${v} any more: take it out of its table${v in ENVIRONMENT ? ", and say in REPLACED what says it now" : ""}`);

  const exports = exported();
  for (const name of Object.keys(list.functions)) if (!exports.has(name)) wrong.push(`the bundle may call ${name}, and the native module does not export it`);

  // Every flag that is written into an app's files is in the table, and the launcher knows each.
  const written = new Set();
  for (const file of ["service-files.mjs", "package.mjs", "piece.mjs"]) {
    for (const line of code(read(`packages/cli/node/${file}`)).split("\n")) {
      if (/\bstart\b|Exec/.test(line) && !/Error\(/.test(line)) for (const [, f] of line.matchAll(/ (--[a-z-]+)/g)) written.add(f);
    }
  }
  const table = new Set(Object.values(START_LINE).flat());
  for (const f of written) if (!table.has(f)) wrong.push(`${f} is written into an app's files, and is not in START_LINE`);
  for (const f of table) if (!written.has(f)) wrong.push(`${f} is in START_LINE, and nothing writes it into an app's files`);
  const launcher = code(read("packages/cli/node/cli.mjs")) + code(read("packages/cli/node/open-paths.mjs"));
  for (const f of table) if (!launcher.includes(`"${f}"`)) wrong.push(`${f} is in START_LINE, and the launcher does not know it`);
  for (const c of Object.keys(START_LINE)) if (!launcher.includes(`case "${c}"`)) wrong.push(`the launcher has no command ${c}`);

  for (const key of ["launchFolder", "node"]) if (!list[key]) wrong.push(`${key} was not found in the code`);
  if (!list.given.length) wrong.push("what the launcher leaves for the bundle was not found in the code");
  return wrong;
}
