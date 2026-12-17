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
  return path.join(dir, set.cursors);
}

// Reads one set's cursors: per kind, the name it was found under and its images at each scale.
function readSet(cursorsDir) {
  const kinds = {};
  for (const [kind, ...older] of KINDS) {
    const name = [kind, ...older].find((n) => fs.existsSync(path.join(cursorsDir, n)));
    if (!name) continue;
    const bytes = fs.readFileSync(path.join(cursorsDir, name));
    const hash = createHash("sha256").update(bytes).digest("hex");
    const images = parseXcursor(bytes);
    const scales = {};
    for (const [label, size] of SCALES) {
      const best = bestSize(images, size);
      if (best) scales[label] = best;
    }
    // The same picture as a kind already read (a link or a copy): drawn, but not distinctly.
    const same = Object.entries(kinds).find(([, k]) => k.hash === hash)?.[0];
    kinds[kind] = { name, older: name !== kind, scales, hash, same };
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
  for (const set of SETS) {
    if (only ? !only.includes(set.id) : set.surveyedOnly && !args.includes("--all")) continue;
    console.log(`${set.name} ${set.version}`);
    const kinds = readSet(await download(set));
    sources.push(set);
    data.sets.push({ set, kinds });
  }
  const macDir = path.join(work, "macos");
  if (fs.existsSync(path.join(macDir, "index.json")) && !args.includes("--no-macos")) {
    const mac = await readMac(macDir);
    console.log(`macOS's own cursors (${mac.os}), from ${path.relative(root, macDir)}`);
    data.sets.push({ set: { id: "macos", name: "macOS", apple: true, version: mac.os, missingNote: mac.missing }, kinds: mac.kinds });
  }
  // Sprites and the page's data.
  const page = { kinds: data.kinds, scales: data.scales, sets: [] };
  for (const { set, kinds } of data.sets) {
    const entry = { ...set, sprites: {}, kinds: {} };
    delete entry.sha256; delete entry.members; delete entry.cursors; delete entry.surveyedOnly;
    for (const [label, , s] of SCALES) {
      const file = `img/${set.id}@${label}.png`;
      const at = sprite(kinds, label, path.join(out, file));
      entry.sprites[label] = file;
      for (const [kind, k] of Object.entries(kinds)) {
        const sc = k.scales[label];
        if (!sc) continue;
        entry.kinds[kind] ??= { name: k.name, older: k.older, same: k.same, sizes: sc.sizes, scales: {} };
        entry.kinds[kind].scales[label] = {
          nominal: sc.nominal, scale: s,
          frames: sc.frames.map((f) => ({ x: at.get(f), w: f.w, h: f.h, hot: f.hot, delay: f.delay })),
        };
      }
    }
    page.sets.push(entry);
  }
  fs.writeFileSync(path.join(out, "data.js"), `// Written by kit/design/cursors/fetch.mjs.\nwindow.CURSORS = ${JSON.stringify(page)};\n`);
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
