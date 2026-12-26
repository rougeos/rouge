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
const exported = new Map([...src.matchAll(/^export const (\w+): (Icon|FilledIcon) = \{ name: "([^"]+)", o: "([^"]*)"(?:, f: "([^"]*)")?(?:, faint: "([^"]*)")? \};$/gm)].map((m) => [m[3], { id: m[1], type: m[2], o: m[4], f: m[5], faint: m[6] }]));

test("every icon in the manifest is exported, typed by whether it has a filled drawing", () => {
  assert.equal(exported.size, Object.keys(manifest.icons).length);
  for (const [name, m] of Object.entries(manifest.icons)) {
    const e = exported.get(name);
    assert.ok(e, name);
    assert.equal(e.id, exportName(name));
    assert.equal(e.type, m.filled ? "FilledIcon" : "Icon", name);
    assert.equal(e.f !== undefined, !!m.filled, name);
    assert.equal(e.o !== "", !!m.outline, name);
  }
});

test("overrides replace Lucide's drawing", () => {
  for (const name of ["plus", "x", "message-circle", "share", "folder", "folder-plus"]) assert.equal(manifest.icons[name].outline.from, "override", name);
  for (const name of ["message-circle", "share", "folder", "folder-plus"]) assert.equal(manifest.icons[name].filled.from, "override", name);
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
  // An element with an opacity is the faint layer, read apart from the rest.
  const two = svg('<path d="M1 2h3"/><path opacity="0.3" d="M5 6h7"/>');
  assert.equal(svgToPath(two, "t"), "M1 2h3");
  assert.equal(svgToPath(two, "t", true), "M5 6h7");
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

// Our share (T132, T139, T179) follows the owner's rule for a box with something rising out of it
// (2026-12-18: "The box can be a little taller, it's okay if the arrow ends a little higher than
// the folder. It's the when the main box shape is off that it looks bad."): the box is held to the
// folder's lines, the arrow is not. Measured on the outline, in ink (the path grown by 1, half of
// Lucide's 2 unit stroke): the box (the outline's last subpath, the one with the rounded corners)
// has its bottom on the folder's bottom within half a unit, and its top no higher than the folder
// body's top (ink 5: the body's top line is at y 6, under the tab) and at most 3 units below it.
// The arrow is only held inside the grid (ink at 0 or below it). The filled twin's bottom is on
// the filled folder's bottom within half a unit, and the twin covers the outline's footprint (its
// ink box equals the outline's within 0.05 on every side).
test("share's box is on the folder's lines, and its twin matches its outline", () => {
  const icon = (n) => exported.get(n);
  const folderO = icon("folder").o;
  // The folder's body top is the horizontal line at y 6 after the corner at (22, 8) (the folder is
  // ours since T179, after the reference app's taller folder: its bottom at 21).
  assert.ok(folderO.startsWith("M20 21a2 2 0 0 0 2 -2V8a2 2 0 0 0 -2 -2h-7.9"), "the folder's drawing changed: check FOLDER_BODY_TOP");
  const FOLDER_BODY_TOP = 5;
  const folder = inkBox(folderO, 2), folderF = inkBox(icon("folder").f);
  const o = icon("share").o, subs = o.split(/(?=M)/).map((d) => d.trim());
  const boxD = subs[subs.length - 1];
  assert.match(boxD, /a2 2/, "the share's last subpath is its box");
  const box = inkBox(boxD, 2), share = inkBox(o, 2), shareF = inkBox(icon("share").f);
  assert.ok(Math.abs(box[3] - folder[3]) <= 0.5, `share box bottom ${box[3]}, folder ${folder[3]}`);
  assert.ok(box[1] >= FOLDER_BODY_TOP - 0.01 && box[1] <= FOLDER_BODY_TOP + 3, `share box top ${box[1]}, folder body top ${FOLDER_BODY_TOP}`);
  assert.ok(share[1] >= 0, `share's arrow leaves the grid: ${share[1]}`);
  assert.ok(Math.abs(shareF[3] - folderF[3]) <= 0.5, `share filled bottom ${shareF[3]}, folder ${folderF[3]}`);
  share.forEach((v, k) => assert.ok(Math.abs(v - shareF[k]) <= 0.05, `share filled ${shareF} against outline ${share}`));
});

// The folder (T179), after the reference app's taller folder: Lucide's folder with its body one
// unit taller. Its ink runs from 2 to 22 (center lines 3 to 21), as wide as Lucide's (1 to 23),
// and its filled twin covers the outline's footprint.
// The new folder (folder-plus) takes the same taller body, so that it stands on the folder's and
// the share's bottom line in a toolbar; its plus is centered in the taller body (13.5).
test("the folder and the new folder are one unit taller than Lucide's, and their twins match them", () => {
  for (const name of ["folder", "folder-plus"]) {
    const o = inkBox(exported.get(name).o, 2), f = inkBox(exported.get(name).f);
    [1, 2, 23, 22].forEach((v, k) => assert.ok(Math.abs(o[k] - v) <= 0.01, `${name} outline ink ${o}`));
    o.forEach((v, k) => assert.ok(Math.abs(v - f[k]) <= 0.05, `${name} filled ${f} against outline ${o}`));
  }
  const plus = exported.get("folder-plus").o, body = exported.get("folder").o;
  assert.ok(plus.endsWith(body), "folder-plus is drawn on the folder's body");
  const cross = inkBox(plus.slice(0, plus.length - body.length).trim(), 2);
  assert.ok(Math.abs((cross[1] + cross[3]) / 2 - 13.5) <= 0.01 && Math.abs((cross[0] + cross[2]) / 2 - 12) <= 0.01, `folder-plus plus ink ${cross}`);
});

// Our Wi-Fi (T676): the drawing the owner approved in the menu bar's round (T430: "Ok that's good.
// Ship it."), and its levels, the same three parts with fewer of them lit. Held here so that a
// change of its construction (kit/design/icons/solid/wifi.mjs) is a change on purpose.
test("the Wi-Fi's levels are the approved drawing with fewer bars lit", () => {
  const WEDGE = "M11.291 19.875L9.667 17.796A0.9 0.9 0 0 1 9.822 16.532A3.538 3.538 0 0 1 14.178 16.532A0.9 0.9 0 0 1 14.333 17.796L12.709 19.875A0.9 0.9 0 0 1 11.291 19.875Z";
  const INNER = "M5.228 12.114A11 11 0 0 1 18.772 12.114A1.8 1.8 0 0 1 16.556 14.951A7.4 7.4 0 0 0 7.444 14.951A1.8 1.8 0 0 1 5.228 12.114Z";
  const OUTER = "M1.534 7.386A17 17 0 0 1 22.466 7.386A1.8 1.8 0 0 1 20.25 10.223A13.4 13.4 0 0 0 3.75 10.223A1.8 1.8 0 0 1 1.534 7.386Z";
  const drawn = (name) => [exported.get(name).o, exported.get(name).f, exported.get(name).faint];
  assert.deepEqual(drawn("wifi"), ["", WEDGE + INNER + OUTER, undefined]);
  assert.deepEqual(drawn("wifi-high"), ["", WEDGE + INNER, OUTER]);
  assert.deepEqual(drawn("wifi-low"), ["", WEDGE, INNER + OUTER]);
  assert.deepEqual(drawn("wifi-zero"), ["", "", WEDGE + INNER + OUTER]);
  // Its ink is centered on the grid, and on the filled speaker's middle (12.0) from top to bottom.
  const [x0, y0, x1, y1] = inkBox(exported.get("wifi").f);
  assert.ok(Math.abs((x0 + x1) / 2 - 12) <= 0.01 && Math.abs((y0 + y1) / 2 - 12) <= 0.01, `${[x0, y0, x1, y1]}`);
  // Off keeps inside the fan's and the slash's ink (from 2 2 to 22 22, 2 wide).
  const off = inkBox(exported.get("wifi-off").f);
  [Math.min(x0, 1), 1, Math.max(x1, 23), 23].forEach((v, k) => assert.ok(k < 2 ? off[k] >= v - 0.01 : off[k] <= v + 0.01, `wifi-off ${off}`));
  assert.equal(drawn("wifi-off")[2], undefined);
});

test("the faint parts are shown in the SVG files as strong as the renderer draws them", () => {
  const kit = join(here, "..", "..", "..");
  const strength = readFileSync(join(kit, "crates", "backend-rune", "src", "icons.rs"), "utf8").match(/^const FAINT: f32 = ([\d.]+);$/m)[1];
  for (const [name, m] of Object.entries(manifest.icons)) {
    if (!exported.get(name).faint) continue;
    const opacities = [...readFileSync(join(kit, m.filled.file), "utf8").matchAll(/ opacity="([^"]*)"/g)].map((x) => x[1]);
    assert.ok(opacities.length && opacities.every((x) => x === strength), `${name}: ${opacities}, the renderer's ${strength}`);
  }
});

const AT_82 = "M3 5.125H17.5A2.875 2.875 0 0 1 20.375 8V16A2.875 2.875 0 0 1 17.5 18.875H3A2.875 2.875 0 0 1 0.125 16V8A2.875 2.875 0 0 1 3 5.125ZM3 6.875A1.125 1.125 0 0 0 1.875 8V16A1.125 1.125 0 0 0 3 17.125H17.5A1.125 1.125 0 0 0 18.625 16V8A1.125 1.125 0 0 0 17.5 6.875ZM22.5 9.125H22.5A0.875 0.875 0 0 1 23.375 10V14A0.875 0.875 0 0 1 22.5 14.875H22.5A0.875 0.875 0 0 1 21.625 14V10A0.875 0.875 0 0 1 22.5 9.125ZM3.625 8.125H14.31A0.5 0.5 0 0 1 14.81 8.625V15.375A0.5 0.5 0 0 1 14.31 15.875H3.625A0.5 0.5 0 0 1 3.125 15.375V8.625A0.5 0.5 0 0 1 3.625 8.125Z";

test("the battery is drawn to its level", async () => {
  const { batteryLevel } = await import("../src/batteryLevel.ts");
  // The menu bar's at 82%, as it was drawn before the set had it (T430).
  const at82 = batteryLevel(82, false);
  assert.equal(at82.o, "");
  assert.equal(at82.f, AT_82);
  // The bar is the last part: its right edge moves with the level, and only that.
  const right = (level) => { const f = batteryLevel(level, false).f; return Number(f.slice(f.lastIndexOf("M")).match(/H([\d.]+)A/)[1]); };
  const levels = [1, 10, 50, 99, 100].map(right);
  assert.deepEqual(levels, [...levels].sort((a, b) => a - b));
  assert.equal(batteryLevel(0, false).f.match(/M/g).length, 3, "no bar at zero");
  assert.equal(batteryLevel(1, false).f.match(/M/g).length, 4, "a bar at 1%");
  assert.equal(batteryLevel(140, false).f, batteryLevel(100, false).f);
  assert.equal(batteryLevel(-5, false).f, batteryLevel(0, false).f);
  // Charging adds the bolt and changes nothing else.
  assert.ok(batteryLevel(46, true).f.startsWith(batteryLevel(46, false).f));
  assert.notEqual(batteryLevel(46, true).f, batteryLevel(46, false).f);
  assert.notEqual(batteryLevel(82, false, 2).f, at82.f, "the stroke is the caller's");
});

test("the speaker follows the volume", async () => {
  const { volumeLevel } = await import("../src/volumeLevel.ts");
  const names = (levels, isMuted) => levels.map((l) => volumeLevel(l, isMuted).name);
  assert.deepEqual(names([0, 0.03, 1 / 16, 6 / 16, 7 / 16, 1], false), ["volume-x", "volume-x", "volume-1", "volume-1", "volume-2", "volume-2"]);
  assert.deepEqual(names([0, 0.5, 1], true), ["volume-x", "volume-x", "volume-x"]);
});
