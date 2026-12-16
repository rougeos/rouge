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
// the two shared ring strings, and no other focus style except the ones listed here.
const { FOCUS_RING, FIELD_FOCUS_RING } = await import("../src/focus.ts").catch(() => ({}));
const FOCUS_ALLOWED = new Set([
  // The light field (fill-2 at rest) takes the field's surface when focused, under the ring.
  "focus:bg-surface-2",
]);

const HAIRLINE_RINGS = new Set(["Frame"]);

test("one focus ring for every component", () => {
  assert.ok(FOCUS_RING && FIELD_FOCUS_RING, "src/focus.ts exports FOCUS_RING and FIELD_FOCUS_RING");
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      const focusClasses = (t.text.match(/[\w-]*focus[\w-]*:[^\s"'`]+/g) ?? []).filter((c) => !FOCUS_ALLOWED.has(c));
      // A hairline edge drawn as a ring on a surface that takes no focus (the window frame) is
      // not a focus style.
      const ringClasses = (t.text.match(/(?<![\w:-])ring-[^\s"'`]+/g) ?? []).filter((c) => !(HAIRLINE_RINGS.has(t.name) && /^ring-(\[0\.5px\]|line-\d)$/.test(c)));
      if (!focusClasses.length && !ringClasses.length) continue;
      const one = [FOCUS_RING, FIELD_FOCUS_RING].filter((r) => t.text.includes(r));
      const expected = one.length === 1 ? one[0].split(" ") : [];
      const extra = [...focusClasses, ...ringClasses].filter((c) => !expected.includes(c) && !(t.name === "Field" && c === "ring-danger/50") && !(t.name === "Segment" && c === "ring-inset"));
      if (one.length !== 1 || extra.length) bad.push(`${relative(kit, f)}: ${t.name} (${one.length ? "" : "no shared ring; "}${extra.join(" ")})`);
    }
  }
  assert.deepEqual(bad, [], `focus styles other than the shared ring:\n${bad.join("\n")}`);
});

// One control scale (src/scale.ts): the controls take their height, radius, text and padding
// from the scale, so no control template has size variants or a height class of its own.
const SCALED = new Set(["ButtonFrame", "IconButtonFrame", "Field", "Area", "SegTrack", "Segment", "CheckRow", "CheckBox", "RadioCircle"]);
test("controls take their metrics from the one control scale", () => {
  const bad = [];
  for (const f of files(components)) {
    if (f.endsWith(".canvas.tsx")) continue;
    for (const t of templates(readFileSync(f, "utf8"))) {
      if (!SCALED.has(t.name)) continue;
      if (/\bsize:\s*\{/.test(t.text)) bad.push(`${relative(kit, f)}: ${t.name} has size variants`);
      for (const c of t.text.split(/[\s"'`{}]+/)) {
        if (/^(h|size|min-h|text)-(?!primary|secondary|tertiary|on-|danger|white)[\w.\[\]-]+$/.test(c) || /^rounded-(?!full$|box$)/.test(c) || /^px-/.test(c)) bad.push(`${relative(kit, f)}: ${t.name} sets ${c}`);
      }
    }
  }
  assert.deepEqual(bad, [], `control metrics set outside the scale:\n${bad.join("\n")}`);
});

// Hover is allowed only here: the window controls' glyphs appear when the pointer is over the
// group, as on macOS; and a row in a list highlights under the pointer (selection tracking, which
// the owner allowed for rows in menus and lists): `hover:bg-*` on a template named `...Row`.
const HOVER_ALLOWED = [/packages\/components\/src\/Window\.tsx$/];
// Known and reported, to be ruled on: the lists entry reveals a row's Delete button on hover.
const HOVER_KNOWN = [/^const Delete = tiwi\.view`.*group-hover:scale-100/];
const ROW_HOVER = /^\s*const \w+Row = tiwi\.view`[^`]*`;\s*$/;

test("no hover change in the components or the apps", () => {
  const bad = [];
  for (const f of [...files(components), ...files(join(kit, "apps"))]) {
    if (HOVER_ALLOWED.some((r) => r.test(f))) continue;
    readFileSync(f, "utf8").split("\n").forEach((line, i) => {
      if (f.endsWith("lists.canvas.tsx") && HOVER_KNOWN.some((r) => r.test(line.trim()))) return;
      if (ROW_HOVER.test(line) && !/group-hover:/.test(line) && (line.match(/hover:[^\s`]+/g) ?? []).every((c) => /^hover:bg-/.test(c))) return;
      if (/(^|[\s"'`{:])(group-)?hover:/.test(line) && !/^\s*(\/\/|\*)/.test(line)) bad.push(`${relative(kit, f)}:${i + 1}: ${line.trim()}`);
    });
  }
  assert.deepEqual(bad, [], `hover styles outside the allow-list:\n${bad.join("\n")}`);
});
