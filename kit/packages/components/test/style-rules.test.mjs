// Static rules over the components' styles and the apps' (run by `npm test`).
//
// 1. Continuous corners are a choice (the `corner-continuous` class; a plain `rounded-*` is a
//    circular arc), and every rounded shape of ours makes it: each styled template that sets a
//    radius also sets `corner-continuous`, except true circles listed below.
// 2. No visual change on hover for controls (D63): no `hover:` class and no `group-hover:` in the
//    components or the apps, outside the allow-list below.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { checkUnwrapped } from "@rouge-kit/intl/transform";

const here = new URL(".", import.meta.url).pathname;
const kit = join(here, "../../..");
const components = join(here, "../src");

function files(dir, out = []) {
  for (const n of readdirSync(dir)) {
    if (n === "node_modules" || n === "dist" || n.startsWith(".")) continue;
    const p = join(dir, n);
    if (statSync(p).isDirectory()) files(p, out);
    else if (/\.(tsx|ts|mjs)$/.test(n)) out.push(p);
  }
  return out;
}

/** The styled templates of a file: `const Name = tiwi.kind\`...\`` with their class text. */
function templates(src) {
  const out = [];
  const re = /(?:const|let)\s+(\w+)\s*=\s*tiwi\.\w+`/g;
  let m;
  while ((m = re.exec(src))) {
    let i = re.lastIndex, depth = 0;
    for (; i < src.length; i++) {
      const c = src[i];
      if (c === "$" && src[i + 1] === "{") { depth++; i++; continue; }
      if (c === "}" && depth > 0) { depth--; continue; }
      if (c === "`" && depth === 0) break;
    }
    out.push({ name: m[1], text: src.slice(re.lastIndex, i) });
  }
  return out;
}

// True circles: a round dot or button whose two sides are equal is drawn as a circle, as macOS
// draws its window controls and radio dots.
const CIRCLES = new Set(["RadioCircle", "RadioDot", "Light", "Dim", "ClearDisc"]);

test("every rounded template of ours chooses continuous corners", () => {
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      if (!/\brounded(-(?!none\b)[\w\[\].-]+)?\b/.test(t.text)) continue;
      if (CIRCLES.has(t.name)) continue;
      if (!t.text.includes("corner-continuous")) bad.push(`${relative(kit, f)}: ${t.name}`);
    }
  }
  assert.deepEqual(bad, [], `templates with a radius but no corner-continuous:\n${bad.join("\n")}`);
});

// The one focus treatment (src/focus.ts): every template that styles focus writes exactly one of
// the shared ring strings, and no other focus style except the ones listed here.
const { FOCUS_RING, FIELD_FOCUS_RING, ROW_FOCUS_RING, ROW_MENU_RING } = await import("../src/focus.ts").catch(() => ({}));
const FOCUS_ALLOWED = new Set([
  // The light field (fill-2 at rest) takes the field's surface when focused, under the ring.
  "focus:bg-surface-2",
]);

// The window frame, and the content card of the unified layout.
const HAIRLINE_RINGS = new Set(["Frame", "Content"]);

test("one focus ring for every component", () => {
  assert.ok(FOCUS_RING && FIELD_FOCUS_RING && ROW_FOCUS_RING && ROW_MENU_RING, "src/focus.ts exports FOCUS_RING, FIELD_FOCUS_RING, ROW_FOCUS_RING and ROW_MENU_RING");
  // A shared string counts where it stands as whole classes (FOCUS_RING is inside ROW_FOCUS_RING),
  // on one line or one class a line (the converted files, kit/docs/component-style.md).
  const has = (text, r) => new RegExp(`(?<![\\w:-])${r.replace(/[.*+?^${}()|[\]\\/]/g, "\\$&").replace(/ /g, "\\s+")}(?![\\w-])`).test(text);
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      const focusClasses = (t.text.match(/[\w-]*focus[\w-]*:[^\s"'`]+/g) ?? []).filter((c) => !FOCUS_ALLOWED.has(c));
      // A hairline edge drawn as a ring on a surface that takes no focus (the window frame) is
      // not a focus style.
      const ringClasses = (t.text.match(/(?<![\w:-])ring-[^\s"'`]+/g) ?? []).filter((c) => !(HAIRLINE_RINGS.has(t.name) && /^ring-(\[0\.5px\]|line-\d)$/.test(c)));
      if (!focusClasses.length && !ringClasses.length) continue;
      const one = [FOCUS_RING, FIELD_FOCUS_RING, ROW_FOCUS_RING, ROW_MENU_RING].filter((r) => has(t.text, r));
      const expected = one.length === 1 ? one[0].split(" ") : [];
      const extra = [...focusClasses, ...ringClasses].filter((c) => !expected.includes(c) && !((t.name === "Field" || t.name === "Area") && c === "ring-danger/50") && !((t.name === "Segment" || t.name === "Member" || t.name === "List" || t.name === "Rows" || t.name === "Middle" || t.name === "Opening" || t.name === "Divider") && c === "ring-inset"));
      if (one.length !== 1 || extra.length) bad.push(`${relative(kit, f)}: ${t.name} (${one.length ? "" : "no shared ring; "}${extra.join(" ")})`);
    }
  }
  assert.deepEqual(bad, [], `focus styles other than the shared ring:\n${bad.join("\n")}`);
});

// A refused value has one look (T1900; components.md, "Text input"): the danger border and ring on every
// field we draw, and the reason in the one bubble (fieldReason.tsx). A document's editor is no such field:
// every text is a document, so it takes no `error` and none of its values is refused; it has no border to
// color either, and its `aria-description` says the way out of the text.
test("every field shows a refused value the same way", () => {
  const drawn = files(components).filter((f) => !f.endsWith(".canvas.tsx")).map((f) => ({ name: relative(kit, f), text: readFileSync(f, "utf8") })).filter((f) => /= tiwi\.input`/.test(f.text) && !f.name.endsWith("/documentEditor.tsx"));
  assert.ok(drawn.length >= 3, `only ${drawn.length} fields found: ${drawn.map((f) => f.name)}`);
  const bad = drawn.filter((f) => !/\n    invalid: `\n      border-danger\n      ring-danger\/50\n      caret-danger\n    `,/.test(f.text) || !/<FieldReason /.test(f.text) || !/aria-description=\{error\}/.test(f.text));
  assert.deepEqual(bad.map((f) => f.name), []);
});

// One control scale (src/scale.ts): the controls take their height, radius, text and padding
// from the scale, so no control template has size variants or a height class of its own.
const SCALED = new Set(["ButtonFrame", "IconButtonFrame", "Field", "Area", "SegTrack", "Segment", "CheckRow", "CheckBox", "RadioCircle", "OptionRow", "LabelledRow"]);
// No ring of its own (focus.ts, NO_FOCUS_RING) only on a list, a table or a sidebar whose selection
// shows the focus by itself, and on a menu's rows: anything else that takes the focus keeps its ring.
// And on a dialog's row of buttons, where the focus of one with no default button rests: it presses
// nothing (T2538).
// And a settings row's field, which shows its focus by its caret and selection (T2787).
test("no element turns its focus ring off but the lists, the menus and a document's page", () => {
  const allowed = new Set(["list.tsx", "table.tsx", "sidebar.tsx", "menuList.tsx", "documentEditor.tsx"]);
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      if (/(?<![\w:-])(\w+:)*outline-none(?![\w-])/.test(t.text) && !allowed.has(f.split("/").pop()) && !(f.endsWith("/dialog.tsx") && t.name === "Actions") && !(f.endsWith("/textInput.tsx") && t.name === "RowField")) bad.push(`${relative(kit, f)}: ${t.name}`);
    }
  }
  assert.deepEqual(bad, [], `outline-none outside the lists, the menus and a document's page:\n${bad.join("\n")}`);
});

// The renderer draws a ring of its own, blue and three points wide, around an element that takes
// the focus and says nothing about it: a menu had one after a key press.
test("every element that takes the focus says how it shows it", () => {
  // Its look is the app's, given by `tiwi(Pressable)`.
  const exempt = new Set(["pressable.tsx: Frame"]);
  const seen = [], bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx") || !f.endsWith(".tsx")) continue;
    const src = readFileSync(f, "utf8").replace(/\/\*[\s\S]*?\*\//g, "").replace(/^\s*\/\/.*$/gm, "");
    for (const m of src.matchAll(/\sfocusable(?!=\{false\})(?=[\s/>]|=\{)/g)) {
      const name = [...src.slice(0, m.index).matchAll(/<([A-Z]\w*)(?=\s)/g)].at(-1)?.[1];
      const from = src.search(new RegExp(`const ${name} = tiwi[.(]`));
      const text = from < 0 ? "" : src.slice(from, src.indexOf("`;", from));
      const id = `${f.split("/").pop()}: ${name}`;
      seen.push(id);
      if (!exempt.has(id) && !/(focus|focus-visible):ring-2|outline-none/.test(text)) bad.push(id);
    }
  }
  for (const id of ["menuList.tsx: Surface", "list.tsx: Rows", "table.tsx: Rows"]) assert.ok(seen.includes(id), `${id} is not found taking the focus: ${seen.join(", ")}`);
  assert.deepEqual(bad, [], `elements that take the focus with no ring and no \`outline-none\`:\n${bad.join("\n")}`);
});

test("controls take their metrics from the one control scale", () => {
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      if (!SCALED.has(t.name)) continue;
      if (/\bsize:\s*\{/.test(t.text)) bad.push(`${relative(kit, f)}: ${t.name} has size variants`);
      for (const c of t.text.split(/[\s"'`{}]+/)) {
        if (/^(h|size|min-h|text)-(?!primary|secondary|disabled|on-|danger|white)[\w.\[\]-]+$/.test(c) || /^rounded-(?!full$|box$)/.test(c) || /^px-/.test(c)) bad.push(`${relative(kit, f)}: ${t.name} sets ${c}`);
      }
    }
  }
  assert.deepEqual(bad, [], `control metrics set outside the scale:\n${bad.join("\n")}`);
});

// Hover is allowed only here: the window controls' glyphs appear when the pointer is over the
// group, as on macOS. Nothing else reacts to the pointer (rows neither); menu items will, when
// menus exist. The inline runs entry shows a link's secondary ink under the pointer beside the
// rule's none, as a choice put to the owner (T169), not as a look of the library. The app grid's
// tile shows a fill under the pointer behind the canvas's Pointer knob, off by default, as a
// choice put to the owner (T204; the owner, 2026-12-18: no hover is a principle, not a ban). A tab
// that is not selected shows under the pointer (the owner, 2026-12-31, T2814).
const HOVER_ALLOWED = [/packages\/components\/src\/tabs\.tsx$/, /packages\/components\/src\/Window\.tsx$/, /packages\/components\/src\/inlineText\.canvas\.tsx$/, /apps\/prototypes\/app-grid\/appTile\.tsx$/];

test("no hover change in the components or the apps", () => {
  const bad = [];
  for (const f of [...files(components), ...["apps", "../desktop/apps", "../tools/tasks", "../tools/website-shots"].flatMap((d) => files(join(kit, d)))]) {
    if (HOVER_ALLOWED.some((r) => r.test(f))) continue;
    readFileSync(f, "utf8").split("\n").forEach((line, i) => {
      if (/(^|[\s"'`{:])(group-)?hover:/.test(line) && !/^\s*(\/\/|\*)/.test(line)) bad.push(`${relative(kit, f)}:${i + 1}: ${line.trim()}`);
    });
  }
  assert.deepEqual(bad, [], `hover styles outside the allow-list:\n${bad.join("\n")}`);
});

// ---------------------------------------------------------------- localization (D75)

/** The component sources: everything in src but the canvas entries. */
const componentSources = () => files(components).filter((f) => !/\.canvas\.tsx$/.test(f));

// Physical directions, where the meaning is leading or trailing: start and end instead (D75).
const PHYSICAL = /^-?(ml|mr|pl|pr|left|right|text-left|text-right|rounded-[lr]|rounded-[tb][lr]|border-[lr]|scroll-[mp][lr]|inset-x)(-.+)?$/;
// Where the thing is physical: [file, template, class, why]. None so far. (The window controls'
// top-left corner is physical by design, but it is drawn by order in a row, not by a class.)
const PHYSICAL_ALLOWED = [];

test("start and end, not left and right, in component styling", () => {
  const found = [];
  const check = (f, where, cls) => {
    const bare = cls.split(":").pop();
    if (PHYSICAL.test(bare) && !PHYSICAL_ALLOWED.some(([file, name, c]) => f.endsWith(file) && where === name && c === bare)) found.push(`${relative(kit, f)} ${where}: ${cls}`);
  };
  for (const f of componentSources()) {
    const src = readFileSync(f, "utf8");
    for (const t of templates(src)) for (const cls of t.text.split(/[\s"'`{}:,]+/)) check(f, t.name, cls);
    for (const m of src.matchAll(/className=["`]([^"`]*)["`]/g)) for (const cls of m[1].split(/\s+/)) check(f, "className", cls);
  }
  assert.deepEqual(found, [], `physical directions where start and end are meant:\n${found.join("\n")}`);
});

// Every word a component shows or announces by itself is a message (D75, D95): the build's own
// check for text outside a message, which is an error in the library (unwrappedLevel in
// @rouge-kit/intl/transform), on every source; and defaults given in code, which it cannot see.
test("no fixed user-visible text in the components", () => {
  const found = [];
  for (const f of componentSources()) {
    const src = readFileSync(f, "utf8");
    if (/\.tsx$/.test(f)) for (const d of checkUnwrapped(src, f)) found.push(`${relative(kit, f)}:${d.line}: ${d.level}: ${d.message}`);
    // Defaults given in code: `?? "Word"` or `|| "Word"`.
    const code = src.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:])\/\/.*$/gm, "$1");
    for (const m of code.matchAll(/(\?\?|\|\|)\s*"([A-Z][a-z][^"]*)"/g)) found.push(`${relative(kit, f)}: default "${m[2]}"`);
  }
  assert.deepEqual(found, [], `user-visible text outside a message:\n${found.join("\n")}`);
});
