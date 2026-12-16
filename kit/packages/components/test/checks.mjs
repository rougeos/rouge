// Alignment and spacing checks on snapshot pictures. Each check is a plain function of a picture,
// a control's box and what the control is, so it can run on any picture source.
//
//   node test/checks.mjs <snapshot folder>        prints a table and exits non-zero on a failure
//
// A snapshot folder is `kit-canvas snapshot … --scale 2` output: <entry>.{light,dark}.png and
// <entry>.tree.json (the frame's accessibility tree, bounds in points).
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, dominant, inkBand, ink, extreme, at, devBox, round } from "./picture.mjs";

/** Tolerances, in points. A quarter point is half a device pixel at scale 2. */
export const TOL = { centre: 0.3, sides: 0.5, ring: 0.25 };
/** Icons drawn symmetric on their grid: only these must centre exactly (others carry their drawing's own offset, reported). */
export const SYMMETRIC = new Set(["Settings", "Add", "Clear", "Close", "More", "Search"]);

const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));

/** The colour inside a control, away from its corners, its ink and any ring: a strip along the top edge. */
export function fillOf(pic, box) {
  return dominant(pic, [box[0] + box[2] / 2 - 3, box[1] + 1, 6, 1]);
}

/**
 * Optical centring of a single-line label: the cap band (cap top to baseline) against the box's
 * vertical centre, and the ink's left and right margins. Corners are left out of the measured area.
 */
export function labelCentring(pic, box, radius = 6) {
  const inner = [box[0] + radius, box[1] + 1, box[2] - 2 * radius, box[3] - 2];
  const fill = fillOf(pic, box);
  const fg = extreme(pic, inner, fill);
  if (dist(fg, fill) < 40) return null;
  const band = inkBand(pic, inner, fill, fg);
  const i = ink(pic, [box[0] + 1, box[1] + 1, box[2] - 2, box[3] - 2], fill, 40);
  if (!band || !i) return null;
  return {
    dy: round((band[0] + band[1]) / 2 - (box[1] + box[3] / 2)),
    left: round(i.bounds[0] - box[0]),
    right: round(box[0] + box[2] - (i.bounds[0] + i.bounds[2])),
  };
}

/** Centring of an icon (any ink) in its control: the ink's bounds against the box, both axes. */
export function glyphCentring(pic, box) {
  const fill = fillOf(pic, box);
  const i = ink(pic, [box[0] + 1, box[1] + 1, box[2] - 2, box[3] - 2], fill, 40);
  if (!i) return null;
  const [x, y, w, h] = i.bounds;
  return { dx: round(x + w / 2 - (box[0] + box[2] / 2)), dy: round(y + h / 2 - (box[1] + box[3] / 2)) };
}

/**
 * A focus ring's thickness on each side, in points: the run of ring-coloured pixels outward from
 * the box's edge at the middle of each side. Null when there is no ring.
 */
export function ringWidths(pic, box, ring) {
  const s = pic.scale;
  const [x0, y0, x1, y1] = devBox(pic, box);
  const mx = Math.round((x0 + x1) / 2), my = Math.round((y0 + y1) / 2);
  const run = (x, y, dx, dy) => {
    let n = 0, cover = 0;
    for (let k = 0; k < 6 * s; k++) {
      const p = at(pic, x + dx * k, y + dy * k);
      const d = dist(p, ring);
      if (d > 60) { if (n) break; else continue; }
      n++; cover += 1 - d / 60;
    }
    return round(cover / s);
  };
  const w = [run(mx, y0 - 1, 0, -1), run(x1, my, 1, 0), run(mx, y1, 0, 1), run(x0 - 1, my, -1, 0)];
  return w.every((v) => v > 0.5) ? w : null;
}

// ---------------------------------------------------------------- the run

const ROLES = new Set(["button", "switch", "checkbox", "radio", "textbox"]);

function nodes(tree) {
  const out = [];
  (function walk(n) { if (ROLES.has(n.role)) out.push(n); for (const c of n.children ?? []) walk(c); })(tree);
  return out;
}

const CONTROLS = new Set(["button", "switch", "checkbox", "radio", "radiogroup", "textbox", "slider"]);
const hasControl = (n) => CONTROLS.has(n.role) || (n.children ?? []).some(hasControl);

/** Nodes that reach outside the stage (the tree's root box): the picture would clip them. */
export function overflow(tree, tol = 0.5) {
  const [fx, fy, fw, fh] = tree.bounds, out = [];
  (function walk(n) {
    const [x, y, w, h] = n.bounds;
    if (w > 0 && h > 0 && (x < fx - tol || y < fy - tol || x + w > fx + fw + tol || y + h > fy + fh + tol)) out.push(n);
    for (const c of n.children ?? []) walk(c);
  })(tree);
  return out;
}

/**
 * A label beside its control (siblings side by side in a row) shares the control's centre line:
 * the difference between their vertical centres, in points, for each such pair.
 */
export function rowCentring(tree) {
  const out = [];
  (function walk(n) {
    const kids = n.children ?? [];
    for (const t of kids.filter((k) => k.role === "text")) {
      for (const c of kids.filter((k) => k !== t && hasControl(k))) {
        const [tx, ty, tw, th] = t.bounds, [cx, cy, cw, ch] = c.bounds;
        const apart = tx + tw <= cx + 0.5 || cx + cw <= tx + 0.5;
        if (apart) out.push({ label: t.label, control: c.label ?? c.role, dy: round(ty + th / 2 - (cy + ch / 2)) });
      }
    }
    for (const k of kids) walk(k);
  })(tree);
  return out;
}

/**
 * A single-line field's text, without a leading icon: when the first ink near the field's left
 * edge is followed by a clear gap, the region starts after the gap (the icon would otherwise
 * count in the text's band and pull its centre).
 */
export function textPart(pic, box) {
  const fill = fillOf(pic, box);
  const [x0, y0, x1, y1] = devBox(pic, [box[0] + 1, box[1] + 2, box[2] - 2, box[3] - 4]);
  const inkAt = (x) => { for (let y = y0; y < y1; y++) if (dist(at(pic, x, y), fill) > 40) return true; return false; };
  const s = pic.scale;
  let x = x0;
  while (x < x1 && !inkAt(x)) x++;
  if (x >= x1 || x - x0 > 14 * s) return box; // no ink, or text starting well in: no icon
  const first = x;
  while (x < x1 && inkAt(x)) x++;
  const gapStart = x;
  while (x < x1 && !inkAt(x)) x++;
  // An icon is 12 points or more wide (a caret, or the first letter, is not), then a gap.
  if (gapStart - first < 10 * s || x - gapStart < 3 * s || x >= x1 || gapStart - x0 > 26 * s) return box;
  const from = (gapStart + x) / 2 / s;
  return [from, box[1], box[0] + box[2] - from, box[3]];
}

export function checkFolder(dir) {
  const rows = [], failures = [];
  for (const f of readdirSync(dir).filter((x) => x.endsWith(".tree.json")).sort()) {
    const slug = f.slice(0, -".tree.json".length);
    if (!slug.startsWith("components-")) continue;
    const tree = JSON.parse(readFileSync(join(dir, f), "utf8"));
    const [ox, oy] = tree.bounds;
    for (const n of overflow(tree)) failures.push(`${slug}: ${n.role} "${n.label ?? n.id}" reaches outside the stage (${n.bounds.map(round).join(",")} in ${tree.bounds.map(round).join(",")})`);
    for (const r of rowCentring(tree)) if (Math.abs(r.dy) > TOL.ring) failures.push(`${slug}: label "${r.label}" is ${r.dy} pt off the centre line of ${r.control}`);
    for (const mode of ["light", "dark"]) {
      const pic = readPng(join(dir, `${slug}.${mode}.png`), 2);
      const ringColour = mode === "light" ? [247, 216, 128] : [112, 76, 9];
      for (const n of nodes(tree)) {
        const box = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
        const what = `${slug.replace("components-", "")} ${mode} ${n.role} "${n.label ?? ""}" @${box.map(round).join(",")}`;
        const row = { what };
        // Text buttons and segments: a label (wider than tall); icon buttons: square.
        const square = Math.abs(box[2] - box[3]) < 0.5;
        if (n.role === "button" && !square && box[3] <= 32) {
          const c = labelCentring(pic, box, Math.min(box[3] / 2, 8));
          if (c) {
            row.label = c;
            if (Math.abs(c.dy) > TOL.centre) failures.push(`${what}: label ${c.dy} pt off centre vertically`);
          }
        } else if (n.role === "textbox" && box[3] <= 32) {
          // A single-line field: its text (value or placeholder) centred vertically, like a label.
          // Only the left part is measured, away from a trailing button in the field.
          // After a leading icon the region starts mid-gap, away from the rounded corner: no inset.
          const field = [box[0], box[1], Math.min(box[2], 110), box[3]];
          const part = textPart(pic, field);
          const c = labelCentring(pic, part, part === field ? Math.min(box[3] / 2, 8) : 1);
          if (c) {
            row.label = c;
            // The renderer draws a placeholder about 0.3 pt higher than a value in the same field
            // (a renderer matter, reported); an empty field is held to that offset, not hidden by it.
            const want = n.value ? 0 : -0.3;
            if (Math.abs(c.dy - want) > TOL.centre) failures.push(`${what}: text ${c.dy} pt off centre vertically`);
          }
        } else if (n.role === "button" && square) {
          const c = glyphCentring(pic, box);
          if (c) {
            row.glyph = c;
            if (SYMMETRIC.has(n.label) && (Math.abs(c.dx) > TOL.centre || Math.abs(c.dy) > TOL.centre)) failures.push(`${what}: icon off centre by ${c.dx}, ${c.dy} pt`);
          }
        }
        const ring = ringWidths(pic, box, ringColour);
        if (ring) {
          row.ring = ring;
          if (Math.max(...ring) - Math.min(...ring) > TOL.ring) failures.push(`${what}: ring uneven ${ring.join(" / ")}`);
        }
        rows.push(row);
      }
    }
  }
  return { rows, failures };
}

if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split("/").pop())) {
  const { rows, failures } = checkFolder(process.argv[2]);
  for (const r of rows) {
    const parts = [];
    if (r.label) parts.push(`label dy ${r.label.dy} sides ${r.label.left}/${r.label.right}`);
    if (r.glyph) parts.push(`icon ${r.glyph.dx},${r.glyph.dy}`);
    if (r.ring) parts.push(`ring ${r.ring.join("/")}`);
    if (parts.length) console.log(`${r.what}: ${parts.join("; ")}`);
  }
  console.log(failures.length ? `\n${failures.length} failures:\n  ${failures.join("\n  ")}` : "\nall checks pass");
  process.exit(failures.length ? 1 : 0);
}
