// `kit-react intl`: the translation files of the package in the folder it is run in
// (catalogs.mjs; docs/making-an-app.md, "Languages").
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { checkLanguage, codeMessages, declaredLanguages, extract, isBroken, languageProblem, languagesOf, problemLine, readEntries } from "./catalogs.mjs";

const REPOSITORY = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const USAGE = "usage: kit-react intl extract | check [--release] [--all] | add LANGUAGE | todo LANGUAGE [--json]\n";

/** The framework's packages and the repository's apps that have translations or declare some. */
function everyPackage() {
  return ["kit/packages", "kit/apps", "desktop/apps", "tools", "apps"].flatMap((root) =>
    readdirSync(join(REPOSITORY, root))
      .sort()
      .map((name) => join(REPOSITORY, root, name))
      .filter((dir) => existsSync(join(dir, "package.json")) && (existsSync(join(dir, "locales")) || declaredLanguages(dir).length)),
  );
}

/** A line a problem and one a language; fails on a broken file, and with --release on a text
 *  that is missing or out of date in a language the package declares. */
function check(dir, name, isRelease) {
  const messages = codeMessages(dir);
  const declared = declaredLanguages(dir);
  let isFailed = false;
  for (const language of [...new Set([...languagesOf(dir), ...declared])].sort()) {
    const { problems, drafts, count } = checkLanguage(messages, dir, language);
    for (const p of problems) process.stdout.write(`${problemLine(p)}\n`);
    const broken = problems.filter(isBroken).length;
    const of = (kind) => problems.filter((p) => p.kind === kind).length;
    process.stdout.write(`${name}${language}: ${count} messages, ${broken} broken, ${of("missing")} missing, ${of("stale")} stale, ${drafts} draft\n`);
    isFailed ||= broken > 0 || (isRelease && declared.includes(language) && problems.length > 0);
  }
  return isFailed;
}

function todo(dir, language, isJson) {
  const messages = codeMessages(dir);
  const entries = readEntries(dir, language);
  const left = checkLanguage(messages, dir, language).problems.map((p) => ({ id: p.id, kind: p.kind, text: p.text, ...(entries.get(p.id) ?? {}) }));
  if (isJson) process.stdout.write(`${JSON.stringify(left, null, 2)}\n`);
  else for (const e of left) process.stdout.write(`${e.id}  ${e.kind}  ${(e.where ?? []).join(" ")}\n  ${JSON.stringify(e.source)}${e.note ? `\n  note: ${e.note}` : ""}\n`);
  if (!isJson) process.stdout.write(`${language}: ${left.length} to do of ${messages.size}\n`);
}

/** Runs the command; returns the process's exit code. */
export function intlCommand(argv, dir = process.cwd()) {
  const [command, ...rest] = argv;
  const language = rest.find((a) => !a.startsWith("--"));
  const has = (flag) => rest.includes(flag);
  try {
    if (command === "check") {
      if (!has("--all")) return check(dir, "", has("--release")) ? 1 : 0;
      const failed = everyPackage().map((p) => check(p, `${relative(REPOSITORY, p)} `, has("--release")));
      return failed.includes(true) ? 1 : 0;
    }
    if (!existsSync(join(dir, "package.json"))) throw new Error(`${dir} has no package.json: run the command in a package's folder`);
    if (command === "extract") {
      const lines = extract(dir, declaredLanguages(dir));
      process.stdout.write(lines.length ? `${lines.join("\n")}\n` : "no languages yet: kit-react intl add LANGUAGE\n");
      return 0;
    }
    if (command === "add" || command === "todo") {
      const problem = language === undefined ? "name the language" : languageProblem(language);
      if (problem) throw new Error(problem);
      if (command === "todo") todo(dir, language, has("--json"));
      else process.stdout.write(`${extract(dir, [language]).join("\n")}\n`);
      return 0;
    }
    process.stderr.write(USAGE);
    return 2;
  } catch (e) {
    process.stderr.write(`kit-react intl: ${e.message}\n`);
    return 1;
  }
}
