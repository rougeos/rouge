// The design language's font files (committed in kit/fonts/files; kit/fonts/README.md):
// where they are, which are in use, and a guard for what draws to be measured. Without them the
// renderer draws with its own default font, which has other metrics: pictures and measurements
// would differ from another machine's with nothing saying why.
//
//   node packages/cli/node/fonts.mjs check      exit 1, naming the files, if one is missing
//   node packages/cli/node/fonts.mjs describe   one line: the fonts in use, file and short hash
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const FONT_DIR = resolve(here, "../../../fonts/files");
/** The files of each role, as the launcher sets them (KIT_FONT_INTERFACE, KIT_FONT_CODE). */
export const FONT_FILES = {
  KIT_FONT_INTERFACE: ["InterVariable.ttf", "InterVariable-Italic.ttf"],
  KIT_FONT_CODE: ["FiraCode-VF.ttf"],
};
/** The files a role uses: the environment's, or ours when they are there. */
export function fontsOf(role) {
  const env = process.env[role];
  const files = env !== undefined ? env.split(":").filter(Boolean) : FONT_FILES[role].map((f) => resolve(FONT_DIR, f)).filter((p) => existsSync(p));
  // T251's font compare preview (branch scaffolding, not for landing): Noto Sans, kept untracked
  // in the checkout's build/t251/fonts, registered after Inter so that Inter stays the window's
  // interface font and Noto Sans can be named by the preview's entry. Added to a list the
  // environment gives too: a preview opened from the Tasks app inherits that app's list.
  // Every font file there is registered the same way (Noto Sans, and the fallbacks compared).
  const dir = resolve(here, "../../../../build/t251/fonts");
  // T251_FONTS=none leaves them out, for a picture of what the system's own fallback draws.
  if (role !== "KIT_FONT_INTERFACE" || process.env.T251_FONTS === "none" || !existsSync(dir)) return files;
  const preview = readdirSync(dir).filter((f) => f.endsWith(".ttf")).sort().map((f) => resolve(dir, f));
  return [...files, ...preview.filter((p) => !files.includes(p))];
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
  return `${what}: the framework's font files are missing from kit/fonts/files (${missing.join(", ")}): they are committed there, so the checkout is broken or incomplete; restore them with "git checkout -- kit/fonts/files". Without them text is drawn with the renderer's default font, so pictures and measurements would not match another machine's.`;
}

/** For what draws to be measured: stop, naming the missing files, if a font file is missing. */
export function requireFonts(what = "this run") {
  const p = fontsProblem(what);
  if (!p) return;
  console.error(p);
  process.exit(1);
}

/** For an app: one line when a role falls back to the renderer's default font. */
export function warnMissingFonts() {
  const missing = missingFonts();
  if (missing.length) console.error(`kit: ${missing.join(", ")} not found in kit/fonts/files; text uses the renderer's default font (they are committed: the checkout is incomplete; "git checkout -- kit/fonts/files" restores them)`);
}

// Only when this file itself is the program: in a bundle (the image's kit-react.mjs) the file
// is the bundle's, and argv[1] names it too.
if (process.argv[1] && basename(fileURLToPath(import.meta.url)) === "fonts.mjs" && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const cmd = process.argv[2];
  if (cmd === "check") requireFonts(process.argv[3] || "this run");
  else if (cmd === "describe") console.log(describeFonts());
  else { console.error("usage: fonts.mjs check [what] | describe"); process.exit(2); }
}
