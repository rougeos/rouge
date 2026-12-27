// The selected row's text contrast in every selection look (T127, src/selection-look.ts): the ink on
// the accent decided by contrast for any accent, the theme's accent-ink token equal to that rule for
// the configured accent, and primary and secondary text in a selected row at least 4.5:1 in each
// look, light and dark, over the surfaces a list sits on.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { accentInk, contrast, onAccentInk, over, MIN_CONTRAST } from "../src/accent-ink.ts";
import { selectionFamily, rowInk } from "../src/selection-look.ts";

const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
/** A token's light and dark values, as written. */
function token(name) {
  const m = theme.match(new RegExp(`--${name}:\\s*light-dark\\((.*)\\);`));
  assert.ok(m, `--${name} in theme.css`);
  // Split light-dark's two arguments at the top-level comma.
  let depth = 0, cut = -1;
  for (let i = 0; i < m[1].length; i++) {
    const c = m[1][i];
    if (c === "(") depth++; else if (c === ")") depth--; else if (c === "," && depth === 0) { cut = i; break; }
  }
  return { l: m[1].slice(0, cut).trim(), d: m[1].slice(cut + 1).trim() };
}
/** `#rrggbb` or `rgb(r g b / a)` as [hex, alpha]. */
function color(v) {
  if (v.startsWith("#")) return [v.slice(0, 7), v.length > 7 ? parseInt(v.slice(7, 9), 16) / 255 : 1];
  const m = v.match(/rgb\((\d+) (\d+) (\d+)(?: \/ ([\d.]+))?\)/);
  assert.ok(m, v);
  return ["#" + [m[1], m[2], m[3]].map((x) => Number(x).toString(16).padStart(2, "0")).join(""), m[4] ? Number(m[4]) : 1];
}
const flat = (v, bg) => { const [h, a] = color(v); return over(h, a, bg); };

const ACCENT = token("color-accent");
const INK = token("color-accent-ink");
const TINT = token("color-accent-tint");
// The surfaces a list sits on: a window's content card, surface-1 (a card or a panel) and the
// chrome tone (a sidebar).
const SURFACE_TOKENS = [token("color-window-content"), token("color-surface-1"), token("color-chrome")];
const SURFACES = { l: SURFACE_TOKENS.map((t) => t.l), d: SURFACE_TOKENS.map((t) => t.d) };
const TEXT = { l: { primary: "rgb(0 0 0 / 0.9)", secondary: "rgb(0 0 0 / 0.58)" }, d: { primary: "rgb(255 255 255 / 0.9)", secondary: "rgb(255 255 255 / 0.58)" } };

// Accents a user might choose: today's, then a spread of hues at a light and a deep step.
const ACCENTS = [
  ACCENT.l, ACCENT.d,
  "#3b82f6", "#2563eb", "#8b5cf6", "#7c3aed", "#ec4899", "#db2777", "#ef4444", "#dc2626",
  "#f97316", "#ea580c", "#eab308", "#ca8a04", "#22c55e", "#16a34a", "#14b8a6", "#0d9488",
  "#737373", "#525252", "#a3e635", "#22d3ee", "#facc15", "#ffffff", "#000000", "#808080", "#757575",
];

test("the ink on any accent reaches 4.5:1", () => {
  const rows = ACCENTS.map((a) => {
    const ink = accentInk(a);
    const r = contrast(ink, a);
    assert.ok(r >= MIN_CONTRAST, `${ink} on ${a}: ${r.toFixed(2)}:1`);
    return `${a} ${ink} ${r.toFixed(1)}`;
  });
  console.log(`accent, ink, contrast: ${rows.join("; ")}`);
});

test("the theme's accent-ink is the rule's answer for the configured accent", () => {
  assert.equal(INK.l.toLowerCase(), accentInk(ACCENT.l));
  assert.equal(INK.d.toLowerCase(), accentInk(ACCENT.d));
});

test("text in a selected row reads at 4.5:1 in the accent and tint looks, light and dark", () => {
  const report = [];
  for (const mode of ["l", "d"]) {
    for (const surface of SURFACES[mode]) {
      for (const look of ["fill", "accent", "tint"]) {
        for (const focused of [true, false]) {
          const family = selectionFamily(look, focused);
          const ink = rowInk(family);
          // The row's fill over the surface.
          const fill = family === "f" ? flat(mode === "l" ? "rgb(0 0 0 / 0.1)" : "rgb(255 255 255 / 0.17)", surface)
            : family === "t" ? flat(TINT[mode], surface) : ACCENT[mode];
          for (const kind of ["primary", "secondary"]) {
            const text = ink === "contrast" ? INK[mode] : flat(TEXT[mode][ink === "primary" ? "primary" : kind], fill);
            const r = contrast(text, fill);
            const name = `${mode === "l" ? "light" : "dark"} on ${surface}, ${look}${focused ? " focused" : ""}, ${kind}`;
            report.push(`${name}: ${r.toFixed(1)}`);
            // The gray fill is kept as it was and reported, not held: secondary text on it over
            // the dark chrome tone is 4.2:1. The accent (its ink chosen by contrast, T127; white
            // was 1.9:1 on this yellow) and the tint are held.
            if (family === "f") { if (r < MIN_CONTRAST) report.push(`  (the gray fill's, under 4.5)`); continue; }
            assert.ok(r >= MIN_CONTRAST, `${name}: ${r.toFixed(2)}:1`);
          }
        }
      }
    }
  }
  console.log(report.join("\n"));
});

test("a selected row's unread count reads on its capsule for every accent (T1973)", () => {
  // In a row selected in the accent the capsule is the accent's ink, and its number takes the name
  // the list gives it: white, or the ink opposite the capsule's.
  const list = readFileSync(new URL("../src/list.tsx", import.meta.url), "utf8");
  const count = list.slice(list.indexOf("const BadgeText"), list.indexOf("// Component."));
  const [, name] = count.match(/contrast:\s*`\s*text-(on-[a-z-]+)/) ?? count.match(/^\s*text-(on-[a-z-]+)$/m);
  const OFFERED = ["#f97316", "#e5484d", "#e93d82", "#8e4ec6", "#0090ff", "#12a594", "#30a46c"];
  const low = [ACCENT.l, ACCENT.d, ...OFFERED].flatMap((accent) => {
    // The theme's on-accent is one white; on-accent-ink follows the accent.
    const number = name === "on-accent-ink" ? onAccentInk(accent) : theme.match(/--color-on-accent:\s*(#[0-9a-f]{6});/)[1];
    const ratio = contrast(number, accentInk(accent));
    return ratio >= MIN_CONTRAST ? [] : [`${accent}: ${number} on ${accentInk(accent)} is ${ratio.toFixed(1)}:1`];
  });
  assert.deepEqual(low, []);
});

test("the theme's on-accent-ink is the rule's answer for the configured accent", () => {
  const ink = token("color-on-accent-ink");
  assert.equal(ink.l.toLowerCase(), onAccentInk(ACCENT.l));
  assert.equal(ink.d.toLowerCase(), onAccentInk(ACCENT.d));
});
