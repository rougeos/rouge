// Regenerates all marketing app/OS screenshots from the real native components and apps
// in `tools/website-shots/` and syncs optimized light/dark assets + manifest into `web/`.
//
// Usage (from web/):
//   ./yarn shots:generate
//   ./yarn shots:generate --locale en --scale 2 [--only PATTERN] [--format webp|png]
import {execFileSync} from "node:child_process";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webDir = resolve(scriptDir, "..");
const repoRoot = resolve(webDir, "..");

function parseArgs(argv) {
  let locale = "en";
  let scale = "2";
  let only = "";
  let format = "auto";
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--locale") {
      locale = argv[++i] ?? "en";
    } else if (arg === "--scale") {
      scale = argv[++i] ?? "2";
    } else if (arg === "--only") {
      only = argv[++i] ?? "";
    } else if (arg === "--format") {
      format = argv[++i] ?? "auto";
    } else {
      throw new Error(`generate-shots: unknown argument: ${arg}`);
    }
  }
  return {locale, scale, only, format};
}

const {locale, scale, only, format} = parseArgs(process.argv.slice(2));
const stageDir = join(repoRoot, "build", "website-shots", locale);
const entriesDir = join(repoRoot, "tools", "website-shots");
const env = {...process.env, KIT_CANVAS_LOCALE: locale};

if (process.platform === "darwin") {
  const snapshotMac = join(
    repoRoot,
    "kit",
    "apps",
    "canvas",
    "dev",
    "snapshot-mac"
  );
  const args = [entriesDir, "--out", stageDir, "--scale", scale];
  if (only) {
    args.push("--only", only);
  }
  console.log(
    `generate-shots: capturing ${locale} @${scale}x via kit/apps/canvas/dev/snapshot-mac`
  );
  execFileSync(snapshotMac, args, {cwd: repoRoot, env, stdio: "inherit"});
} else {
  const cli = join(repoRoot, "kit", "packages", "canvas", "node", "cli.mjs");
  const args = [
    cli,
    "snapshot",
    entriesDir,
    "--out",
    stageDir,
    "--scale",
    scale,
  ];
  if (only) {
    args.push("--only", only);
  }
  console.log(
    `generate-shots: capturing ${locale} @${scale}x via kit-canvas snapshot`
  );
  execFileSync(process.execPath, args, {
    cwd: join(repoRoot, "kit"),
    env,
    stdio: "inherit",
  });
}

const syncScript = join(scriptDir, "sync-shots.mjs");
const syncArgs = [
  syncScript,
  "--from",
  stageDir,
  "--locale",
  locale,
  "--format",
  format,
];
execFileSync(process.execPath, syncArgs, {cwd: webDir, env, stdio: "inherit"});
