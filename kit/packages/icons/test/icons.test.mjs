// The generated set agrees with its manifest and its sources.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { svgToPath, translatePath, exportName } from "../scripts/generate.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const manifest = JSON.parse(readFileSync(join(here, "..", "manifest.json"), "utf8"));
const src = readFileSync(join(here, "..", "src", "index.ts"), "utf8");
const exported = new Map([...src.matchAll(/^export const (\w+): (Icon|FilledIcon) = \{ name: "([^"]+)", o: "([^"]*)"(?:, f: "([^"]*)")? \};$/gm)].map((m) => [m[3], { id: m[1], type: m[2], o: m[4], f: m[5] }]));

test("every icon in the manifest is exported, typed by whether it has a filled twin", () => {
  assert.equal(exported.size, Object.keys(manifest.icons).length);
  for (const [name, m] of Object.entries(manifest.icons)) {
    const e = exported.get(name);
    assert.ok(e, name);
    assert.equal(e.id, exportName(name));
    assert.equal(e.type, m.filled ? "FilledIcon" : "Icon", name);
    assert.equal(!!e.f, !!m.filled, name);
  }
});

test("overrides replace Lucide's drawing", () => {
  for (const name of ["plus", "x", "message-circle"]) assert.equal(manifest.icons[name].outline.from, "override", name);
  assert.equal(manifest.icons["message-circle"].filled.from, "override");
  const plus = readFileSync(join(here, "..", "..", "..", "design", "icons", "overrides", "plus.svg"), "utf8");
  assert.equal(exported.get("plus").o, svgToPath(plus, "plus.svg"));
});

test("aliases point at current icons", () => {
  for (const [alias, to] of Object.entries(manifest.aliases)) {
    assert.ok(manifest.icons[to], `${alias} -> ${to}`);
    assert.match(src, new RegExp(`^export \\{ ${exportName(to)} as ${exportName(alias)} \\};$`, "m"));
  }
});

test("SVG elements become path data", () => {
  const svg = (b) => `<svg viewBox="0 0 24 24">${b}</svg>`;
  assert.equal(svgToPath(svg('<line x1="1" y1="2" x2="3" y2="4"/>'), "t"), "M1 2L3 4");
  assert.equal(svgToPath(svg('<polyline points="1 2 3 4 5 6"/>'), "t"), "M1 2L3 4L5 6");
  assert.equal(svgToPath(svg('<circle cx="12" cy="12" r="10"/>'), "t"), "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0");
  assert.equal(svgToPath(svg('<rect x="2" y="3" width="4" height="5"/>'), "t"), "M2 3h4v5h-4Z");
  const tight = (d) => d.replace(/ ([a-zA-Z])/g, "$1");
  assert.equal(tight(svgToPath(svg('<g transform="translate(0 -0.75)"><path d="M1 2l3 4"/></g>'), "t")), "M1 1.25l3 4");
  assert.equal(tight(translatePath("M1 2H5V7A1 1 0 0 1 3 3z", 1, 1)), "M2 3H6V8A1 1 0 0 1 4 4z");
  assert.equal(translatePath("M10 13a5 5 0 0 0 7.54.54l3-3"), "M10 13a5 5 0 0 0 7.54 0.54l3 -3");
  assert.equal(translatePath("a1 1 0 001 1"), "a1 1 0 0 0 1 1");
  // Paths joined into one: a later path's leading "m" must stay absolute.
  assert.equal(svgToPath(svg('<path d="m1 2l1 1"/><path d="m5 6 1 1"/>'), "t"), "M1 2l1 1 M5 6l1 1");
  assert.throws(() => svgToPath(svg('<path transform="scale(2)" d="M0 0"/>'), "t"));
  assert.throws(() => svgToPath('<svg viewBox="0 0 16 16"></svg>', "t"));
});
