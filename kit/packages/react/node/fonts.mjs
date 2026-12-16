// The design language's font files (kit/fonts/fetch.sh puts them in kit/fonts/files, gitignored):
// where they are, which are in use, and a guard for what draws to be measured. Without them the
// renderer draws with its own default font, which has other metrics: pictures and measurements
// would differ from another machine's with nothing saying why.
//
//   node packages/react/node/fonts.mjs check      exit 1, naming fetch.sh, if a file is missing
//   node packages/react/node/fonts.mjs describe   one line: the fonts in use, file and short hash
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const FONT_DIR = resolve(here, "../../../fonts/files");
/** The files of each role, as the launcher sets them (KIT_FONT_INTERFACE, KIT_FONT_CODE). */
export const FONT_FILES = {
  KIT_FONT_INTERFACE: ["InterVariable.ttf", "InterVariable-Italic.ttf"],
  KIT_FONT_CODE: ["FiraCode-VF.ttf"],
};
const FETCH = "kit/fonts/fetch.sh";

/** The files a role uses: the environment's, or ours when they have been fetched. */
export function fontsOf(role) {
  const env = process.env[role];
  if (env !== undefined) return env.split(":").filter(Boolean);
  return FONT_FILES[role].map((f) => resolve(FONT_DIR, f)).filter((p) => existsSync(p));
}

/** Our font files that are missing, for the roles the environment does not set. */
export function missingFonts() {
  const out = [];
  for (const [role, files] of Object.entries(FONT_FILES)) {
    if (process.env[role] !== undefined) continue;
    for (const f of files) if (!existsSync(resolve(FONT_DIR, f))) out.push(f);
  }
  return out;
}

/** The fonts in use, file and the first 12 hex digits of its SHA-256 ("none" for a role without). */
export function describeFonts() {
  const parts = [];
  for (const role of Object.keys(FONT_FILES)) {
    const files = fontsOf(role).filter((p) => existsSync(p));
    if (!files.length) parts.push(`${role === "KIT_FONT_CODE" ? "code" : "interface"}: the renderer's default`);
    for (const p of files) parts.push(`${basename(p)} ${createHash("sha256").update(readFileSync(p)).digest("hex").slice(0, 12)}`);
  }
  return `fonts: ${parts.join(", ")}`;
}

/** Why `what` cannot run without the font files, or null when they are all there. */
export function fontsProblem(what = "this run") {
  const missing = missingFonts();
  if (!missing.length) return null;
  return `${what}: the framework's font files are missing from kit/fonts/files (${missing.join(", ")}); fetch them with ${FETCH}. Without them text is drawn with the renderer's default font, so pictures and measurements would not match another machine's.`;
}

/** For what draws to be measured: stop, naming the fetch script, if a font file is missing. */
export function requireFonts(what = "this run") {
  const p = fontsProblem(what);
  if (!p) return;
  console.error(p);
  process.exit(1);
}

/** For an app: one line when a role falls back to the renderer's default font. */
export function warnMissingFonts() {
  const missing = missingFonts();
  if (missing.length) console.error(`kit: ${missing.join(", ")} not found in kit/fonts/files; text uses the renderer's default font (fetch the fonts with ${FETCH})`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const cmd = process.argv[2];
  if (cmd === "check") requireFonts(process.argv[3] || "this run");
  else if (cmd === "describe") console.log(describeFonts());
  else { console.error("usage: fonts.mjs check [what] | describe"); process.exit(2); }
}
