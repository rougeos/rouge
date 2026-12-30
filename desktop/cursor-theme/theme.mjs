#!/usr/bin/env node
// Our cursor set as an Xcursor theme (T106, D218): real bitmaps of the vector cursors, for the
// programs that send a cursor as pixels instead of naming it (X11 programs, older toolkits). The
// compositor recognizes these pictures by their exact pixels and draws the vector cursor in their
// place (desktop/compositor/docs/cursors.md); where it does not, the picture is still ours.
//
//   node desktop/cursor-theme/theme.mjs            renders the theme into desktop/cursor-theme/rouge
//   node desktop/cursor-theme/theme.mjs --check    fails when the theme no longer matches its sources
//
// Rendering needs resvg (pinned in kit/design/cursors/tools/package.json, installed under build/cursors/tools by
// yarn install) and runs on Linux, in a build machine, never on the owner's Mac. The files it writes
// are committed: the image installs them as they are, so it does not depend on a rasterizer's
// rounding, and the compositor reads what the image installs.
//
// The check renders nothing, so it cannot flake on a rasterizer: it hashes the sources (the
// set's SVGs and this file) against the manifest the render wrote, and reads the committed files
// back against the manifest (their hashes, sizes, hot spots, frames and the names that point at
// them). A drawing changed without the theme being rendered again fails it: "the set changed and
// the theme was not regenerated". It uses Node's own modules only.
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../..");
const SET = path.join(root, "kit", "design", "cursors", "ours");
const OUT = here;
const THEME = path.join(OUT, "rouge");
const MANIFEST = path.join(OUT, "manifest.json");
const rel = (p) => path.relative(root, p).split(path.sep).join("/");

// The nominal sizes: a 24-point cursor at 1x, 1.5x, 2x and 3x. A toolkit asks for the size times
// its scale and takes the nearest; the picture of a drawing is its box in points times size / 24.
const SIZES = [24, 36, 48, 72];
// A busy cursor's turn, in frames of the theme. The compositor draws its own spinner, from its own
// clock at the display's rate, over a recognized frame; these frames are what is seen where it
// does not (recognition switched off).
const FRAMES = 16;

// The names a theme answers to, for each of our cursors: the CSS names (cursor-shape's), the
// older X11 names toolkits try, and the CSS names without a drawing of their own, which show the
// near one of ours as the compositor does (desktop/compositor/docs/cursors.md, "Names and the
// set"). Each name other than the cursor's own is a link to its file.
const NAMES = {
  // dnd-move is what a toolkit shows while it drags something that will move: the plain arrow,
  // as on macOS.
  "default": ["left_ptr", "arrow", "top_left_arrow", "dnd-move"],
  "cell": ["plus"],
  "vertical-text": [],
  "move": ["fleur", "size_all", "all-scroll", "all-resize"],
  "zoom-in": ["zoom_in"],
  "zoom-out": ["zoom_out"],
  "dnd-ask": [],
  "context-menu": [],
  "help": ["question_arrow", "whats_this", "left_ptr_help"],
  "pointer": ["pointing_hand", "hand2", "hand1", "hand"],
  "progress": ["left_ptr_watch", "half-busy"],
  "wait": ["watch", "clock"],
  "crosshair": ["cross", "tcross"],
  "text": ["xterm", "ibeam"],
  "alias": ["dnd-link", "link"],
  "copy": ["dnd-copy"],
  "not-allowed": ["crossed_circle", "forbidden", "no-drop", "dnd-no-drop"],
  "grab": ["openhand"],
  "grabbing": ["closedhand", "dnd-none"],
  "ew-resize": ["h_double_arrow", "size_hor", "sb_h_double_arrow", "col-resize", "split_h",
    "e-resize", "right_side", "w-resize", "left_side"],
  "ns-resize": ["v_double_arrow", "size_ver", "sb_v_double_arrow", "row-resize", "split_v",
    "n-resize", "top_side", "s-resize", "bottom_side"],
  "nesw-resize": ["fd_double_arrow", "size_bdiag", "ne-resize", "top_right_corner", "sw-resize",
    "bottom_left_corner"],
  "nwse-resize": ["bd_double_arrow", "size_fdiag", "nw-resize", "top_left_corner", "se-resize",
    "bottom_right_corner"],
};

const sha256 = (buf) => createHash("sha256").update(buf).digest("hex");

/** Every cursor of the set: its box and hot spot in points, its turning group if it has one,
 *  its SVG, and the source files that made it (path → hash). */
function sources() {
  const all = {};
  const drawn = path.join(SET, "drawn");
  for (const file of fs.readdirSync(drawn).filter((n) => n.endsWith(".svg")).sort()) {
    const name = file.slice(0, -4);
    const svg = fs.readFileSync(path.join(drawn, file), "utf8");
    const files = { [rel(path.join(drawn, file))]: sha256(svg) };
    const hot = (svg.match(/data-hot="([^"]*)"/)?.[1] ?? "").split(/\s+/).map(Number);
    if (hot.length !== 2 || !hot.every(Number.isFinite)) throw new Error(`drawn/${file}: no data-hot`);
    let turn;
    const side = path.join(drawn, `${name}.json`);
    if (fs.existsSync(side)) {
      const text = fs.readFileSync(side, "utf8");
      files[rel(side)] = sha256(text);
      turn = JSON.parse(text).turn;
    }
    all[name] = { svg, hot, turn, files };
  }
  const gen = path.join(SET, "generated");
  for (const name of fs.readdirSync(gen).sort()) {
    const meta = path.join(gen, name, "metadata.json");
    if (!fs.existsSync(meta)) continue;
    const text = fs.readFileSync(meta, "utf8");
    const [m] = JSON.parse(text);
    const svg = fs.readFileSync(path.join(gen, name, m.filename), "utf8");
    all[name] = {
      svg, hot: [m.hotspot_x, m.hotspot_y], turn: m.turn,
      files: { [rel(meta)]: sha256(text), [rel(path.join(gen, name, m.filename))]: sha256(svg) },
    };
  }
  for (const [name, c] of Object.entries(all)) {
    const w = Number(c.svg.match(/<svg[^>]*\swidth="([^"]+)"/)?.[1]);
    const h = Number(c.svg.match(/<svg[^>]*\sheight="([^"]+)"/)?.[1]);
    if (!(w > 0 && h > 0)) throw new Error(`${name}: no width or height`);
    c.box = [w, h];
    if (c.turn && !new RegExp(`<g id="${c.turn.group}" data-centre="`).test(c.svg)) throw new Error(`${name}: no group ${c.turn.group} with a data-centre`);
  }
  const names = Object.keys(all).sort(), known = Object.keys(NAMES).sort();
  if (names.join() !== known.join()) throw new Error(`the set's cursors (${names.join(", ")}) are not the ones this tool names (${known.join(", ")}): add the new one to NAMES`);
  return all;
}

/** The hot spot of a picture `s` times its points, in whole pixels inside the picture. */
const hotAt = (c, s, w, h) => [Math.min(w - 1, Math.round(c.hot[0] * s)), Math.min(h - 1, Math.round(c.hot[1] * s))];

/** A busy cursor's frame `i`: its turning group rotated a turn times i / FRAMES, clockwise. */
function frameSvg(c, i) {
  if (!c.turn) return c.svg;
  const deg = (360 * i) / FRAMES * (c.turn.direction === "counterclockwise" ? -1 : 1);
  return c.svg.replace(new RegExp(`<g id="${c.turn.group}" data-centre="([^"]+)"`), (m, centre) => {
    const [x, y] = centre.split(/\s+/);
    return `${m} transform="rotate(${+deg.toFixed(6)} ${x} ${y})"`;
  });
}

// ------------------------------------------------------------------ Xcursor files

const XCUR_IMAGE = 0xfffd0002;

/** An Xcursor file of `images` ({nominal, w, h, hot, delay, argb}: argb is premultiplied ARGB,
 *  one little-endian word a pixel, as the format holds it). */
function writeXcursor(images) {
  const head = Buffer.alloc(16 + images.length * 12);
  head.write("Xcur", 0, "latin1");
  head.writeUInt32LE(16, 4);
  head.writeUInt32LE(0x10000, 8);
  head.writeUInt32LE(images.length, 12);
  const chunks = [];
  let pos = head.length;
  images.forEach((im, k) => {
    head.writeUInt32LE(XCUR_IMAGE, 16 + k * 12);
    head.writeUInt32LE(im.nominal, 16 + k * 12 + 4);
    head.writeUInt32LE(pos, 16 + k * 12 + 8);
    const c = Buffer.alloc(36);
    [36, XCUR_IMAGE, im.nominal, 1, im.w, im.h, im.hot[0], im.hot[1], im.delay].forEach((v, j) => c.writeUInt32LE(v, j * 4));
    chunks.push(c, im.argb);
    pos += 36 + im.argb.length;
  });
  return Buffer.concat([head, ...chunks]);
}

/** The images of an Xcursor file, as written above: {nominal, w, h, hot, delay, bytes}. */
function readXcursor(buf) {
  if (buf.toString("latin1", 0, 4) !== "Xcur") throw new Error("not an Xcursor file");
  const n = buf.readUInt32LE(12);
  const images = [];
  for (let k = 0; k < n; k++) {
    if (buf.readUInt32LE(16 + k * 12) !== XCUR_IMAGE) continue;
    const pos = buf.readUInt32LE(16 + k * 12 + 8);
    const v = (j) => buf.readUInt32LE(pos + j * 4);
    images.push({ nominal: v(2), w: v(4), h: v(5), hot: [v(6), v(7)], delay: v(8), bytes: 36 + v(4) * v(5) * 4 });
  }
  return images;
}

// ------------------------------------------------------------------ rendering

async function rasterizer() {
  const tools = path.join(root, "build", "cursors", "tools");
  if (!fs.existsSync(path.join(tools, "node_modules/@resvg/resvg-js"))) {
    throw new Error(`no resvg under ${rel(tools)}: copy kit/design/cursors/tools/package.json and yarn.lock there and run tools/yarn install --immutable in it (on Linux)`);
  }
  const { createRequire } = await import("node:module");
  const req = createRequire(path.join(tools, "package.json"));
  return { Resvg: req("@resvg/resvg-js").Resvg, version: req("@resvg/resvg-js/package.json").version };
}

/** The picture of `svg` `px` pixels wide, as premultiplied ARGB words (resvg's pixels are
 *  premultiplied RGBA). */
function render(Resvg, svg, px) {
  const img = new Resvg(svg, { fitTo: { mode: "width", value: px }, font: { loadSystemFonts: false } }).render();
  const rgba = img.pixels;
  const argb = Buffer.alloc(rgba.length);
  for (let p = 0; p < rgba.length; p += 4) {
    argb.writeUInt32LE(((rgba[p + 3] << 24) | (rgba[p] << 16) | (rgba[p + 1] << 8) | rgba[p + 2]) >>> 0, p);
  }
  return { w: img.width, h: img.height, argb };
}

const INDEX = `[Icon Theme]
Name=Rouge
Comment=The cursors of the Rouge desktop, as pictures for programs that send their cursor as pixels
`;

async function renderTheme() {
  const set = sources();
  const { Resvg, version } = await rasterizer();
  fs.rmSync(THEME, { recursive: true, force: true });
  fs.mkdirSync(path.join(THEME, "cursors"), { recursive: true });
  fs.writeFileSync(path.join(THEME, "index.theme"), INDEX);
  const manifest = {
    about: "Written by desktop/cursor-theme/theme.mjs; its --check holds the committed theme to it.",
    tool: { [rel(fileURLToPath(import.meta.url))]: sha256(fs.readFileSync(fileURLToPath(import.meta.url))) },
    resvg: version, sizes: SIZES, frames: FRAMES,
    index: sha256(INDEX), cursors: {},
  };
  for (const [name, c] of Object.entries(set)) {
    const images = [];
    const frames = c.turn ? FRAMES : 1;
    const delay = c.turn ? Math.round(c.turn.period_ms / FRAMES) : 0;
    for (const nominal of SIZES) {
      const s = nominal / 24;
      for (let i = 0; i < frames; i++) {
        const { w, h, argb } = render(Resvg, frameSvg(c, i), Math.round(c.box[0] * s));
        if (h !== Math.round(c.box[1] * s)) throw new Error(`${name} at ${nominal}: ${w}x${h}, not in proportion to its box`);
        images.push({ nominal, w, h, hot: hotAt(c, s, w, h), delay, argb });
      }
    }
    const file = writeXcursor(images);
    fs.writeFileSync(path.join(THEME, "cursors", name), file);
    for (const alias of NAMES[name]) fs.symlinkSync(name, path.join(THEME, "cursors", alias));
    manifest.cursors[name] = {
      sources: c.files, box: c.box, hot: c.hot, frames, delay,
      images: SIZES.map((nominal) => {
        const im = images.find((x) => x.nominal === nominal);
        return { nominal, w: im.w, h: im.h, hot: im.hot };
      }),
      names: NAMES[name], file: sha256(file),
    };
    console.log(`  ${name}: ${frames} frame${frames > 1 ? "s" : ""} at ${SIZES.join(", ")}, ${file.length} bytes`);
  }
  fs.writeFileSync(MANIFEST, JSON.stringify(manifest, null, 2) + "\n");
  console.log(`wrote ${rel(THEME)} and ${rel(MANIFEST)}`);
}

// ------------------------------------------------------------------ the check

function check() {
  const faults = [];
  const fault = (s) => faults.push(s);
  if (!fs.existsSync(MANIFEST)) {
    console.error(`no ${rel(MANIFEST)}: render the theme (node ${rel(fileURLToPath(import.meta.url))})`);
    process.exit(1);
  }
  const m = JSON.parse(fs.readFileSync(MANIFEST, "utf8"));
  const set = sources();
  const me = rel(fileURLToPath(import.meta.url));
  if (m.tool?.[me] !== sha256(fs.readFileSync(fileURLToPath(import.meta.url)))) fault(`${me} changed since the theme was rendered`);
  if (String(m.sizes) !== String(SIZES) || m.frames !== FRAMES) fault("the sizes or frames differ from the manifest's");
  const index = path.join(THEME, "index.theme");
  if (!fs.existsSync(index) || sha256(fs.readFileSync(index)) !== m.index) fault(`${rel(index)} is not the one rendered`);
  const want = new Set(["index.theme"]);
  for (const [name, c] of Object.entries(set)) {
    const e = m.cursors?.[name];
    if (!e) { fault(`${name}: in the set but not in the theme`); continue; }
    for (const [f, h] of Object.entries(c.files)) if (e.sources[f] !== h) fault(`${name}: ${f} changed`);
    for (const f of Object.keys(e.sources)) if (!(f in c.files)) fault(`${name}: ${f} is no longer a source`);
    const file = path.join(THEME, "cursors", name);
    want.add(`cursors/${name}`);
    if (!fs.existsSync(file) || fs.lstatSync(file).isSymbolicLink()) { fault(`${name}: no file`); continue; }
    const buf = fs.readFileSync(file);
    if (sha256(buf) !== e.file) fault(`${name}: its file is not the one rendered`);
    let images = [];
    try { images = readXcursor(buf); } catch (err) { fault(`${name}: ${err.message}`); }
    const frames = c.turn ? FRAMES : 1;
    if (images.length !== SIZES.length * frames) fault(`${name}: ${images.length} images, ${SIZES.length * frames} wanted`);
    for (const nominal of SIZES) {
      const s = nominal / 24;
      const w = Math.round(c.box[0] * s), h = Math.round(c.box[1] * s), hot = hotAt(c, s, w, h);
      const at = images.filter((im) => im.nominal === nominal);
      if (at.length !== frames) fault(`${name} at ${nominal}: ${at.length} frames, ${frames} wanted`);
      for (const im of at) {
        if (im.w !== w || im.h !== h || im.hot[0] !== hot[0] || im.hot[1] !== hot[1]) {
          fault(`${name} at ${nominal}: ${im.w}x${im.h} hot ${im.hot}, ${w}x${h} hot ${hot} wanted`);
          break;
        }
      }
    }
    for (const alias of NAMES[name]) {
      const p = path.join(THEME, "cursors", alias);
      want.add(`cursors/${alias}`);
      let target = null;
      try { target = fs.readlinkSync(p); } catch { /* not a link */ }
      if (target !== name) fault(`${alias}: not a link to ${name}`);
    }
  }
  for (const name of Object.keys(m.cursors ?? {})) if (!(name in set)) fault(`${name}: in the theme but no longer in the set`);
  const walk = (d, pre = "") => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(path.join(d, e.name), `${pre}${e.name}/`) : [`${pre}${e.name}`]);
  for (const f of walk(THEME)) if (!want.has(f)) fault(`${rel(path.join(THEME, f))}: not part of the theme`);
  if (faults.length) {
    for (const f of faults) console.error(`FAIL ${f}`);
    console.error(`the set changed and the theme was not regenerated: run node ${me} in a build machine and commit desktop/cursor-theme/`);
    process.exit(1);
  }
  console.log(`PASS the cursor theme matches its sources (${Object.keys(set).length} cursors, ${want.size - 1} names)`);
}

if (process.argv.includes("--check")) check();
else renderTheme().catch((e) => { console.error(e.message); process.exit(1); });
