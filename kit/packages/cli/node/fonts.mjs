// The design language's font files (committed in kit/fonts/files; kit/fonts/README.md):
// where they are, which are in use, and a guard for what draws to be measured. Without them the
// renderer draws with its own default font, which has other metrics: pictures and measurements
// would differ from another machine's with nothing saying why.
//
//   node packages/cli/node/fonts.mjs check      exit 1, naming the files, if one is missing
//   node packages/cli/node/fonts.mjs describe   one line: the fonts in use, file and short hash
//   node packages/cli/node/fonts.mjs get ROLE   the role's variable as the launcher sets it
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const FONT_DIR = resolve(here, "../../../fonts/files");
/** The files of each role, as the launcher sets them. KIT_FONT_SCRIPTS has the interface font's
 *  files for one script each, after the script's tag (D232); they are opened only for a text in
 *  that script. */
export const FONT_FILES = {
  KIT_FONT_INTERFACE: ["InterVariable.ttf", "InterVariable-Italic.ttf"],
  // Preview only (T2870): the candidates. The first is the monospace slot.
  KIT_FONT_CODE: ["FiraCode-VF.ttf", "JetBrainsMono-VF.ttf", "GeistMono-VF.ttf", "IBMPlexMono-VF.ttf", "CommitMono-VF.ttf", "MonaspaceNeon-VF.ttf",
    "NotoSansMono-Regular.ttf", "NotoSansMono-Medium.ttf", "NotoSansMono-SemiBold.ttf", "NotoSansMono-Bold.ttf", "DejaVuSansMono.ttf", "DejaVuSansMono-Bold.ttf",
    "OpenMono-Regular.ttf", "OpenMono-Medium.ttf", "OpenMono-SemiBold.ttf", "OpenMono-Bold.ttf", "OpenMono-Italic.ttf", "OpenMono-BoldItalic.ttf"],
  KIT_FONT_SCRIPTS: ["Thai=RougeSystemThai.ttf", "Hang=RougeSystemKorean.ttf"],
};
/** What the renderer draws with where a role has no file. */
const WITHOUT = {
  KIT_FONT_INTERFACE: "interface: the renderer's default",
  KIT_FONT_CODE: "code: the renderer's default",
  KIT_FONT_SCRIPTS: "scripts: the system's fonts",
};
/** An entry's path, without the tag of its script. */
const pathOf = (entry) => entry.replace(/^[A-Z][a-z]{3}=/, "");
/** One of FONT_FILES as the launcher passes it: its path whole. */
const placed = (entry) => entry.replace(/[^=]+$/, (file) => resolve(FONT_DIR, file));
/** The files a role uses, as in its variable: the environment's, or ours when they are there. */
export function fontsOf(role) {
  const env = process.env[role];
  if (env !== undefined) return env.split(":").filter(Boolean);
  return FONT_FILES[role].map(placed).filter((p) => existsSync(pathOf(p)));
}

/** Our font files that are missing, for the roles the environment does not set. */
export function missingFonts() {
  const out = [];
  for (const [role, files] of Object.entries(FONT_FILES)) {
    if (process.env[role] !== undefined) continue;
    for (const f of files) if (!existsSync(pathOf(placed(f)))) out.push(pathOf(f));
  }
  return out;
}

/** The fonts in use, file and the first 12 hex digits of its SHA-256 ("none" for a role without). */
export function describeFonts() {
  const parts = [];
  for (const role of Object.keys(FONT_FILES)) {
    const files = fontsOf(role).map(pathOf).filter((p) => existsSync(p));
    if (!files.length) parts.push(WITHOUT[role]);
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
  if (missing.length) console.error(`kit: ${missing.join(", ")} not found in kit/fonts/files; text uses the renderer's default font, or the system's for a script (they are committed: the checkout is incomplete; "git checkout -- kit/fonts/files" restores them)`);
}

// Only when this file itself is the program: in a bundle (the image's kit-react.mjs) the file
// is the bundle's, and argv[1] names it too.
if (process.argv[1] && basename(fileURLToPath(import.meta.url)) === "fonts.mjs" && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const cmd = process.argv[2];
  if (cmd === "check") requireFonts(process.argv[3] || "this run");
  else if (cmd === "describe") console.log(describeFonts());
  else if (cmd === "get" && FONT_FILES[process.argv[3]]) console.log(fontsOf(process.argv[3]).join(":"));
  else { console.error("usage: fonts.mjs check [what] | describe | get ROLE"); process.exit(2); }
}
