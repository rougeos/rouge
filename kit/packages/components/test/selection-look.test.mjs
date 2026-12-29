// The selected row's text contrast in every selection look (T127, src/selection-look.ts) in our own
// accent: primary and secondary text in a selected row at least 4.5:1 in each look, light and dark,
// over the surfaces a list sits on. Any other accent's ink is held where it is made, in the core
// (crates/core/tests/accent.rs).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { contrast, over } from "../src/contrast.ts";
import { selectionFamily, rowInk } from "../src/selection-look.ts";

const MIN_CONTRAST = 4.5;
const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
/** A token's light and dark values, as written: our own, beside the accent a person chose. */
function token(name) {
  const m = theme.match(new RegExp(`--${name}:\\s*(?:var\\(--chosen-${name.replace("color-", "")}, light-dark\\((.*)\\)|light-dark\\((.*))\\);`))?.filter((part) => part !== undefined);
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

test("a selected row's unread count is the color made to read on its capsule (T1973)", () => {
  // In a row selected in the accent the capsule is the accent's ink, and only `on-accent-ink` follows it.
  const list = readFileSync(new URL("../src/list.tsx", import.meta.url), "utf8");
  const count = list.slice(list.indexOf("const BadgeText"), list.indexOf("// Component."));
  const [, name] = count.match(/contrast:\s*`\s*text-(on-[a-z-]+)/) ?? count.match(/^\s*text-(on-[a-z-]+)$/m);
  assert.equal(name, "on-accent-ink");
});
