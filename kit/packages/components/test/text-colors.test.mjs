// Every color a text or an icon takes is a name of the theme, and no words are in the accent (D250;
// the owner, 2026-12-26: "These colors need to be standard tokens, not just arbitrary values used in
// components.", and "I don't think we should use the accent as text for now."). Run by `npm test`.
//
// 1. A `text-*` class that sets a color says a name of design/theme.css, and the name alone: no
//    `text-white`, no `text-[#828282]`, no `text-primary/60`.
// 2. `text-accent` is for icons and marks. A `tiwi.text` never takes it, whatever it writes; a view
//    that hands it to the icon inside is listed below.
//
// The library's sources and the apps' are read, without the canvas entries, the prototypes and the
// two demos that carry a theme of their own; and without the examples' catalog, whose ids read like
// classes ("text-field") and whose examples are read as files.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { isWritten } from "./component-structure.mjs";

const root = join(new URL(".", import.meta.url).pathname, "../../../..");
const SKIPPED = ["kit/apps/prototypes", "kit/apps/demo", "kit/apps/web-demo", "kit/apps/canvas/examples/catalog.ts"].map((p) => join(root, p));

function files(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const n of readdirSync(dir)) {
    const p = join(dir, n);
    if (n === "node_modules" || n === "dist" || n === "build" || n === "test" || n.startsWith(".") || SKIPPED.includes(p) || isWritten(p)) continue;
    if (statSync(p).isDirectory()) files(p, out);
    else if (/\.tsx?$/.test(n) && !/\.canvas\.tsx$/.test(n)) out.push(p);
  }
  return out;
}

const SOURCES = ["kit/packages/components/src", "kit/packages/canvas/src", "kit/apps", "desktop/apps", "tools/tasks", "tools/website-shots", "apps"].flatMap((d) => files(join(root, d)));

/** The names the theme gives a text: its text colors, then its colors. */
const NAMES = new Set([...readFileSync(join(root, "kit/design/theme.css"), "utf8").matchAll(/^\s*--(?:text-)?color-([a-z0-9-]+):/gm)].map((m) => m[1]));

/** Colors with no name, on purpose: [file, color, why]. */
const UNNAMED = [
  ["components/src/playbackBar.tsx", "white/50", "the times on a dark ground, such as the menu bar's black panel"],
  ["components/src/appIconVeil.tsx", "white", "on the black veil over an app's icon"],
  ["shell-menubar/src/clock.tsx", "white/90", "on the wallpaper, white in light and dark"],
  ["shell-menubar/src/appMenus.tsx", "white/90", "on the bar's black, white in light and dark"],
  ["shell-menubar/src/appMenus.tsx", "white/35", "the same, gray: the app does not answer"],
  ["shell-menubar/src/barItem.tsx", "white/90", "on the bar's black, white in light and dark"],
  ["shell-menubar/src/barItem.tsx", "white/58", "the same, secondary: not connected"],
  ["shell-menubar/src/sessionCover.tsx", "white/90", "on the black cover, white in light and dark"],
  ["shell-menubar/src/recordingSign.tsx", "white/90", "on the sign's orange or gray, on the bar's black"],
  ["shell-menubar/src/sessionWaitingItem.tsx", "white/90", "on the bar's black, white in light and dark"],
  ["shell-menubar/src/appStatusRest.tsx", "white/90", "on the bar's black, white in light and dark"],
  ["shell-menubar/src/topBar.tsx", "white/90", "on the wallpaper, white in light and dark"],
  ["shell-menubar/src/statusItem.tsx", "white/90", "on the bar's black, white in light and dark"],
  ["shell-menubar/src/statusItem.tsx", "white/58", "the same, secondary: not connected"],
  ["shell-menubar/src/overlayContent.tsx", "white", "on the black pill"],
  ["shell-menubar/src/overlayContent.tsx", "white/90", "on the black pill"],
  ["shell-menubar/src/overlayContent.tsx", "black", "a detail cut out of a white shape, on the black pill"],
  ["shell-menubar/src/nowPlayingTitle.tsx", "white/90", "on the black bar and the black panel"],
  ["shell-menubar/src/nowPlayingTitle.tsx", "white/55", "on the black bar and the black panel"],
  ["shell-menubar/src/nowPlayingTitle.tsx", "white/45", "on the black bar"],
  ["shell-menubar/src/nowPlayingSource.tsx", "white/50", "on the black panel"],
  ["shell-controls/src/levelBar.tsx", "black", "on the accent's fill, black in light and dark"],
  ["shell-notices/src/noticeTile.tsx", "white", "on the tile's own color"],
  ["lock/src/somebodyElse.tsx", "white", "on the gold, white in light and dark"],
  ["lock/src/signInPeople.tsx", "white/70", "on the gold, white in light and dark"],
  ["settings/src/areaTile.tsx", "white", "on the tile's own color, white in light and dark"],
  ["components/src/environmentIcon.tsx", "white", "on the tile's own color, white in light and dark"],
  ["app-store/src/discover.tsx", "white", "on the featured app's picture, white in light and dark"],
  ["onboarding/src/setupAppearance.tsx", "white", "the check on a wallpaper's dark disc, white in light and dark"],
  ["shell-painter/src/cursorPiece.tsx", "white", "the pointer's drawing"],
  ["shell-painter/src/cursorPiece.tsx", "black", "the pointer's drawing"],
  ["shell-painter/src/cursorPiece.tsx", "[#828282]", "the pointer's drawing"],
  ["shell-painter/src/cursorPiece.tsx", "[#ff453a]", "the pointer's drawing"],
  ["shell-painter/src/spinnerPhase.tsx", "[#828282]", "the pointer's drawing"],
  ["components/src/pageColumn.tsx", "black/55", "on the paper of a PDF's page, white in light and dark"],
  ["shell-painter/src/spinnerPhase.tsx", "white", "the ring over a stuck window, on its dimming"],
  ["components/src/windowControl.tsx", "black/55", "the sign in a window's light, on the light's color"],
  ["components/src/table.tsx", "accent-ink/70", "a row that is not there now, selected: the accent's ink follows the accent, and no name is paler (T772)"],
  ["components/src/iconGrid.tsx", "accent-ink/70", "an item that is not there now, selected: as the table's row (T3248)"],
];

/** Views that hand the accent to the icon in them: [file, template]. Their words have a color of
 *  their own. */
const ACCENT_MARKS = [
  ["components/src/iconGrid.tsx", "IconBox"],
  ["components/src/list.tsx", "IconCell"],
  ["components/src/spinner.tsx", "Box"],
  ["components/src/table.tsx", "CellIcon"],
  ["tasks/src/choice.tsx", "OptionMark"],
  ["tasks/src/details.tsx", "StatusLine"],
  ["tasks/src/taskList.tsx", "MarkCell"],
];

const listed = (list, f, what) => list.some(([file, x]) => f.endsWith(`/${file}`) && x === what);

/** The color a class sets, without its variants, or null: a size, an alignment, a wrap set none. */
function colorOf(cls) {
  const bare = cls.split(":").pop().replace(/^!|!$/g, "");
  if (!bare.startsWith("text-")) return null;
  const v = bare.slice(5);
  if (/^(xs|sm|base|lg|[2-9]?xl|code-xs|code-sm)$/.test(v)) return null;
  if (/^(start|end|center|left|right|justify|wrap|nowrap|balance|pretty|clip|ellipsis)$/.test(v)) return null;
  if (/^(inherit|current|transparent)$/.test(v)) return null;
  if (/^\[-?[\d.]+(px|em|rem|pt|%)\]$/.test(v)) return null;
  return v;
}

/** A source with its comments gone, so that a class named in one is not read. */
const code = (src) => src.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:])\/\/.*$/gm, "$1");

/** The styled templates of a source: their name, what they style and their class text. */
function templates(src) {
  const out = [];
  for (const m of src.matchAll(/(?:const|let)\s+(\w+)\s*=\s*tiwi(?:\.(\w+)|\([^)]*\))\s*`/g)) {
    const start = m.index + m[0].length;
    let i = start, depth = 0;
    for (; i < src.length; i++) {
      const c = src[i];
      if (c === "{") depth++;
      else if (c === "}") depth--;
      else if (c === "`" && depth === 0) break;
    }
    out.push({ name: m[1], kind: m[2] ?? "component", text: src.slice(start, i) });
  }
  return out;
}

const classes = (text) => text.split(/[\s"'`{},\\]+/).filter((c) => c.includes("text-"));

/** What rule 1 refuses in a source. */
function unnamed(src) {
  return classes(code(src)).flatMap((c) => { const v = colorOf(c); return v !== null && !NAMES.has(v) ? [v] : []; });
}

/** What takes the accent in a source and is not an icon: templates, and elements given it as a
 *  `className`. */
function inAccent(src) {
  const text = code(src);
  return [
    ...templates(text).filter((t) => t.kind !== "icon" && classes(t.text).some((c) => colorOf(c) === "accent")),
    ...[...text.matchAll(/<(\w+)\b[^<>]*?className="([^"]*)"/g)].filter((m) => m[1] !== "Icon" && classes(m[2]).some((c) => colorOf(c) === "accent")).map((m) => ({ name: `<${m[1]}>`, kind: "text", text: m[2] })),
  ];
}

test("every text color is a name of the theme", () => {
  assert.ok(NAMES.has("primary") && NAMES.has("secondary") && NAMES.has("disabled"), "the theme's text colors were not read");
  assert.ok(SOURCES.length > 100, `only ${SOURCES.length} sources read`);
  const bad = SOURCES.flatMap((f) => unnamed(readFileSync(f, "utf8")).filter((v) => !listed(UNNAMED, f, v)).map((v) => `${relative(root, f)}: text-${v}`));
  assert.deepEqual(bad, [], `text colors with no name in design/theme.css (tokens.md, "Text", says which to use):\n${bad.join("\n")}`);
});

test("no words are in the accent", () => {
  const bad = SOURCES.flatMap((f) => inAccent(readFileSync(f, "utf8")).filter((t) => t.kind === "text" || !listed(ACCENT_MARKS, f, t.name)).map((t) => `${relative(root, f)}: ${t.name}`));
  assert.deepEqual(bad, [], `the accent on words (primary, or secondary beside it), or on a view that is not listed as a mark:\n${bad.join("\n")}`);
});

test("the lists name what is there", () => {
  const all = SOURCES.map((f) => [f, readFileSync(f, "utf8")]);
  const stale = [
    ...UNNAMED.filter(([file, v]) => !all.some(([f, src]) => f.endsWith(`/${file}`) && unnamed(src).includes(v))),
    ...ACCENT_MARKS.filter(([file, name]) => !all.some(([f, src]) => f.endsWith(`/${file}`) && inAccent(src).some((t) => t.name === name))),
  ];
  assert.deepEqual(stale, [], `listed, and no longer in the sources: ${stale.map(([f, x]) => `${f} ${x}`).join(", ")}`);
});

test("the rules refuse what they are for", () => {
  const t = (kind, text) => `const A = tiwi.${kind}\`\n${text}\n\`;`;
  for (const c of ["text-tertiary", "text-placeholder", "placeholder:text-white", "text-white/90", "text-[#828282]", "text-primary/60", "inactive:text-neutral-500", "text-[rgb(0,0,0)]"]) assert.equal(unnamed(t("text", c)).length, 1, c);
  for (const c of ["text-secondary", "text-xs", "text-[11px]", "text-end", "active:text-primary", "text-on-accent", "text-syntax-tag", "// text-white"]) assert.deepEqual(unnamed(t("text", c)), [], c);
  assert.equal(inAccent(t("text", "  text-accent")).length, 1);
  assert.equal(inAccent(t("text", "  text-xs\n  ${{\n    on: `inactive:text-accent`,\n  }}")).length, 1);
  assert.equal(inAccent("const A = tiwi(Row)`\n  text-accent\n`;").length, 1);
  assert.equal(inAccent('<Text className="text-accent">See All</Text>').length, 1);
  assert.deepEqual(inAccent('<Icon icon={star} isFilled className="text-accent" />'), []);
  assert.deepEqual(inAccent(t("icon", "  text-accent")), []);
  assert.deepEqual(inAccent(t("text", "  text-accent-ink")), []);
});
