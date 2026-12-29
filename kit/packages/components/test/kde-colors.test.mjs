// The colors that Qt's and KDE's apps are given (T2534, D223): desktop/portal/src/kde-colors.rs is made
// from the design's tokens, here, and never by hand. The portal and the file of ours both take them
// from it (desktop/portal/src/kde.rs).
// After a change of a token: node packages/components/test/kde-colors.test.mjs --write
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { createResolver } from "../../style/src/resolve.mjs";

const FILE = new URL("../../../../desktop/portal/src/kde-colors.rs", import.meta.url);

/** For each of the parts of a `Look`, the utility that has its token. */
const PARTS = {
  window: "bg-chrome",
  view: "bg-window-content",
  other: "bg-surface-2",
  button: "bg-material-control",
  ink: "text-primary-solid",
  faint: "text-secondary-solid",
  // In light the accent is too pale to read as words; in dark it is not.
  link: ["bg-accent-active", "bg-accent"],
  negative: "bg-danger",
  neutral: "bg-warning",
  positive: "bg-positive",
  accent: "bg-accent",
  on_accent: "bg-on-accent",
  accent_ink: "bg-accent-ink",
};

const bytes = color => [1, 3, 5, 7].map(at => parseInt(color.slice(at, at + 2) || "ff", 16));

async function made() {
  const design = await createResolver();
  const token = (utility, look) => {
    const { style, issues } = design.resolveClasses([utility]);
    assert.deepEqual(issues, [], utility);
    return bytes((style.fill ?? style.color)[look]);
  };
  const block = (name, look) => {
    const under = token(PARTS.window, look);
    const lines = Object.entries(PARTS).map(([part, utility]) => {
      // A see-through color lies on the window's: KDE's files hold opaque ones only.
      const [red, green, blue, alpha] = token(Array.isArray(utility) ? utility[name === "DARK" ? 1 : 0] : utility, look);
      const laid = [red, green, blue].map((byte, at) => Math.round((byte * alpha + under[at] * (255 - alpha)) / 255));
      return `    ${part}: [${laid.join(", ")}],`;
    });
    return [`pub const ${name}: Look = Look {`, ...lines, "};", ""].join("\n");
  };
  return [
    "// Made from kit/design/theme.css by kit/packages/components/test/kde-colors.test.mjs. Not by hand.",
    block("LIGHT", "l"),
    block("DARK", "d"),
  ].join("\n");
}

if (process.argv.includes("--write")) writeFileSync(FILE, await made());
else test("the colors given to Qt's and KDE's apps are the design's", async () => assert.equal(readFileSync(FILE, "utf8"), await made()));
