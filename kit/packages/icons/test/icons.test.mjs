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
  for (const name of ["plus", "x", "message-circle", "share"]) assert.equal(manifest.icons[name].outline.from, "override", name);
  for (const name of ["message-circle", "share"]) assert.equal(manifest.icons[name].filled.from, "override", name);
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

// The ink box of path data on the grid: every segment sampled (lines, quadratic and cubic curves,
// arcs), so curve extremes count. An outline's ink is its path grown by half of Lucide's 2 unit
// stroke on every side (round caps and joins).
function inkBox(d, stroke = 0) {
  const tok = d.match(/[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?/g);
  let i = 0, cmd = "", x = 0, y = 0, sx = 0, sy = 0;
  const b = [Infinity, Infinity, -Infinity, -Infinity];
  const add = (px, py) => { b[0] = Math.min(b[0], px); b[1] = Math.min(b[1], py); b[2] = Math.max(b[2], px); b[3] = Math.max(b[3], py); };
  const n = () => +tok[i++];
  const N = 64;
  while (i < tok.length) {
    if (/[a-zA-Z]/.test(tok[i])) cmd = tok[i++];
    const up = cmd.toUpperCase(), rel = cmd !== up, ox = rel ? x : 0, oy = rel ? y : 0;
    if (up === "Z") { x = sx; y = sy; continue; }
    if (up === "M") { x = ox + n(); y = oy + n(); sx = x; sy = y; add(x, y); cmd = rel ? "l" : "L"; continue; }
    if (up === "L") { x = ox + n(); y = oy + n(); }
    else if (up === "H") x = ox + n();
    else if (up === "V") y = oy + n();
    else if (up === "Q" || up === "C") {
      const p = [[x, y]];
      for (let k = 0; k < (up === "Q" ? 2 : 3); k++) p.push([ox + n(), oy + n()]);
      for (let s = 1; s <= N; s++) {
        let q = p.map((v) => [...v]);
        const t = s / N;
        while (q.length > 1) q = q.slice(1).map((v, k) => [q[k][0] + (v[0] - q[k][0]) * t, q[k][1] + (v[1] - q[k][1]) * t]);
        add(q[0][0], q[0][1]);
      }
      [x, y] = p[p.length - 1];
    } else if (up === "A") {
      // Endpoint to centre form (SVG 1.1, F.6.5), with no rotation (every arc here has none).
      let rx = Math.abs(n()), ry = Math.abs(n()); n(); const fa = n(), fs = n(); const x2 = ox + n(), y2 = oy + n();
      const dx = (x - x2) / 2, dy = (y - y2) / 2;
      const l = dx * dx / (rx * rx) + dy * dy / (ry * ry);
      if (l > 1) { rx *= Math.sqrt(l); ry *= Math.sqrt(l); }
      const num = rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx;
      const co = (fa === fs ? -1 : 1) * Math.sqrt(Math.max(0, num / (rx * rx * dy * dy + ry * ry * dx * dx)));
      const cx = co * rx * dy / ry + (x + x2) / 2, cy = -co * ry * dx / rx + (y + y2) / 2;
      const a1 = Math.atan2((dy - (-co * ry * dx / rx)) / ry, (dx - co * rx * dy / ry) / rx);
      let da = Math.atan2((-dy - (-co * ry * dx / rx)) / ry, (-dx - co * rx * dy / ry) / rx) - a1;
      if (fs && da < 0) da += 2 * Math.PI;
      if (!fs && da > 0) da -= 2 * Math.PI;
      for (let s = 1; s <= N; s++) add(cx + rx * Math.cos(a1 + da * s / N), cy + ry * Math.sin(a1 + da * s / N));
      x = x2; y = y2;
    } else throw new Error(`inkBox: no ${cmd}`);
    add(x, y);
  }
  return [b[0] - stroke / 2, b[1] - stroke / 2, b[2] + stroke / 2, b[3] + stroke / 2];
}

test("the ink box measure", () => {
  const near = (a, e) => a.forEach((v, k) => assert.ok(Math.abs(v - e[k]) < 0.01, `${a} against ${e}`));
  near(inkBox("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0"), [2, 2, 22, 22]);
  near(inkBox("M4 4Q12 -4 20 4"), [4, 0, 20, 4]);
  near(inkBox("M3 3h18v18h-18Z", 2), [2, 2, 22, 22]);
});

// Our share (T132) stands on the folder's lines: its top and bottom equal the folder's within half
// a unit, outline and filled, and its filled twin covers exactly the outline's footprint.
test("share is level with the folder, and its twin matches its outline", () => {
  const icon = (n) => exported.get(n);
  const folder = inkBox(icon("folder").o, 2), folderF = inkBox(icon("folder").f);
  const share = inkBox(icon("share").o, 2), shareF = inkBox(icon("share").f);
  for (const [what, box, ref] of [["outline", share, folder], ["filled", shareF, folderF]]) {
    assert.ok(Math.abs(box[1] - ref[1]) <= 0.5, `share ${what} top ${box[1]}, folder ${ref[1]}`);
    assert.ok(Math.abs(box[3] - ref[3]) <= 0.5, `share ${what} bottom ${box[3]}, folder ${ref[3]}`);
  }
  share.forEach((v, k) => assert.ok(Math.abs(v - shareF[k]) <= 0.05, `share filled ${shareF} against outline ${share}`));
});
