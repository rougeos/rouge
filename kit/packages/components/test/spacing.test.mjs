// The spaces of the library and of kit's apps (T454; docs/spacing.md): a padding, a margin or a gap
// is a step of the set or a name of the theme. What is off the set is listed in NOT_MOVED, which
// only shrinks. Not read: the prototypes (kit/apps/prototypes), designs in their own rounds, and canvas
// entries and examples, whose stages hold pictures apart.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const here = new URL(".", import.meta.url).pathname;
const kit = join(here, "../../..");

/** The set, in points. */
const STEPS = [0, 2, 4, 6, 8, 10, 12, 16, 20, 24, 32];

// Tailwind's spacing unit is 4 pt: p-1.5 is 6 pt.
const CLASS = /(?<![\w$.-])(?:[\w-]+:)*-?(?:p[xytbrlse]?|m[xytbrlse]?|gap(?:-[xy])?|space-[xy])-(\[[^\]\s"'`]*\]|\d+(?:\.\d+)?|px)(?![\w.\[-])/g;
// A literal in a style object: `pt: 6`. `p`, `m` and `px` alone are left out: they name other things.
const STYLE = /(?<![\w.$])(?:p[tblr]|m[tblr]|gap)\s*:\s*-?(\d+(?:\.\d+)?)(?![\w.])/g;

/** The spaces off the set that a source writes, each as it is written. */
function offSet(source) {
  const code = source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[\s;{}(,])\/\/.*$/gm, "$1");
  const found = [];
  for (const [written, value] of code.matchAll(CLASS)) {
    const points = value.startsWith("[") ? Number(/^\[(\d+(?:\.\d+)?)px\]$/.exec(value)?.[1]) : value === "px" ? 1 : Number(value) * 4;
    if (!STEPS.includes(points)) found.push(written.split(":").pop());
  }
  for (const [written, value] of code.matchAll(STYLE)) {
    if (!STEPS.includes(Number(value))) found.push(written.replace(/\s+/g, " "));
  }
  return found;
}

// File, then what it writes off the set and how often. Each group says when it moves, or why it stays.
const NOT_MOVED = {
  // List, table and sidebar (T454, family 4). The cell editor's -5 follows a cell's padding.
  "packages/components/src/list.tsx": { "py-[3px]": 1 },
  // The mark round a page's thumbnail, as Quick Look's round drew it (T102).
  "packages/components/src/pageThumbnails.tsx": { "p-[3px]": 1 },
  "packages/components/src/sidebar.tsx": { "px-0.75": 1, "ms-0.75": 1 },
  "packages/components/src/table.tsx": { "ps-[18px]": 1 },
  "packages/components/src/cellField.tsx": { "-mx-[5px]": 1 },
  "../tools/tasks/src/taskList.tsx": { "py-[3px]": 1 },
  // Kit's own apps: after the library.
  "../desktop/apps/shell-controls/src/levelBar.tsx": { "ps-3.5": 1, "pe-4.5": 1 },
  "../desktop/apps/shell-menubar/src/nowPlayingPanel.tsx": { "pt-3.5": 1, "ps-3.5": 1 },
  "../desktop/apps/shell-menubar/src/overlayContent.tsx": { "ps-3.5": 1, "pe-4.5": 1 },
  "../desktop/apps/shell-notices/src/noticeCard.tsx": { "ps-[42px]": 2 },
  "../tools/tasks/src/markdown.tsx": { "ps-10": 1, "ps-15": 1, "ps-20": 1 },
  "../tools/tasks/src/reportSection.tsx": { "pt-px": 1 },
  // Off the set on purpose, and staying.
  // The window controls on the corner's diagonal; a title a point lower.
  // Quick Look's header is a window's, with its control on the same diagonal (T650).
  "packages/components/src/quickLookContent.tsx": { "ps-[13px]": 1 },
  "packages/components/src/quickLookThumbnails.tsx": { "p-[3px]": 1 },
  "packages/components/src/windowFrame.tsx": { "ps-[13px]": 1, "pe-[13px]": 1, "pt-px": 1 },
  // A ruler a point wider than what it measures, so that places which fit exactly are counted.
  // Places on a whole screen, and not spaces between things.
  "packages/lock-look/src/lockClock.tsx": { "py-[155px]": 1, "-my-[155px]": 1, "py-[116px]": 1, "-my-[116px]": 1 },
  "../desktop/apps/shell-launcher/src/launcherPlate.tsx": { "px-[72px]": 1, "py-[96px]": 1 },
  // 12 pt under the menu bar's 28, in a surface that is the whole screen.
  // Both: the corner under the menu bar where a notice stands.
  "../desktop/apps/shell-questions/src/diskQuestion.tsx": { "pt-10": 1 },
  "../desktop/apps/shell-questions/src/questions.tsx": { "pt-10": 1 },
  // The page of an error that no app caught, clear of the window controls.
  "packages/react/src/uncaught.ts": { "pt: 48": 1 },
};

function files(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (["node_modules", "dist", "build", "test", "prototypes", "entries", "examples"].includes(name) || name.startsWith(".")) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) files(path, out);
    else if (/\.(tsx|ts|mjs)$/.test(name) && !/\.canvas\.tsx$/.test(name)) out.push(path);
  }
  return out;
}

test("a space off the set is found, and one on it is not", () => {
  assert.deepEqual(offSet("const A = tiwi.view`\n  p-3.5\n  dark:gap-7\n  -mx-[5px]\n  my-px\n  size-3.5\n`;\n// py-14\nconst s = { pt: 7, pb: 6, width: 7 };"), ["p-3.5", "gap-7", "-mx-[5px]", "my-px", "pt: 7"]);
  assert.deepEqual(offSet("<A className=\"px-1.5 gap-controls mx-row-inset m-auto py-[6px] inset-s-2\" />"), []);
});

test("every padding, margin and gap is a step of the set or a name", () => {
  const found = {};
  for (const path of [...files(join(kit, "packages")), ...["apps", "../desktop/apps", "../tools/tasks", "../tools/website-shots"].flatMap((d) => files(join(kit, d)))]) {
    for (const written of offSet(readFileSync(path, "utf8"))) {
      const file = relative(kit, path);
      found[file] ??= {};
      found[file][written] = (found[file][written] ?? 0) + 1;
    }
  }
  const wrong = [];
  for (const file of new Set([...Object.keys(found), ...Object.keys(NOT_MOVED)])) {
    for (const written of new Set([...Object.keys(found[file] ?? {}), ...Object.keys(NOT_MOVED[file] ?? {})])) {
      const is = found[file]?.[written] ?? 0;
      const listed = NOT_MOVED[file]?.[written] ?? 0;
      if (is > listed) wrong.push(`${file}: ${written} is not one of the library's spaces: take a recipe of kit/docs/spacing.md`);
      if (is < listed) wrong.push(`${file}: ${written} is listed ${listed} times in NOT_MOVED and written ${is}: lower the list`);
    }
  }
  assert.deepEqual(wrong, [], wrong.join("\n"));
});
