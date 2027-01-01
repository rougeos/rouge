// Verifies that shared design tokens in web/src/styles/app.css match kit/design/theme.css.
// Run from web/: `./yarn check:tokens`
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {fileURLToPath} from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webCssPath = resolve(scriptDir, "../src/styles/app.css");
const kitCssPath = resolve(scriptDir, "../../kit/design/theme.css");

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, "");
}

function extractThemeBlock(css, fileLabel) {
  const clean = stripComments(css);
  const match = clean.match(/@theme\s*\{([\s\S]*?)\}/);
  if (!match) {
    throw new Error(`check-tokens: no @theme block found in ${fileLabel}`);
  }
  const tokens = new Map();
  for (const line of match[1].split("\n")) {
    const trimmed = line.trim();
    if (!trimmed.startsWith("--")) {
      continue;
    }
    const decl = trimmed.match(/^(--[a-z0-9-]+)\s*:\s*([^;]+);/);
    if (!decl) {
      continue;
    }
    // (The desktop's name for the accent a person chose, before our own color: a website has ours.)
    tokens.set(
      decl[1],
      decl[2]
        .replace(/\s+/g, " ")
        .trim()
        .replace(/^var\(--chosen-[a-z-]+, (.*)\)$/, "$1")
    );
  }
  return tokens;
}

// Tokens that must stay bit-for-bit identical to kit/design/theme.css.
const SHARED_TOKENS = [
  // Surfaces
  "--color-surface-1",
  "--color-surface-2",
  "--color-surface-3",
  "--color-chrome",
  "--color-window-content",
  "--color-material",

  // Fills
  "--color-fill-1",
  "--color-fill-2",
  "--color-fill-3",
  "--color-fill-4",
  "--color-fill-5",

  // Material controls
  "--color-material-control",
  "--color-material-control-pressed",
  "--color-material-control-on-pressed",
  "--color-material-segment",

  // Lines
  "--color-line-0",
  "--color-line-1",
  "--color-line-2",
  "--color-line-3",
  "--color-window-rim",

  // Ink
  "--text-color-primary",
  "--text-color-secondary",
  "--text-color-secondary-material",
  "--text-color-disabled",
  "--text-color-primary-solid",
  "--text-color-secondary-solid",

  // Accent, inverse, status, notice, scrim
  "--color-accent",
  "--color-accent-active",
  "--color-on-accent",
  "--color-accent-ink",
  "--color-accent-tint",
  "--color-knob",
  "--color-knob-pressed",
  "--color-focus-ring",
  "--color-selection",
  "--color-inverse",
  "--color-on-inverse",
  "--color-positive",
  "--color-danger",
  "--color-warning",
  "--color-status-violet",
  "--color-notice-fill",
  "--color-notice-line",
  "--color-notice-text",
  "--color-scrim",

  // Syntax
  "--color-syntax-plain",
  "--color-syntax-keyword",
  "--color-syntax-string",
  "--color-syntax-number",
  "--color-syntax-comment",
  "--color-syntax-type",
  "--color-syntax-function",
  "--color-syntax-tag",
  "--color-syntax-attribute",
  "--color-syntax-punctuation",

  // Type scale & weights
  "--font-mono--font-feature-settings",
  "--text-xs",
  "--text-xs--line-height",
  "--text-sm",
  "--text-sm--line-height",
  "--text-base",
  "--text-base--line-height",
  "--text-lg",
  "--text-lg--line-height",
  "--text-xl",
  "--text-xl--line-height",
  "--text-code-xs",
  "--text-code-xs--line-height",
  "--text-code-sm",
  "--text-code-sm--line-height",
  "--font-weight-normal",
  "--font-weight-medium",
  "--font-weight-semibold",

  // Radii & borders
  "--radius",
  "--radius-box",
  "--radius-md",
  "--radius-lg",
  "--radius-xl",
  "--radius-2xl",
  "--radius-3xl",
  "--radius-4xl",
  "--radius-window",
  "--radius-window-card",
  "--border-width-hairline",

  // Shadows
  "--shadow-2xs",
  "--shadow-xs",
  "--shadow-sm",
  "--shadow-md",
  "--shadow-lg",
  "--shadow-xl",
  "--shadow-material-control",
  "--shadow-menu",
  "--shadow-floating",
  "--shadow-dialog",
  "--window-outline",
  "--shadow-window",
  "--shadow-window-inactive",

  // Blur, opacity, layers
  "--blur-md",
  "--opacity-disabled",
  "--z-index-raised",
  "--z-index-chrome",
  "--z-index-overlay",
];

const kitTokens = extractThemeBlock(
  readFileSync(kitCssPath, "utf8"),
  "kit/design/theme.css"
);
const webTokens = extractThemeBlock(
  readFileSync(webCssPath, "utf8"),
  "web/src/styles/app.css"
);

const errors = [];

for (const name of SHARED_TOKENS) {
  const expected = kitTokens.get(name);
  const actual = webTokens.get(name);
  if (expected === undefined) {
    errors.push(`${name}: missing from kit/design/theme.css`);
    continue;
  }
  if (actual === undefined) {
    errors.push(
      `${name}: missing from web/src/styles/app.css (expected: ${expected})`
    );
    continue;
  }
  if (actual !== expected) {
    errors.push(`${name}: mismatch\n  kit: ${expected}\n  web: ${actual}`);
  }
}

const fontSans = webTokens.get("--font-sans") ?? "";
if (!fontSans.includes('"Inter"')) {
  errors.push(
    `--font-sans: expected Inter in web/src/styles/app.css, got: ${fontSans}`
  );
}

const fontMono = webTokens.get("--font-mono") ?? "";
if (!fontMono.includes('"Commit Mono"')) {
  errors.push(
    `--font-mono: expected Commit Mono in web/src/styles/app.css, got: ${fontMono}`
  );
}

if (errors.length > 0) {
  console.error(`check-tokens: ${errors.length} token discrepancy(s) found:\n`);
  for (const error of errors) {
    console.error(`- ${error}`);
  }
  process.exit(1);
}

console.log(
  `check-tokens: ${SHARED_TOKENS.length} shared tokens match kit/design/theme.css`
);
