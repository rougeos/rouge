#!/usr/bin/env node
// The cursor review's comparison page (kit/design/cursors.md). Fetches each shortlisted cursor set
// at a pinned version, checks its checksum, reads its Xcursor files, and writes a self-contained
// page with the cursors as PNG sprites beside it. No cursor file is committed: several licences,
// and only one set will be kept.
//
//   node kit/design/cursors/fetch.mjs            # from the project root
//
// Downloads go to build/cursors/ and the page to build/cursors-page/ (both gitignored); `--out DIR`
// writes the page elsewhere. When build/cursors/macos/ holds macOS's own cursors (written by
// macos-cursors.swift on a Mac, see cursors.md), the page shows them as one more row: Apple's
// artwork, for the owner's comparison only. Such a page must not be shared or published openly.
//
// Needs Node 22 or later and a `tar` that reads .tar.xz (macOS's bsdtar, or GNU tar with xz).
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseXcursor, bestSize, encodePng, decodePng } from "./xcursor.mjs";
import { SETS } from "./sets.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../../..");
const args = process.argv.slice(2);
const opt = (name, def) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : def; };
const work = path.resolve(opt("--work", path.join(root, "build/cursors")));
const out = path.resolve(opt("--out", path.join(root, "build/cursors-page")));
const only = opt("--only", null)?.split(",");

// The kinds a set is held to: CSS's cursor values (which are also the Wayland cursor-shape
// protocol's shapes), each with the older X11 names a theme may ship it under, in the order a
// toolkit tries them. A kind found only under an older name counts as present, and is marked.
export const KINDS = [
  ["default", "left_ptr", "arrow", "top_left_arrow"],
  ["context-menu"],
  ["help", "question_arrow", "whats_this", "left_ptr_help"],
  ["pointer", "pointing_hand", "hand2", "hand1", "hand"],
  ["progress", "left_ptr_watch", "half-busy"],
  ["wait", "watch", "clock"],
  ["cell", "plus"],
  ["crosshair", "cross", "tcross"],
  ["text", "xterm", "ibeam"],
  ["vertical-text"],
  ["alias", "dnd-link", "link"],
  ["copy", "dnd-copy"],
  ["move", "dnd-move"],
  ["no-drop", "dnd-no-drop"],
  ["not-allowed", "crossed_circle", "forbidden"],
  ["grab", "openhand"],
  ["grabbing", "closedhand", "dnd-none"],
  ["all-scroll", "fleur", "size_all"],
  ["col-resize", "sb_h_double_arrow", "split_h"],
  ["row-resize", "sb_v_double_arrow", "split_v"],
  ["n-resize", "top_side"],
  ["e-resize", "right_side"],
  ["s-resize", "bottom_side"],
  ["w-resize", "left_side"],
  ["ne-resize", "top_right_corner"],
  ["nw-resize", "top_left_corner"],
  ["se-resize", "bottom_right_corner"],
  ["sw-resize", "bottom_left_corner"],
  ["ew-resize", "h_double_arrow", "size_hor", "sb_h_double_arrow"],
  ["ns-resize", "v_double_arrow", "size_ver", "sb_v_double_arrow"],
  ["nesw-resize", "fd_double_arrow", "size_bdiag"],
  ["nwse-resize", "bd_double_arrow", "size_fdiag"],
  ["zoom-in", "zoom_in"],
  ["zoom-out", "zoom_out"],
  ["dnd-ask"],
  ["all-resize"],
];
// Nominal Xcursor sizes for 1x, 1.5x and 2x of a 24-point cursor, which is the usual default.
const SCALES = [["1x", 24, 1], ["1.5x", 36, 1.5], ["2x", 48, 2]];

function sha256(file) { return createHash("sha256").update(fs.readFileSync(file)).digest("hex"); }

async function download(set) {
  const dl = path.join(work, "dl");
  fs.mkdirSync(dl, { recursive: true });
  const file = path.join(dl, `${set.id}-${path.basename(new URL(set.url).pathname)}`);
  if (!fs.existsSync(file) || sha256(file) !== set.sha256) {
    process.stdout.write(`  fetching ${set.url}\n`);
    const res = await fetch(set.url, { redirect: "follow" });
    if (!res.ok) throw new Error(`${set.url}: HTTP ${res.status}`);
    fs.writeFileSync(file, Buffer.from(await res.arrayBuffer()));
  }
  const got = sha256(file);
  if (got !== set.sha256) throw new Error(`${set.id}: checksum ${got}, expected ${set.sha256} (${set.url})`);
  const dir = path.join(work, "src", set.id);
  if (!fs.existsSync(path.join(dir, ".done"))) {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.mkdirSync(dir, { recursive: true });
    execFileSync("tar", ["-xf", file, "-C", dir, ...(set.members ?? [])], { stdio: "inherit" });
    fs.writeFileSync(path.join(dir, ".done"), set.sha256);
  }
  return path.join(dir, set.cursors ?? "");
}

// The accent of the design tokens (kit/design/theme.css): the light value of --color-accent.
function themeAccent() {
  const css = fs.readFileSync(path.join(here, "..", "theme.css"), "utf8");
  const m = css.match(/--color-accent:\s*light-dark\(\s*(#[0-9a-fA-F]{3,8})/) ?? css.match(/--color-accent:\s*(#[0-9a-fA-F]{3,8})/);
  if (!m) throw new Error("no --color-accent in theme.css");
  return m[1].toLowerCase();
}
const recolor = (accent) => (svg) => svg.replace(/(<linearGradient id="accent"><stop [^>]*stop-color=")[^"]*/, `$1${accent}`);

// The cursor's shadow (D83: a parameter of the cursor, not part of its drawing). On our own
// desktop the renderer draws it under the shape; for pictures (this page, an X11 theme) it is
// baked in here: the shape's alpha, blurred, moved down, at a fraction of black, under the shape.
// `blur` is the blur's radius in points as CSS gives it (the Gaussian's deviation is half of it).
// The shadow takes no part in the hot spot or the box: it may only fall inside the box.
export function withShadow(svg, { dx = 0, dy, blur, alpha }) {
  const root = svg.match(/<svg\b[^>]*>/)[0];
  const filter = `<filter id="cursor-shadow" x="-50%" y="-50%" width="200%" height="200%" color-interpolation-filters="sRGB">`
    + `<feGaussianBlur in="SourceAlpha" stdDeviation="${blur / 2}"/><feOffset dx="${dx}" dy="${dy}"/>`
    + `<feComponentTransfer><feFuncA type="linear" slope="${alpha}"/></feComponentTransfer>`
    + `<feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>`;
  const at = svg.indexOf(root) + root.length, end = svg.lastIndexOf("</svg>");
  return svg.slice(0, at) + `<defs>${filter}</defs><g filter="url(#cursor-shadow)">` + svg.slice(at, end) + "</g></svg>\n";
}

// Reads one set's cursors, in whichever form the set publishes them: per kind, the name it was
// found under and its images at each scale.
async function readSet(set, dir) {
  if (set.format === "scalable") return readScalable(dir, set);
  if (set.format === "capitaine") return readCapitaine(dir, set);
  if (set.format === "xcursorgen") return readXcursorgen(dir, set);
  return readXcursor(dir);
}

// The same picture as a kind already read (a link or a copy): drawn, but not distinctly.
function add(kinds, kind, name, scales, hash) {
  const same = Object.entries(kinds).find(([, k]) => k.hash === hash)?.[0];
  kinds[kind] = { name, older: name !== kind, scales, hash, same };
}
const n3 = (x) => +x.toFixed(3);
const hashOf = (...bufs) => { const h = createHash("sha256"); for (const b of bufs) h.update(b); return h.digest("hex"); };
const find = (kind, older, test) => [kind, ...older].find(test);

// Released Xcursor files.
function readXcursor(cursorsDir) {
  const kinds = {};
  for (const [kind, ...older] of KINDS) {
    const name = find(kind, older, (n) => fs.existsSync(path.join(cursorsDir, n)));
    if (!name) continue;
    const bytes = fs.readFileSync(path.join(cursorsDir, name));
    const images = parseXcursor(bytes);
    const scales = {};
    for (const [label, size] of SCALES) {
      const best = bestSize(images, size);
      if (best) scales[label] = best;
    }
    add(kinds, kind, name, scales, hashOf(bytes));
  }
  return kinds;
}

// SVG rendering, with resvg (pinned in tools/package.json, installed under build/ by npm ci).
let resvg;
async function rasterizer() {
  if (resvg) return resvg;
  const tools = path.join(work, "tools");
  fs.mkdirSync(tools, { recursive: true });
  for (const f of ["package.json", "package-lock.json"]) fs.copyFileSync(path.join(here, "tools", f), path.join(tools, f));
  if (!fs.existsSync(path.join(tools, "node_modules/@resvg/resvg-js"))) {
    console.log("  installing the rasterizer (npm ci) under " + path.relative(root, tools));
    execFileSync("npm", ["ci", "--silent", "--no-audit", "--no-fund"], { cwd: tools, stdio: "inherit" });
  }
  const { createRequire } = await import("node:module");
  resvg = createRequire(path.join(tools, "package.json"))("@resvg/resvg-js");
  return resvg;
}
/** Renders an SVG to a `px`-wide image (its height in proportion) as straight RGBA. */
export async function renderSvg(svg, px) {
  const { Resvg } = await rasterizer();
  const img = new Resvg(svg, { fitTo: { mode: "width", value: px }, font: { loadSystemFonts: false } }).render();
  const rgba = Buffer.from(img.pixels);
  // resvg's pixels are premultiplied; the sprite is straight alpha.
  for (let i = 0; i < rgba.length; i += 4) {
    const a = rgba[i + 3];
    if (a && a < 255) for (let c = 0; c < 3; c++) rgba[i + c] = Math.min(255, Math.round((rgba[i + c] * 255) / a));
  }
  return { w: img.width, h: img.height, rgba };
}

// KDE's SVG cursor format: <dir>/<name>/metadata.json listing SVG files, nominal size, hot spot
// and delay. Each image is rendered at the nominal size times the scale. `set.recolor(svg)` may
// rewrite a source before it is drawn (our own set's accent).
async function readScalable(dir, set) {
  const kinds = {};
  for (const [kind, ...older] of KINDS) {
    const name = find(kind, older, (n) => fs.existsSync(path.join(dir, n, "metadata.json")));
    if (!name) continue;
    const meta = JSON.parse(fs.readFileSync(path.join(dir, name, "metadata.json"), "utf8"));
    const nominals = [...new Set(meta.map((m) => m.nominal_size))];
    const sources = meta.map((m) => {
      // elementary 9.0.0's metadata names its frames progress-01.svg where the files are
      // progress_01.svg: take the file that exists.
      const file = [m.filename, m.filename.replace(/-(\d+\.svg)$/, "_$1")].find((f) => fs.existsSync(path.join(dir, name, f)));
      let svg = fs.readFileSync(path.join(dir, name, file), "utf8");
      if (set.recolor) svg = set.recolor(svg);
      if (set.shadow) svg = withShadow(svg, set.shadow);
      return { ...m, svg };
    }).flatMap((m) => {
      // A source that turns (our spinner, see ours/draw.mjs): the page shows it as frames, made
      // by rotating its moving group about its centre at constant speed.
      if (!m.turn) return [m];
      const re = new RegExp(`<g id="${m.turn.group}" data-centre="([^"]+)">`);
      const c = m.svg.match(re)[1];
      const N = 60, sign = m.turn.direction === "counterclockwise" ? -1 : 1;
      return Array.from({ length: N }, (_, i) => ({ ...m, delay: Math.round(m.turn.period_ms / N),
        svg: m.svg.replace(re, `<g transform="rotate(${n3(sign * 360 * i / N)} ${c})">`) }));
    });
    const scales = {};
    for (const [label, size, s] of SCALES) {
      // The drawing whose nominal size is nearest to 24 (a theme may draw a separate small one).
      const nominal = nominals.reduce((a, b) => (Math.abs(b - 24) < Math.abs(a - 24) ? b : a));
      const frames = [];
      for (const m of sources.filter((x) => x.nominal_size === nominal)) {
        const px = Math.round(size * (m.nominal_size / 24) * (svgWidth(m.svg) / m.nominal_size || 1));
        const img = await renderSvg(m.svg, px);
        const k = size / m.nominal_size;
        frames.push({ ...img, hot: [Math.round(m.hotspot_x * k), Math.round(m.hotspot_y * k)], delay: m.delay ?? 0 });
      }
      scales[label] = { nominal: size, sizes: [], frames };
    }
    add(kinds, kind, name, scales, hashOf(...sources.map((x) => Buffer.from(x.svg))));
  }
  return kinds;
}
// An SVG's own width (its width attribute, else its viewBox), to keep a canvas larger than the
// nominal size.
function svgWidth(svg) {
  const vb = svg.match(/viewBox="\s*[-\d.]+[\s,]+[-\d.]+[\s,]+([\d.]+)/);
  const w = svg.match(/<svg[^>]*\swidth="([\d.]+)(px)?"/);
  return w ? parseFloat(w[1]) : vb ? parseFloat(vb[1]) : 0;
}

// capitaine-cursors' sources: src/svg/<variant>/<name>.svg drawn on a 24 grid, hot spots in
// src/config/static/<name>.spec ("x y") and animated/<name>.spec ("x y frames delay"), frames
// named <name>-NN.svg. Its build.sh renders them with Inkscape at 24 × scale; here resvg does.
async function readCapitaine(root_, set) {
  const svgDir = path.join(root_, set.svgDir), spec = path.join(root_, "src/config");
  const kinds = {};
  for (const [kind, ...older] of KINDS) {
    const name = find(kind, older, (n) => fs.existsSync(path.join(spec, "static", n + ".spec")) || fs.existsSync(path.join(spec, "animated", n + ".spec")));
    if (!name) continue;
    const animated = fs.existsSync(path.join(spec, "animated", name + ".spec"));
    const [hx, hy, n, delay] = fs.readFileSync(path.join(spec, animated ? "animated" : "static", name + ".spec"), "utf8").trim().split(/\s+/).map(Number);
    const files = animated
      ? Array.from({ length: n }, (_, i) => path.join(svgDir, `${name}-${String(i).padStart(2, "0")}.svg`)).filter((f) => fs.existsSync(f))
      : [path.join(svgDir, name + ".svg")];
    if (!files.length || !fs.existsSync(files[0])) continue;
    const svgs = files.map((f) => fs.readFileSync(f, "utf8"));
    const scales = {};
    for (const [label, size] of SCALES) {
      const k = size / 24, frames = [];
      for (const svg of svgs) frames.push({ ...(await renderSvg(svg, size)), hot: [Math.floor(hx * k), Math.floor(hy * k)], delay: animated ? delay : 0 });
      scales[label] = { nominal: size, sizes: [], frames };
    }
    add(kinds, kind, name, scales, hashOf(...svgs.map((x) => Buffer.from(x))));
  }
  return kinds;
}

// Themes built with xcursorgen from SVG (Volantes): src/config/<name>.cursor lists
// "size xhot yhot <svg-name>_<px>.png [delay]"; each PNG is <svg-name>.svg rendered at <px>.
// The size nearest to the one asked for is taken, as libXcursor would.
async function readXcursorgen(root_, set) {
  const cfgDir = path.join(root_, set.configDir), svgDir = path.join(root_, set.svgDir);
  const kinds = {};
  for (const [kind, ...older] of KINDS) {
    const name = find(kind, older, (n) => fs.existsSync(path.join(cfgDir, n + ".cursor")));
    if (!name) continue;
    const lines = fs.readFileSync(path.join(cfgDir, name + ".cursor"), "utf8").trim().split("\n")
      .map((l) => l.trim().split(/\s+/)).filter((l) => l.length >= 4)
      .map(([size, x, y, file, delay]) => ({ size: +size, hot: [+x, +y], file, delay: +(delay ?? 0) }));
    const sizes = [...new Set(lines.map((l) => l.size))].sort((a, b) => a - b);
    const scales = {};
    let hash = "";
    for (const [label, want] of SCALES) {
      const best = sizes.reduce((a, b) => (Math.abs(b - want) < Math.abs(a - want) ? b : a));
      const frames = [];
      for (const l of lines.filter((x) => x.size === best)) {
        const m = l.file.match(/^(.*)_(\d+)\.png$/);
        const svg = fs.readFileSync(path.join(svgDir, m[1] + ".svg"), "utf8");
        hash ||= hashOf(Buffer.from(svg));
        frames.push({ ...(await renderSvg(svg, +m[2])), hot: l.hot, delay: l.delay });
      }
      scales[label] = { nominal: best, sizes, frames };
    }
    add(kinds, kind, name, scales, hash);
  }
  return kinds;
}

// macOS's cursors, read by macos-cursors.swift: one PNG per kind and scale, and index.json.
async function readMac(dir) {
  const index = JSON.parse(fs.readFileSync(path.join(dir, "index.json"), "utf8"));
  const kinds = {};
  for (const c of index.cursors) {
    if (c.kind.endsWith("-frame")) continue;
    const scales = {};
    for (const [label, , s] of SCALES) {
      const f = c.files[label];
      if (!f) continue;
      const png = await decodePng(fs.readFileSync(path.join(dir, f.file)));
      scales[label] = {
        nominal: Math.round(Math.max(...c.pt) * s), sizes: [], substituted: false,
        frames: [{ ...png, hot: [Math.round(c.hot[0] * s), Math.round(c.hot[1] * s)], delay: 0 }],
      };
    }
    kinds[c.kind] = { name: c.kind, older: false, scales };
  }
  return { os: index.os, kinds, missing: index.missing };
}

// Our hand-drawn kinds: <kind>.svg (or <kind>-01.svg, <kind>-02.svg ... for frames) in one
// folder, each with viewBox="0 0 W H" (W and H whole points: 24 x 24 for most, larger for a cursor
// that needs it, such as a pointer with a sign) and the hot spot in points as data-hot="x y" on
// the root (and, for frames, data-delay in ms). They replace the generated drawing of the same
// kind. A box is drawn at W x scale pixels; its size does not change the cursor's scale.
async function readDrawn(set, kinds) {
  const dir = set.drawnDir;
  if (!fs.existsSync(dir)) return;
  const files = fs.readdirSync(dir).filter((f) => f.endsWith(".svg")).sort();
  const byKind = {};
  for (const f of files) {
    const m = f.match(/^(.+?)(?:-(\d+))?\.svg$/);
    if (!KINDS.some(([k]) => k === m[1])) { console.warn(`  drawn: ${f} is not a kind; skipped`); continue; }
    (byKind[m[1]] ??= []).push(f);
  }
  for (const [kind, list] of Object.entries(byKind)) {
    const sources = list.map((f) => {
      let svg = fs.readFileSync(path.join(dir, f), "utf8");
      const root = svg.match(/<svg\b[^>]*>/)?.[0] ?? "";
      const vb = root.match(/viewBox="([^"]*)"/)?.[1]?.trim().split(/[\s,]+/).map(Number);
      if (!vb || vb.length !== 4 || vb[0] || vb[1] || !vb.slice(2).every((v) => Number.isInteger(v) && v >= 24 && v <= 64))
        throw new Error(`${f}: the viewBox must be 0 0 W H, W and H whole points from 24 to 64`);
      const [bw, bh] = vb.slice(2);
      const hot = root.match(/data-hot="([^"]*)"/)?.[1]?.trim().split(/[\s,]+/).map(Number);
      if (!hot || hot.length !== 2 || !(hot[0] >= 0 && hot[0] <= bw && hot[1] >= 0 && hot[1] <= bh)) throw new Error(`${f}: needs data-hot="x y" within the box`);
      const delay = +(root.match(/data-delay="(\d+)"/)?.[1] ?? 0);
      // Render at the box's size whatever width the file states.
      svg = svg.replace(root, root.replace(/\s(width|height)="[^"]*"/g, "").replace("<svg", `<svg width="${bw}" height="${bh}"`));
      if (set.recolor) svg = set.recolor(svg);
      return { svg, hot, delay, bw };
    }).flatMap((src) => {
      // A drawing that turns: <kind>.json beside it gives the turn ({ "turn": { "group",
      // "period_ms", "direction", "easing" } }); the group's centre is its data-centre. The page
      // shows it as 60 frames made by rotating the group at constant speed.
      const meta = path.join(dir, `${kind}.json`);
      const turn = fs.existsSync(meta) && JSON.parse(fs.readFileSync(meta, "utf8")).turn;
      if (!turn) return [src];
      const re = new RegExp(`<g id="${turn.group}" data-centre="([^"]+)">`);
      const c = src.svg.match(re)?.[1];
      if (!c) throw new Error(`${kind}.svg: no group ${turn.group} with a data-centre`);
      const N = 60, sign = turn.direction === "counterclockwise" ? -1 : 1;
      return Array.from({ length: N }, (_, i) => ({ ...src, delay: Math.round(turn.period_ms / N),
        svg: src.svg.replace(re, `<g transform="rotate(${n3(sign * 360 * i / N)} ${c})">`) }));
    });
    const scales = {};
    for (const [label, size] of SCALES) {
      const k = size / 24, frames = [];
      for (const src of sources) {
        const svg = set.shadow ? withShadow(src.svg, set.shadow) : src.svg;
        frames.push({ ...(await renderSvg(svg, Math.round(src.bw * k))), hot: [Math.floor(src.hot[0] * k), Math.floor(src.hot[1] * k)], delay: src.delay });
      }
      scales[label] = { nominal: size, sizes: [], frames };
    }
    delete kinds[kind];
    add(kinds, kind, kind, scales, hashOf(...sources.map((x) => Buffer.from(x.svg))));
    kinds[kind].drawn = true;
  }
  console.log(`  drawn by hand, from ${path.relative(root, dir)}: ${Object.keys(byKind).join(" ") || "none"}`);
}

// Windows's own cursors, for the reference row: the files of the Windows Default scheme
// (C:\Windows\Cursors), supplied locally with --windows DIR; nothing of Microsoft's is fetched
// by this script or kept in the repository. Each kind takes the system cursor that a browser on
// Windows shows for it; the .cur and .ani files hold 32, 48, 64, 96 and 128 px images, and the
// rows take 32, 48 and 64 px, the images Windows uses at 100%, 150% and 200%.
const WINDOWS_KINDS = {
  default: "aero_arrow.cur", help: "aero_helpsel.cur", pointer: "aero_link.cur", progress: "aero_working.ani",
  wait: "aero_busy.ani", "not-allowed": "aero_unavail.cur", "no-drop": "aero_unavail.cur", move: "aero_move.cur",
  "all-resize": "aero_move.cur", "ew-resize": "aero_ew.cur", "e-resize": "aero_ew.cur", "w-resize": "aero_ew.cur",
  "col-resize": "aero_ew.cur", "ns-resize": "aero_ns.cur", "n-resize": "aero_ns.cur", "s-resize": "aero_ns.cur",
  "row-resize": "aero_ns.cur", "nesw-resize": "aero_nesw.cur", "ne-resize": "aero_nesw.cur", "sw-resize": "aero_nesw.cur",
  "nwse-resize": "aero_nwse.cur", "nw-resize": "aero_nwse.cur", "se-resize": "aero_nwse.cur",
};
async function readWindows(dir) {
  const { parseCur, parseAni } = await import("./wincur.mjs");
  const kinds = {};
  for (const [kind, file] of Object.entries(WINDOWS_KINDS)) {
    const buf = fs.readFileSync(path.join(dir, file));
    const steps = file.endsWith(".ani") ? await parseAni(buf) : [{ images: await parseCur(buf), delay: 0 }];
    const scales = {};
    for (const [label, , s] of SCALES) {
      const px = 32 * s;
      const frames = steps.map(({ images, delay }) => {
        const im = images.find((i) => i.w === px);
        if (!im) throw new Error(`${file} has no ${px} px image`);
        return { w: im.w, h: im.h, rgba: im.rgba, hot: im.hot, delay };
      });
      scales[label] = { nominal: px, sizes: [], substituted: false, frames };
    }
    kinds[kind] = { name: file.replace(/\.(cur|ani)$/, ""), older: false, scales };
  }
  return kinds;
}

// One sprite per set and scale: every frame of every kind side by side, with the places in data.
function sprite(kinds, label, file) {
  const frames = [];
  for (const k of Object.values(kinds)) for (const f of k.scales[label]?.frames ?? []) frames.push(f);
  const W = frames.reduce((s, f) => s + f.w, 0) || 1, H = Math.max(1, ...frames.map((f) => f.h));
  const rgba = Buffer.alloc(W * H * 4);
  let x = 0;
  const at = new Map();
  for (const f of frames) {
    for (let y = 0; y < f.h; y++) f.rgba.copy(rgba, (y * W + x) * 4, y * f.w * 4, (y + 1) * f.w * 4);
    at.set(f, x);
    x += f.w;
  }
  fs.writeFileSync(file, encodePng(W, H, rgba));
  return at;
}

async function main() {
  fs.mkdirSync(path.join(out, "img"), { recursive: true });
  const data = { kinds: KINDS.map((k) => k[0]), scales: SCALES.map((s) => s[0]), sets: [] };
  const sources = [];
  for (const set0 of SETS) {
    if (only && !only.includes(set0.id)) continue;
    let set = set0;
    if (set.accent === "theme") {
      // Our drafts: the accent is the theme's, read from the design tokens, put in place of the
      // default in the SVG's one named colour (the gradient `accent`).
      const about = JSON.parse(fs.readFileSync(path.join(here, set.local, "about.json"), "utf8"));
      set = { ...set, note: about.note, accentValue: themeAccent() };
      set.recolor = recolor(set.accentValue);
    }
    if (set.drawn) set = { ...set, drawnDir: path.resolve(opt("--ours-drawn", path.join(here, set.drawn))) };
    console.log(`${set.name} ${set.version}`);
    const kinds = await readSet(set, set.local ? path.join(here, set.local) : await download(set));
    if (set.drawnDir) await readDrawn(set, kinds);
    for (const [kind, to] of Object.entries(set.near ?? {})) if (kinds[to]) kinds[kind] = { ...kinds[to], name: kind, older: false, same: to };
    sources.push(set);
    data.sets.push({ set, kinds });
    // The busy cursors again in other accents, to show the accent is a setting.
    for (const [i, accent] of (set.accentDemos ?? []).entries()) {
      const demo = { ...set, id: `${set.id}-accent${i + 2}`, demo: true, accentValue: accent, recolor: recolor(accent), accentDemos: [] };
      const all = await readSet(demo, path.join(here, set.local));
      if (demo.drawnDir) await readDrawn(demo, all);
      data.sets.push({ set: demo, kinds: Object.fromEntries(Object.entries(all).filter(([k]) => ["copy", "progress", "wait"].includes(k))) });
    }
  }
  const macDir = path.join(work, "macos");
  if (fs.existsSync(path.join(macDir, "index.json")) && !args.includes("--no-macos")) {
    const mac = await readMac(macDir);
    console.log(`macOS's own cursors (${mac.os}), from ${path.relative(root, macDir)}`);
    data.sets.push({ set: { id: "macos", name: "macOS", apple: true, version: mac.os, missingNote: mac.missing }, kinds: mac.kinds });
  }
  const winAt = args.indexOf("--windows");
  if (winAt >= 0) {
    const winDir = path.resolve(args[winAt + 1]);
    console.log(`Windows's own cursors, from ${path.relative(root, winDir)}`);
    data.sets.push({ set: { id: "windows", name: "Windows", vendor: "windows", version: "Windows Default (aero) scheme",
      missingNote: "Windows has no system cursor for the kinds missing here. Text select (I-beam) and precision select (crosshair) are built into the system rather than files in its Cursors folder, so they are not shown." }, kinds: await readWindows(winDir) });
  }
  // Sprites and the page's data.
  const page = { kinds: data.kinds, scales: data.scales, sets: [] };
  for (const { set, kinds } of data.sets) {
    const entry = { ...set, sprites: {}, kinds: {} };
    for (const k of ["sha256", "members", "cursors", "url", "format", "svgDir", "configDir", "local", "recolor", "accent", "accentDemos", "drawn", "drawnDir", "near"]) delete entry[k];
    for (const [label, , s] of SCALES) {
      const file = `img/${set.id}@${label}.png`;
      const at = sprite(kinds, label, path.join(out, file));
      entry.sprites[label] = file;
      for (const [kind, k] of Object.entries(kinds)) {
        const sc = k.scales[label];
        if (!sc) continue;
        entry.kinds[kind] ??= { name: k.name, older: k.older, same: k.same, drawn: k.drawn, sizes: sc.sizes, scales: {} };
        entry.kinds[kind].scales[label] = {
          nominal: sc.nominal, scale: s,
          frames: sc.frames.map((f) => ({ x: at.get(f), w: f.w, h: f.h, hot: f.hot, delay: f.delay })),
        };
      }
    }
    page.sets.push(entry);
  }
  fs.writeFileSync(path.join(out, "data.js"), `// The cursor review page's data.\nwindow.CURSORS = ${JSON.stringify(page)};\n`);
  fs.copyFileSync(path.join(here, "page.html"), path.join(out, "index.html"));
  fs.copyFileSync(path.join(here, "page.js"), path.join(out, "page.js"));
  // Coverage, for the note.
  for (const s of page.sets) {
    const missing = page.kinds.filter((k) => !s.kinds[k]);
    const older = page.kinds.filter((k) => s.kinds[k]?.older).map((k) => `${k}=${s.kinds[k].name}`);
    const anim = page.kinds.filter((k) => (s.kinds[k]?.scales["1x"]?.frames.length ?? 0) > 1).map((k) => `${k}:${s.kinds[k].scales["1x"].frames.length}`);
    const sizes = s.kinds.default?.sizes?.join(" ") ?? "";
    const same = page.kinds.filter((k) => s.kinds[k]?.same).map((k) => `${k}=${s.kinds[k].same}`);
    console.log(`${s.id}: ${page.kinds.length - missing.length}/${page.kinds.length}; missing: ${missing.join(" ") || "none"}; older names: ${older.join(" ") || "none"}; same picture as: ${same.join(" ") || "none"}; animated: ${anim.join(" ") || "none"}; sizes: ${sizes}`);
  }
  console.log(`page: ${path.relative(process.cwd(), path.join(out, "index.html"))}`);
}

main().catch((e) => { console.error(e.message); process.exit(1); });
