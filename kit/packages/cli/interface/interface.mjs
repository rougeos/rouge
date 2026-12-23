// The interface toward an installed app, and its number (docs/interface-number.md).
//
//   node interface.mjs                           checks (npm test runs it): exits 1 with what is wrong
//   node interface.mjs write                     writes shared.json and the version the change asks for
//   node interface.mjs write --judged AT "why"   an older bundle is still served by the changed AT
//   node interface.mjs write --new-number "why"  something is taken away for good: the next number
//   node interface.mjs publish                   copies the lists to published/NUMBER, and builds the
//                                                bundle kept there for a new number; part of a
//                                                publication, never of a change
//   node interface.mjs app DIR                   writes into DIR what `publish` would keep of the app
//
// The core's list, core.json, is written by its own test (crates/core/tests/interface/main.rs).
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { compare, versionFor } from "./compare.mjs";
import { cleanCommit, olderProblems, writeApp } from "./older.mjs";
import { REPLACED, gaps, shared } from "./shared.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const json = (path) => JSON.parse(readFileSync(path, "utf8"));
const text = (v) => `${JSON.stringify(v, null, 2)}\n`;

/** The newest number under published/, with its lists; undefined before the first publication. */
export function published(here = HERE) {
  const dir = join(here, "published");
  const newest = existsSync(dir) ? readdirSync(dir).map(Number).filter(Number.isInteger).sort((a, b) => b - a)[0] : undefined;
  if (newest === undefined) return undefined;
  const at = join(dir, String(newest));
  return { version: json(join(at, "version.json")).version, core: json(join(at, "core.json")), shared: json(join(at, "shared.json")) };
}

/** What stands against the lists as they are: nothing, when all is well. */
export function check(here = HERE, now = shared(), missing = gaps()) {
  const wrong = [...missing, ...olderProblems(join(here, "published"))];
  const said = json(join(here, "version.json"));
  if (JSON.stringify(json(join(here, "shared.json"))) !== JSON.stringify(now)) wrong.push("shared.json is not what the code has: node kit/packages/cli/interface/interface.mjs write");
  const last = published(here);
  const { version, stops } = decide(last, { core: json(join(here, "core.json")), shared: now }, said);
  if (stops.length) wrong.push(...refusal(last, stops));
  else if (version !== said.version) wrong.push(`version.json says ${said.version}, and this is ${version}: node kit/packages/cli/interface/interface.mjs write`);
  return wrong;
}

function decide(last, now, said) {
  return versionFor(last?.version, last ? compare(last, now, REPLACED) : undefined, said);
}

const refusal = (last, stops) => [
  `an app built for ${last.version} would no longer work:`,
  ...stops.map((s) => `  - ${s}`),
  "keep the old form working; or see `--judged` and `--new-number` in docs/interface-number.md",
];

function write(args) {
  const missing = gaps();
  if (missing.length) return missing;
  const file = join(HERE, "version.json");
  const said = json(file);
  if (args[0] === "--new-number") {
    if (!args[1]) return ["--new-number needs its reason"];
    said.why = args[1];
  } else if (args[0] === "--judged") {
    if (!args[1] || !args[2]) return ["--judged needs what changed, as the check names it, and why an older bundle is still served"];
    said.judged = { ...said.judged, [args[1]]: args[2] };
  } else if (args.length) return [`write does not know ${args[0]}`];
  const now = shared();
  const last = published();
  const { version, stops } = decide(last, { core: json(join(HERE, "core.json")), shared: now }, said);
  if (stops.length) return refusal(last, stops);
  writeFileSync(join(HERE, "shared.json"), text(now));
  writeFileSync(file, text({ ...said, version }));
  process.stdout.write(`the interface is ${version}\n`);
  return [];
}

/** `here`: where the lists are read and written; `commit`: what is published. */
export async function publish(here = HERE, commit = cleanCommit()) {
  const wrong = check(here);
  if (wrong.length) return wrong;
  const said = json(join(here, "version.json"));
  const at = join(here, "published", said.version.split(".")[0]);
  // The bundle of a number's first publication stays for all its steps: the oldest asks the most.
  if (!existsSync(join(at, "older.json"))) await writeApp(at, commit);
  for (const f of ["core.json", "shared.json"]) writeFileSync(join(at, f), readFileSync(join(here, f)));
  // The reasons were this publication's: the next change starts with none.
  writeFileSync(join(at, "version.json"), text(said));
  writeFileSync(join(here, "version.json"), text({ version: said.version }));
  process.stdout.write(`published ${said.version}\n`);
  return [];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, ...args] = process.argv.slice(2);
  const commands = { write: () => write(args), publish: () => publish(), app: () => writeApp(args[0], null).then(() => []) };
  const wrong = command === undefined ? check() : command in commands ? await commands[command]() : [`no command ${command}: see the top of interface.mjs`];
  if (wrong.length) {
    process.stderr.write(`the interface toward an installed app:\n${wrong.join("\n")}\n`);
    process.exit(1);
  }
}
