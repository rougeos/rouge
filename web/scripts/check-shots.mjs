// Verifies that every screenshot declared in web/src/shots/manifest.ts exists under
// web/public/shots/ with non-zero bytes, matching pixel dimensions, light/dark pairs,
// English fallback coverage, and zero orphaned files.
// Run from web/: `./yarn check:shots`
import {existsSync, readdirSync, readFileSync, statSync} from "node:fs";
import {dirname, join, relative, resolve, sep} from "node:path";
import {fileURLToPath} from "node:url";
import {readImageDimensions} from "./image-dimensions.mjs";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webDir = resolve(scriptDir, "..");
const publicDir = join(webDir, "public");
const shotsDir = join(publicDir, "shots");
const manifestPath = join(webDir, "src", "shots", "manifest.ts");

const MANIFEST_START = "/* @shots-manifest-start */";
const MANIFEST_END = "/* @shots-manifest-end */";

function listFiles(dir) {
  if (!existsSync(dir)) {
    return [];
  }
  const files = [];
  const walk = current => {
    for (const entry of readdirSync(current, {withFileTypes: true})) {
      if (entry.name.startsWith(".")) {
        continue;
      }
      const full = join(current, entry.name);
      if (entry.isDirectory()) {
        walk(full);
      } else if (entry.isFile()) {
        files.push(full);
      }
    }
  };
  walk(dir);
  return files.sort((a, b) => a.localeCompare(b));
}

const errors = [];

if (!existsSync(manifestPath)) {
  console.error(
    "check-shots: missing web/src/shots/manifest.ts (run `./yarn shots:generate`)"
  );
  process.exit(1);
}

const manifestSource = readFileSync(manifestPath, "utf8");
const startIdx = manifestSource.indexOf(MANIFEST_START);
const endIdx = manifestSource.indexOf(MANIFEST_END);
if (startIdx < 0 || endIdx < 0 || endIdx <= startIdx) {
  console.error(
    "check-shots: web/src/shots/manifest.ts is missing @shots-manifest markers"
  );
  process.exit(1);
}

const shots = JSON.parse(
  manifestSource.slice(startIdx + MANIFEST_START.length, endIdx).trim()
);
const shotIds = Object.keys(shots);

if (shotIds.length === 0) {
  errors.push("manifest declares zero shots");
}

const referencedFiles = new Set();
const localesSeen = new Set();
let assetCount = 0;

for (const id of shotIds) {
  const entry = shots[id];
  if (entry.id !== id) {
    errors.push(`${id}: entry.id "${entry.id}" does not match key "${id}"`);
  }
  if (!Array.isArray(entry.locales) || !entry.locales.includes("en")) {
    errors.push(`${id}: missing required fallback locale "en" in locales`);
  }
  if (!entry.assets || !entry.assets.en) {
    errors.push(`${id}: missing required fallback locale "en" in assets`);
  }
  const expectedPixelW = Math.round(entry.width * entry.scale);
  const expectedPixelH = Math.round(entry.height * entry.scale);
  if (
    entry.pixelWidth !== expectedPixelW ||
    entry.pixelHeight !== expectedPixelH
  ) {
    errors.push(
      `${id}: logical ${entry.width}x${entry.height} @${entry.scale}x does not match pixelWidth/pixelHeight ${entry.pixelWidth}x${entry.pixelHeight}`
    );
  }

  for (const locale of entry.locales ?? []) {
    localesSeen.add(locale);
    const pair = entry.assets?.[locale];
    if (!pair) {
      errors.push(`${id}/${locale}: listed in locales but missing from assets`);
      continue;
    }
    for (const mode of ["light", "dark"]) {
      const urlPath = pair[mode];
      const expectedPrefix = `/shots/${locale}/`;
      if (typeof urlPath !== "string" || !urlPath.startsWith(expectedPrefix)) {
        errors.push(
          `${id}/${locale}.${mode}: path "${urlPath}" must start with "${expectedPrefix}"`
        );
        continue;
      }
      const diskPath = join(publicDir, urlPath.slice(1));
      referencedFiles.add(diskPath);
      if (!existsSync(diskPath)) {
        errors.push(
          `${id}/${locale}.${mode}: missing file ${relative(webDir, diskPath)}`
        );
        continue;
      }
      const st = statSync(diskPath);
      if (st.size <= 0) {
        errors.push(
          `${id}/${locale}.${mode}: file is empty (${relative(webDir, diskPath)})`
        );
        continue;
      }
      try {
        const dims = readImageDimensions(diskPath);
        if (
          dims.width !== entry.pixelWidth ||
          dims.height !== entry.pixelHeight
        ) {
          errors.push(
            `${id}/${locale}.${mode}: image is ${dims.width}x${dims.height}px, manifest expects ${entry.pixelWidth}x${entry.pixelHeight}px`
          );
        }
      } catch (err) {
        errors.push(`${id}/${locale}.${mode}: ${err.message}`);
      }
      assetCount++;
    }
  }
}

for (const diskFile of listFiles(shotsDir)) {
  if (!referencedFiles.has(diskFile)) {
    const rel = relative(webDir, diskFile).split(sep).join("/");
    errors.push(`orphaned shot file not declared in manifest: ${rel}`);
  }
}

if (errors.length > 0) {
  console.error(`check-shots: ${errors.length} issue(s) found:\n`);
  for (const error of errors) {
    console.error(`- ${error}`);
  }
  process.exit(1);
}

const localeList = [...localesSeen]
  .sort((a, b) => a.localeCompare(b))
  .join(", ");
console.log(
  `check-shots: ${shotIds.length} shot(s) (${assetCount} verified asset(s) across ${localeList})`
);
