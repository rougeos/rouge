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
import { CONTROL_SIZES, SCALE } from "../src/scale.ts";

/** Tolerances, in points. A quarter point is half a device pixel at scale 2. */
export const TOL = { centre: 0.3, sides: 0.5, ring: 0.25, same: 0.05 };
/**
 * The vertical centring of text read from its ink band, per scale. At scale 1 the band is a
 * whole-pixel reading of hinted glyphs whose ink depends on the letters (a Q's tail, an
 * overshoot), and the baseline itself lands 0.27 pt low (the nearest pixel): a label centred to
 * the pixel reads up to 0.75 pt off, one a whole pixel off reads 1 pt or more. The true placement
 * is held to 0.3 pt at both scales by test/cap-centring.mjs, from the font's metrics.
 */
export const TEXT_TOL = { 1: 0.8, 2: TOL.centre };

/**
 * A control's box as the renderer paints it: fills, borders and icon origins snap to whole device
 * pixels while layout (and the tree's bounds) keeps the exact fractional rects.
 */
export function snapped(box, scale) {
  const r = (v) => Math.round(v * scale) / scale;
  const x0 = r(box[0]), y0 = r(box[1]);
  return [x0, y0, r(box[0] + box[2]) - x0, r(box[1] + box[3]) - y0];
}

/** Failures printed but not held, with why. */
export const NOT_HELD = [
  [/settings--settings-(sign-in-pages-missing-cannot-be-read|updating-apps-automatically) (light|dark) button "Turn Off" #[^ ]+ @.*: label -0\.3[0-9] pt off centre vertically/, "Turn Off beside Turn On (T372): the ascenders of the f reach above the capitals, which tips the ink band by a third of a point; the same button placed by the same rule with other words is centred"],
  [/settings--settings-search dark radio "Reversed" #settings-search-opened-[^ ]+ @.*: ring uneven /, "a segment in the row that a search result opened (T372): the row's mark is the accent's tint, within the ring's color on one side, so the mark is read as part of a ring"],
  [/,20: (label|text) -?[\d.]+ pt off centre vertically/, "20 pt controls (12 pt labels and field text, lowered half a point, scale.ts `lower`): the ink box depends on the letters (an ascender or a digit at the top) and is off by up to 0.6 pt for the same placement, and the placeholder's 0.3 pt renderer offset assumed for fields does not show at 12 pt; held by test/cap-centring.mjs, which measures the cap height and baseline: 0.13 pt low at scale 2 and 1"],
  [/lock-screen-(square-and-rounded-screen|one-person-a-bar-at-the-top-right)-compare (light|dark) button "(Keyboard Layout: [^"]+" #lock-layout|\d+ more people" #lock-others-more) @.*: label -0\.3[0-9] pt off centre vertically/, "the lock screen's keyboard layout button, a regular pill whose label is capitals and periods (\"U.S.\"): on macOS's lines (D98) its ink reads 0.36 pt high at scale 2, the drawing main's macOS line setting gave (pictures identical, T212); on the earlier 18 pt line it read within 0.3. The same in layout D's bar (T232), for that pill and for the \"+n\" pill beside the people (a plus and a digit, no letter below the cap height: 0.35 to 0.38 pt at scale 2, centred at scale 1). Held until the regular size's offset is measured on a pill at that place"],
  [/desktop-menus-in-the-window-and-a-taskbar-compare (light|dark) button "[^"]+" #desktop-taskbar-[a-z]+ @.*: label -?[\d.]+ pt off centre vertically/, "a taskbar button holds an app's icon beside its label, on the bar's translucent material over the wallpaper's gradient: the measure takes the colour farthest from the material for the label's ink, and the icon's blue and the label's black are about as far, so one level of change in the material (the wallpaper's gradient toward a corner took the box's proportions, T151) moves the band from the label to the icon (5 pt off). The label and the icon are centred on the button, 0.5 pt apart, measured on the picture (T168). Held again when the measure reads the label against a fixed ground: the button's fill sampled beside the label rather than the material's average, or the entry's taskbar on an opaque bar for the check"],
  [/desktop--lock-screen-(a-b-and-c-over-each-background|one-three-and-twelve-people|the-dust-s-depth-of-field-and-density|the-scene-in-each-person-s-color|the-rays-three-ways)-compare (light|dark) button "[^"]+" #lock-(user-[a-z]+|more-[a-z]+|layout) @.*: label -?[\d.]+ pt off centre vertically/, "the lock screen's people (T205) in whole screens drawn at 24% to 40% for comparison: a person is a button 150 pt or more tall holding a picture over a name, which the scaling brings under the 32 pt of a text button, so the picture and the name are measured as if they were one label; and the keyboard layout's 12 pt label drawn at 34% (4 pt) is off by a third of a point, under a pixel; at full size (the other lock screen entries) the check does not apply"],
  [/desktop--desktop-now-playing-in-the-black-bar-every-state-compare (light|dark) button "[^"]+" #np-still-held-item @.*: label -?[\d.]+ pt off centre vertically/, "the now-playing item in the bar held part way through the panel's growth (T313, the stills with the test id np-still-held): its mover scales it and moves it toward the panel's middle while it fades with a blur, so its ink is no longer where the tree's box (its place at rest) says; the item at rest (np-still) is held in the same entry's first stills"],
  [/desktop--lock-screen-signing-in-over-the-gold-held-at-four-moments-compare (light|dark) /, "signing in held part way (T232): each picture is the desktop scaled to 94% to 98% under the lock screen at 75% to 25% opacity, so every control is measured through the other screen's controls and the scene: what the check reads is the blend of two screens, not a control. The screens are checked whole in their own entries"],
  [/desktop--lock-screen-each-person-s-own-wallpaper-sharp-and-blurred-compare (light|dark) /, "nine whole screens drawn at 30% of their size (T310), to compare the wallpapers: a control is 7 to 14 pt tall and its label 2 to 4, so half a device pixel reads as a label off its centre or an uneven ring. The bar, the menu bar and the dock are measured at full size in their own entries"],
  [/list-and-table--table-(a-name-edited-in-its-row (light|dark) row "[^"]+" #ten-still-refused-(packing|garden)|why-a-name-is-refused (light|dark) row "[^"]+" #ter-(books|minutes|desktop)-[a-z]+) @.*: text -?[\d.]+ pt off centre vertically/, "rows with a refused name's field in them, and the rows its reason lies over (T887): the field's red ring and edge, and the reason's edge, shadow and words, are read as the row's text, and the tree has no place for what lies over a row. The same rows with nothing over them are held in the tables beside them, in the same two entries"],
  [/list-and-table--table-a-menu-for-its-rows (light|dark) row "[^"]+" #row-menu-(one|several)-files-[a-z]+ @.*: text -?[\d.]+ pt off centre vertically/, "rows under an open menu (T1670): the menu's edge, shadow and words lie over them and are read as the row's text, and the tree has no place for what lies over a row. The same rows with nothing over them are held in the table above, in the same entry"],
  [/list-and-table--list-a-menu-for-its-rows (light|dark) option "[^"]+" #list-menu-(one|several)-files-[a-z]+ @.*: text -?[\d.]+ pt off centre vertically/, "rows under an open menu (T2539), as the table's above: the menu lies over them and is read as their text. The same rows with nothing over them are held in the list above, in the same entry"],
  [/text-input--text-input-why-a-value-is-refused (light|dark) textbox "Phone" #reason-long-next @.*: text -?[\d.]+ pt off centre vertically/, "a field under the reason of the one above it, which has two lines (T1900): the reason's edge and words lie over it and are read as the field's text, and the tree has no place for what lies over a field. The same field with nothing over it is held beside it, in the same entry"],
  [/dock--dock-[a-z-]+ (light|dark) button "Settings" #dock-settings @.*: icon off centre by -?[\d.]+, -?[\d.]+ pt/, "Settings in the dock (T780) is the app's icon, a shaded gear on a tile of its own, not the symmetric line icon of an icon button that the rule is for: the farthest color from the tile's top is in the gear's shade, 3 pt under its middle. Where the picture is drawn in its tile is the same for every app of the dock"],
  [/dock--dock-held-(a-zoomed-window-above-the-dock|called-over-a-zoomed-window|hidden-a-zoomed-window-to-the-edge) (light|dark) button "Close" #desktop-files-1-close @.*: icon off centre by -?[\d.]+, -?[\d.]+ pt/, "a window under a zoomed one (T780): what is read in its button's place is the window over it, and the tree does not say what covers a control. The same window with nothing over that button is held in the dock's other entries"],
  [/dock--dock-held-(a-zoomed-window-above-the-dock|called-over-a-zoomed-window|hidden-a-zoomed-window-to-the-edge) dark button "New Message" #desktop-messages-1-compose @.*: ring uneven /, "a button with no focus ring (T780): on the zoomed window's material, tinted by the wallpaper's warm corner, its own fill in dark is within the ring's color, so the fill's edge is read as a ring"],
];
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

/** A row's fill: the most common colour on the wider side of a control in it, clear of its ring. */
function besideIn(pic, row, box) {
  const before = [row[0], row[1], box[0] - 4 - row[0], row[3]];
  const after = [box[0] + box[2] + 4, row[1], row[0] + row[2] - (box[0] + box[2] + 4), row[3]];
  const side = before[2] > after[2] ? before : after;
  return dominant(pic, side[2] >= 4 ? side : row);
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

/**
 * The focus ring drawn around a control, found by its colour near the control's box (the ring of a
 * checkbox or radio is around its small mark, not around the whole row): its thickness at the
 * middle of each side of the ring's bounds, in points; its offset from the control's shape (the
 * gap between the ring's inside and the first pixel that is neither ring nor background, at the
 * same four places); and its colour at the middle of its thickness. Null when there is no ring.
 */
export function ringOf(pic, box, ring, bg) {
  const s = pic.scale;
  const [x0, y0, x1, y1] = devBox(pic, [box[0] - 4, box[1] - 4, box[2] + 8, box[3] + 8]);
  let bx0 = Infinity, by0 = Infinity, bx1 = -1, by1 = -1;
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
    if (dist(at(pic, x, y), ring) < 24) { bx0 = Math.min(bx0, x); by0 = Math.min(by0, y); bx1 = Math.max(bx1, x); by1 = Math.max(by1, y); }
  }
  if (bx1 < 0) return null;
  const mx = Math.round((bx0 + bx1) / 2), my = Math.round((by0 + by1) / 2);
  // How much of a pixel is ring: the pixel is the ring mixed with what is outside it (the
  // background) or with what is inside it (the control's own fill, which may be close to the
  // ring's colour: an accent fill, a dark button); the mix that explains the pixel best counts.
  const mixShare = (p, other) => {
    const d = [0, 1, 2].map((i) => ring[i] - other[i]), q = [0, 1, 2].map((i) => p[i] - other[i]);
    const len = d[0] ** 2 + d[1] ** 2 + d[2] ** 2;
    if (len < 1) return { t: 0, r: Infinity };
    const t = Math.max(0, Math.min(1, (q[0] * d[0] + q[1] * d[1] + q[2] * d[2]) / len));
    const r = Math.hypot(...[0, 1, 2].map((i) => q[i] - t * d[i]));
    return { t, r };
  };
  const shareIn = (p, fill) => {
    const a = mixShare(p, bg), b = fill ? mixShare(p, fill) : { t: 0, r: Infinity };
    return (b.r < a.r ? b : a).t;
  };
  const side = (x, y, dx, dy) => {
    // From one pixel outside the ring's bounds, inward: ring pixels, then the gap, then the shape.
    const px = (i) => at(pic, x + dx * i, y + dy * i).slice(0, 3);
    let k = -1, cover = 0, best = Infinity, colour = null;
    while (shareIn(px(k + 1), null) < 0.05 && k < 4) k++;
    // What is inside the ring: the pixel 3 pt past where the ring starts (a 2 pt ring, then 1 pt in).
    const fill = px(k + 1 + Math.round(3 * s));
    let n = 0;
    for (; n < 8 * s; n++) {
      const p = px(k + 1 + n);
      const c = shareIn(p, fill);
      if (c < 0.05) break;
      cover += c;
      const d = dist(p, ring);
      if (d < best) { best = d; colour = p; }
    }
    // The shape starts where two pixels in a row are unlike the background: a selected segment's
    // soft shadow (one pixel deep at scale 1) is not its edge; a faint resting fill is.
    let gap = 0;
    const off = (i) => dist(px(k + 1 + n + i), bg) > 12;
    for (; gap < 6 * s; gap++) if (off(gap) && off(gap + 1)) break;
    return { width: round(cover / s), gap: round(gap / s), colour };
  };
  const sides = [side(mx, by0 - 1, 0, 1), side(bx1 + 1, my, -1, 0), side(mx, by1 + 1, 0, -1), side(bx0 - 1, my, 1, 0)];
  // Inset: the ring is drawn inside the control's box (a segment's), so it has no offset from the shape.
  const [cx0, cy0, cx1, cy1] = devBox(pic, box);
  const inset = bx0 >= cx0 && by0 >= cy0 && bx1 < cx1 && by1 < cy1;
  return { widths: sides.map((v) => v.width), offsets: sides.map((v) => v.gap), colour: sides[0].colour, inset };
}

/** The ring every focusable component draws (focus.ts): 2 pt, no offset, the focus-ring colour. */
export const RING = { width: 2, offset: 0, tol: 0.35, colour: 16 };

// ---------------------------------------------------------------- the run

const ROLES = new Set(["button", "switch", "checkbox", "radio", "textbox", "slider", "row", "option"]);

/** A slider's knob (`box`) against its track: the track's drawn rows, read in a column 4 pt past
 *  the knob's end (or before its start, where the knob is at the end), centred on the knob's
 *  centre line. `dy` is the track's centre less the knob's, in points; null if no track shows
 *  (a disabled slider's faint track). What the track stands on is read 2 pt above the knob in the
 *  same column, not from the page: a panel has a color of its own (T1604). */
export function sliderCentring(pic, box) {
  const s = pic.scale, y0 = Math.round(box[1] * s), y1 = Math.round((box[1] + box[3]) * s);
  for (const x of [box[0] + box[2] + 4, box[0] - 4]) {
    const px = Math.round(x * s);
    if (px < 0 || px >= pic.w) continue;
    const rows = [], ground = at(pic, px, Math.max(0, y0 - Math.round(2 * s)));
    for (let y = y0; y < y1; y++) if (dist(at(pic, px, y), ground) > 12) rows.push(y);
    if (rows.length) return { dy: round((rows[0] + rows[rows.length - 1] + 1) / 2 / s - (box[1] + box[3] / 2)), rows: rows.length };
  }
  return null;
}

/** The controls and rows of a tree that the picture checks measure; `.hidden` on the result
 *  counts those a declared viewport hides. */
export function nodes(tree) {
  const out = [];
  // A node a scroll view clips (wholly or in part) is not measured: not all of it is drawn.
  const inside = ([x, y, w, h], [cx, cy, cw, ch]) => x >= cx - 0.5 && y >= cy - 0.5 && x + w <= cx + cw + 0.5 && y + h <= cy + ch + 0.5;
  // A snapshot's tree leaves overlays out, so where a popup is open its bounds are not known.
  // The other popup triggers beside the open one (a menu bar's titles, which the open menu's
  // soft shadow reaches) are not measured here: they are measured closed in an entry where none
  // is open (T125).
  const beside = new Set();
  (function sib(n) {
    const kids = n.children ?? [];
    if (kids.some((c) => (c.states ?? []).includes("expanded"))) for (const c of kids) if ((c.states ?? []).includes("collapsed")) beside.add(c);
    for (const c of kids) sib(c);
  })(tree);
  // A control that a declared viewport hides (wholly outside its box: nothing of it is drawn) is
  // not measured either, and counted, so that a mistake that hides half an entry shows in the
  // summary; one the viewport only cuts is measured as any control.
  let hidden = 0;
  // The row a control stands in: its fill is what is behind the control.
  const rowOf = new Map();
  (function walk(n, clip, viewport, row) {
    if (clip && !inside(n.bounds, clip)) return;
    if (hiddenByViewport(n.bounds, viewport)) {
      hidden += [n, ...allBelow(n)].filter((x) => ROLES.has(x.role)).length;
      return;
    }
    if (ROLES.has(n.role) && !beside.has(n)) out.push(n);
    if (row) rowOf.set(n, row);
    const inRow = n.role === "row" || n.role === "option" ? n : row;
    for (const c of n.children ?? []) walk(c, n.role === "scroll" ? n.bounds : clip, isViewport(n) ? n.bounds : viewport, inRow);
  })(tree, null, null, null);
  out.hidden = hidden;
  out.rowOf = rowOf;
  return out;
}

const PANELS = new Set(["group", "dialog", "menu"]);

/** The list and table rows that a panel drawn after them lies over (Quick Look over its list): not all
 *  of such a row is seen, so its text is not measured. */
export function coveredRows(tree) {
  const out = new Set(), before = [];
  const meets = (a, b) => a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
  (function walk(n, up) {
    if (PANELS.has(n.role)) for (const row of before) if (!up.includes(row) && meets(row.bounds, n.bounds)) out.add(row);
    if (n.role === "row" || n.role === "option") before.push(n);
    for (const c of n.children ?? []) walk(c, [...up, n]);
  })(tree, []);
  return out;
}

/** Every node under `n`. */
const allBelow = (n) => (n.children ?? []).flatMap((c) => [c, ...allBelow(c)]);

const CONTROLS = new Set(["button", "switch", "checkbox", "radio", "radiogroup", "textbox", "slider"]);
const hasControl = (n) => CONTROLS.has(n.role) || (n.children ?? []).some(hasControl);

/**
 * The test id prefix of a declared viewport: a view onto something taller or wider than what it
 * shows, which the overflow rule honours as it does a scroll view. Only the desktop prototypes'
 * ScreenMask declares one (an entry that shows a strip of a whole screen, T313); an ordinary box
 * that clips its content does not, so content it cuts off is still caught.
 */
export const VIEWPORT_PREFIX = "viewport-";

/** Whether `n` is a declared viewport (VIEWPORT_PREFIX). */
export const isViewport = (n) => (n.id ?? "").startsWith(VIEWPORT_PREFIX);

/**
 * Whether a box is hidden by the declared viewport it lies in (`viewport`, that viewport's box,
 * or null when it lies in none): wholly outside the viewport's box, so nothing of it is drawn.
 * One the viewport only cuts is not hidden. The one rule for both the overflow check and the
 * measurement of controls.
 */
export const hiddenByViewport = ([x, y, w, h], viewport) => {
  if (!viewport) return false;
  const [vx, vy, vw, vh] = viewport;
  return x >= vx + vw || x + w <= vx || y >= vy + vh || y + h <= vy;
};

/**
 * Nodes that reach outside the stage (the tree's root box): the picture would clip them. What a
 * scroll view holds beyond its edges is clipped by it, so not judged. In a declared viewport
 * (VIEWPORT_PREFIX), what it hides is not judged and what it cuts is judged by its drawn part
 * (the part inside the viewport); the scroll view or viewport itself is judged like any node.
 */
export function overflow(tree, tol = 0.5) {
  const [fx, fy, fw, fh] = tree.bounds, out = [];
  const outside = ([x, y, w, h], [cx, cy, cw, ch]) => x < cx - tol || y < cy - tol || x + w > cx + cw + tol || y + h > cy + ch + tol;
  const within = ([x, y, w, h], [vx, vy, vw, vh]) => {
    const x0 = Math.max(x, vx), y0 = Math.max(y, vy);
    return [x0, y0, Math.min(x + w, vx + vw) - x0, Math.min(y + h, vy + vh) - y0];
  };
  (function walk(n, clip, viewport) {
    // What a scroll view holds beyond its edges is clipped by it (a list's rows built ahead of
    // the scroll position): not drawn, so not reaching outside the stage.
    if (clip && outside(n.bounds, clip)) return;
    // What a declared viewport (a strip of a taller screen) hides is not drawn either.
    if (hiddenByViewport(n.bounds, viewport)) return;
    const drawn = viewport ? within(n.bounds, viewport) : n.bounds;
    const [, , w, h] = n.bounds;
    if (w > 0 && h > 0 && outside(drawn, tree.bounds)) out.push(n);
    for (const c of n.children ?? []) walk(c, n.role === "scroll" ? n.bounds : clip, isViewport(n) ? n.bounds : viewport);
  })(tree, null, null);
  return out;
}

/**
 * A label beside its control (siblings side by side in a row) shares the control's centre line:
 * the difference between their vertical centres, in points, for each such pair. One with ROW_GAP or
 * more between it and the control, up or down, is in another row (a panel's title over its sidebar).
 */
const ROW_GAP = 4;
export function rowCentring(tree) {
  const out = [];
  (function walk(n, viewport) {
    const within = isViewport(n) ? n.bounds : viewport;
    // A label a declared viewport hides (a word clipped away whole) is not seen, so not measured.
    const kids = (n.children ?? []).filter((k) => !hiddenByViewport(k.bounds, within));
    for (const t of kids.filter((k) => k.role === "text")) {
      for (const c of kids.filter((k) => k !== t && hasControl(k))) {
        const [tx, ty, tw, th] = t.bounds, [cx, cy, cw, ch] = c.bounds;
        const apart = tx + tw <= cx + 0.5 || cx + cw <= tx + 0.5;
        const isOtherRow = ty + th + ROW_GAP <= cy || cy + ch + ROW_GAP <= ty;
        if (apart && !isOtherRow) out.push({ label: t.label, control: c.label ?? c.role, dy: round(ty + th / 2 - (cy + ch / 2)) });
      }
    }
    for (const k of kids) walk(k, within);
  })(tree, null);
  return out;
}

/**
 * A single-line field's text, without a leading icon: when the first ink near the field's left
 * edge is followed by a clear gap, the region starts after the gap (the icon would otherwise
 * count in the text's band and pull its centre).
 */
export function textPart(pic, box, trailing = false) {
  const fill = fillOf(pic, box);
  const [x0, y0, x1, y1] = devBox(pic, [box[0] + 1, box[1] + 2, box[2] - 2, box[3] - 4]);
  const inkAt = (x) => { for (let y = y0; y < y1; y++) if (dist(at(pic, x, y), fill) > 40) return true; return false; };
  const s = pic.scale;
  // With `trailing`, a trailing chevron (a select's): ink near the right edge, 4 to 18 points wide, after a gap of
  // 4 points or more (wider than the space between words). The region then ends in that gap.
  let end = box[0] + box[2];
  if (trailing) {
    let r = x1 - 1;
    while (r > x0 && !inkAt(r)) r--;
    if (r > x0 && x1 - r <= 14 * s) {
      const last = r;
      while (r > x0 && inkAt(r)) r--;
      const gapEnd = r;
      while (r > x0 && !inkAt(r)) r--;
      const w = last - gapEnd, gap = gapEnd - r;
      if (w >= 4 * s && w <= 18 * s && gap >= 4 * s && r > x0) end = (gapEnd + r) / 2 / s;
    }
  }
  // Without a leading icon the region keeps clear of the left corner's curve.
  const trimmed = end === box[0] + box[2] ? box : [box[0] + Math.min(box[3] / 2, 8), box[1], end - box[0] - Math.min(box[3] / 2, 8), box[3]];
  let x = x0;
  while (x < x1 && !inkAt(x)) x++;
  if (x >= x1 || x - x0 > 14 * s) return trimmed; // no ink, or text starting well in: no icon
  const first = x;
  while (x < x1 && inkAt(x)) x++;
  const gapStart = x;
  while (x < x1 && !inkAt(x)) x++;
  // The icon's width with its edges counted by coverage: each column's strongest ink against the
  // run's own, so a column half covered counts half, and the edge column next to the run counts
  // too. At a fractional position an edge column reads either side of the ink threshold (42 in
  // light, 37 in dark, for the same icon), and a count of whole columns put a 10 pt icon at 9.5 pt
  // in one mode and 10 in the other: the icon was skipped in one and measured as text in the
  // other (T174: "Search, B small" at x 570.6 at scale 2, 0.21 pt against 0.03).
  const colInk = (cx) => { let m = 0; for (let y = y0; y < y1; y++) m = Math.max(m, dist(at(pic, cx, y), fill)); return m; };
  let peak = 0;
  for (let cx = first; cx < gapStart; cx++) peak = Math.max(peak, colInk(cx));
  let covered = 0;
  for (let cx = Math.max(x0, first - 1); cx < Math.min(x1, gapStart + 1); cx++) covered += Math.min(1, colInk(cx) / peak);
  // An icon is 12 points or more wide (a caret, or the first letter, is not), then a gap. It ends
  // within 26 points of the edge (further in, a first word followed by a space looks the same),
  // unless its ink is 18 points tall or more, which no letter is (an app's tile in a taskbar).
  const tall = () => {
    let top = Infinity, bottom = -Infinity;
    for (let cx = first; cx < gapStart; cx++) for (let y = y0; y < y1; y++) if (dist(at(pic, cx, y), fill) > 40) { top = Math.min(top, y); bottom = Math.max(bottom, y + 1); }
    return bottom - top >= 18 * s;
  };
  if (covered < 10 * s || x - gapStart < 3 * s || x >= x1 || (gapStart - x0 > 26 * s && !tall())) return trimmed;
  const from = (gapStart + x) / 2 / s;
  return [from, box[1], end - from, box[3]];
}

/**
 * A table row's text or a list row's, without the icon before it: a filled icon, or an outline one on
 * the accent, tipped the band by up to 0.8 pt at scale 2 (T521), and by 0.9 at scale 1 (T1141). The
 * icon is looked for 6 pt in, clear of a selection's rounded corner, whose ground outside the curve
 * would read as ink. A picture in a table's icon's place may be too narrow to be told from a letter (a
 * tall one is 8 pt wide, T642): with no icon found, the region starts where the tree says the text
 * does, if that is past an icon's place; else it is the whole row. `ox`: where the picture's left edge
 * is in the tree.
 */
export function rowPart(pic, row, box, ox) {
  const inner = [box[0] + 6, box[1], box[2] - 6, box[3]];
  const lead = textPart(pic, inner);
  if (lead !== inner) return lead;
  const text = row.children?.[0]?.children?.find((k) => k.role === "text");
  const start = text ? text.bounds[0] - ox - 2 : box[0];
  return start - box[0] > 20 ? [start, box[1], box[0] + box[2] - start, box[3]] : box;
}

/**
 * Fields holding more than one line of text, each with its box: the scroll node around the field
 * if there is one (a multi-line field scrolls its text inside a box), else the field's own
 * bounds. With the strip of a line's height just below the box, when no other node lies in it:
 * a box that does not clip draws its field's next line there.
 */
export function multilineFields(tree) {
  const out = [], all = [];
  (function walk(n, up) {
    all.push({ n, up });
    for (const c of n.children ?? []) walk(c, [...up, n]);
  })(tree, []);
  const meets = (a, b) => a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
  for (const { n: field, up } of all) {
    if (field.role !== "textbox" || !(field.value ?? "").includes("\n")) continue;
    const parent = up[up.length - 1];
    const box = parent?.role === "scroll" ? parent : field;
    const around = all.find((a) => a.n === box).up;
    const [x, y, w, h] = box.bounds;
    // From 2 pt below the box (clear of its edge and of a focus ring) for 14 pt: the cap height
    // and x-height of a 13 pt line that starts at the box's bottom edge, inside its side padding.
    const strip = [x + 4, y + h + 2, w - 8, 14];
    // Another node drawn there (not the box's ancestors, nor the box and what it holds) would
    // be ink too, and so would the edge of a window around it that ends there, over its shadow:
    // the strip is then not measured.
    const blocked = all.some(({ n: o, up: ou }) => o !== box && !around.includes(o) && !ou.includes(box) && meets(o.bounds, strip))
      || around.some(({ role, bounds: [, top, , height] }) => role === "window" && top + height < strip[1] + strip[3]);
    out.push({ box: box.bounds, field, lines: field.value.split("\n").length, strip: blocked ? null : strip });
  }
  return out;
}

export function checkFolder(dir) {
  const rows = [], failures = [];
  // Controls hidden by a declared viewport, or below the picture's end, not measured: printed in
  // the summary line.
  let hidden = 0, unpictured = 0;
  // The snapshot's scale (its index.json); pictures are in device pixels at that scale.
  const scale = JSON.parse(readFileSync(join(dir, "index.json"), "utf8")).scale ?? 2;
  for (const f of readdirSync(dir).filter((x) => x.endsWith(".tree.json")).sort()) {
    const slug = f.slice(0, -".tree.json".length);
    // The component library's entries (Foundations, Components, Patterns and the library's
    // fixtures in Lab), and the prototypes' screens built from it; the Tasks app's screens, the
    // other Lab entries and the code examples are not measured here.
    if (!/^(foundations|components|patterns|lab-fixtures|prototypes)-/.test(slug) || slug.startsWith("prototypes-tasks--")) continue;
    const proto = slug.startsWith("prototypes-");
    const tree = JSON.parse(readFileSync(join(dir, f), "utf8"));
    const [ox, oy] = tree.bounds;
    hidden += nodes(tree).hidden;
    for (const n of overflow(tree)) failures.push(`${slug}: ${n.role} "${n.label ?? n.id}" reaches outside the stage (${n.bounds.map(round).join(",")} in ${tree.bounds.map(round).join(",")})`);
    if (slug === "foundations-layout--control-sizes") {
      // Every control at every size of the scale in use is that scale's height (a checkbox or
      // radio row too), and a row's controls share one centre line.
      const byRow = {};
      (function walk(n) {
        const m = /^size-(small|regular|large)-(button|default|icon-label|icon|field|segments|checkbox|select|radio|switch)$/.exec(n.id ?? "");
        if (m) {
          const want = SCALE.sizes[m[1]].height, h = round(n.bounds[3]);
          if (Math.abs(h - want) > 0.01) failures.push(`control sizes: ${m[2]} at ${m[1]} is ${h} pt high, not ${want}`);
          (byRow[m[1]] ??= []).push({ what: m[2], mid: n.bounds[1] + n.bounds[3] / 2 });
          rows.push({ what: `size ${m[1]} ${m[2]}`, height: h });
        }
        for (const c of n.children ?? []) walk(c);
      })(tree);
      for (const s of CONTROL_SIZES) {
        const r = byRow[s] ?? [];
        if (r.length < 10) failures.push(`control sizes: ${r.length} controls found at ${s}, expected 10`);
        const mids = r.map((x) => x.mid);
        if (mids.length && Math.max(...mids) - Math.min(...mids) > 0.01) failures.push(`control sizes: the ${s} row's centre lines differ (${r.map((x) => `${x.what} ${round(x.mid)}`).join(", ")})`);
      }
    }
    for (const r of rowCentring(tree)) if (Math.abs(r.dy) > TOL.ring) failures.push(`${slug}: label "${r.label}" is ${r.dy} pt off the centre line of ${r.control}`);
    for (const mode of ["light", "dark"]) {
      const pic = readPng(join(dir, `${slug}.${mode}.png`), scale);
      // A multi-line field clips its text to its box: nothing is drawn in the line's height just
      // below the box (the growing text area at its most lines holds one line more than it shows,
      // T077). The growing area's entry must measure one such field.
      let pastMost = 0;
      for (const f of multilineFields(tree)) {
        if (!f.strip) continue;
        const strip = [f.strip[0] - ox, f.strip[1] - oy, f.strip[2], f.strip[3]];
        if (strip[1] + strip[3] > pic.h / scale) continue;
        if (f.lines > 5) pastMost++;
        // Against the stage's background, as the ring checks below take it.
        const i = ink(pic, strip, at(pic, 2, 2).slice(0, 3), 40);
        rows.push({ what: `${slug.replace(/^(components|prototypes)-/, "")} ${mode} textbox "${f.field.label ?? ""}" ${f.lines} lines, below its box`, below: i ? i.bounds.map(round) : null });
        if (i) failures.push(`${slug} ${mode}: the field "${f.field.label ?? ""}" with ${f.lines} lines draws below its box (ink at ${i.bounds.map(round).join(",")}, box ${f.box.map(round).join(",")})`);
      }
      if (slug === "components-text-area--text-area-growing" && !pastMost) failures.push(`${slug} ${mode}: no growing area past its most lines measured below its box`);
      // The focus-ring token is the accent at 50%: what is drawn is that mixed with what is under
      // it, taken here as the picture's background; for a control in a row, as the row's fill (below).
      const under = at(pic, 2, 2).slice(0, 3);
      const accent = mode === "light" ? [240, 177, 0] : [208, 135, 0];
      const ringOver = (behind) => accent.map((c, i) => Math.round((c + behind[i]) / 2));
      const ringColour = ringOver(under);
      if (slug === "foundations-focus--focus-ring") {
        // Every focusable control, forced focused, draws the one ring: same width, offset, colour.
        for (const n of nodes(tree)) {
          const box = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
          const what = `focus ${mode} ${n.role} "${n.label ?? ""}"`;
          // The ring is half transparent, so its colour depends on what it is drawn over. Most
          // rings sit outside the control, over what surrounds it (the stage, or a segmented
          // control's track); a segment's ring is inset, drawn over the segment's own fill. Each
          // is the accent mixed with the colour sampled there, for this control.
          const mid = Math.round((box[1] + box[3] / 2) * pic.scale);
          const outside = at(pic, Math.round((box[0] - 3) * pic.scale), mid).slice(0, 3);
          const inside = at(pic, Math.round((box[0] + 3) * pic.scale), mid).slice(0, 3);
          const over = (u) => accent.map((c, i) => Math.round((c + u[i]) / 2));
          let ringColour = over(outside), r = ringOf(pic, box, ringColour, outside);
          if (!r) { ringColour = over(inside); r = ringOf(pic, box, ringColour, outside); }
          if (!r) { failures.push(`${what}: no focus ring`); continue; }
          rows.push({ what, ring: r.widths, offsets: r.offsets, colour: r.colour });
          if (r.widths.some((w) => Math.abs(w - RING.width) > RING.tol)) failures.push(`${what}: ring ${r.widths.join(" / ")} pt, not ${RING.width}`);
          if (!r.inset && r.offsets.some((o) => o < 6 && Math.abs(o - RING.offset) > RING.tol)) failures.push(`${what}: ring offset ${r.offsets.join(" / ")} pt, not ${RING.offset}`);
          if (!r.colour || dist(r.colour, ringColour) > RING.colour) failures.push(`${what}: ring colour ${r.colour} is not the focus-ring colour ${ringColour}`);
        }
        continue;
      }
      // Fields that must place their text alike (a one-line growing text area beside a text input
      // of the same size, both labelled "Pair"): by row and height, the text's offset from the
      // box's centre is the same, to TOL.same.
      const pairs = {};
      const controls = nodes(tree);
      const covered = coveredRows(tree);
      for (const n of controls) {
        if (covered.has(n)) continue;
        const box = snapped([n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]], scale);
        // A picture is a screen's height at most: what an entry holds below that was never drawn,
        // so it has no pixel to read (T372: a window taller than a picture).
        if ((box[1] + box[3]) * pic.scale > pic.h) { unpictured++; continue; }
        const what = `${slug.replace(/^(components|prototypes)-/, "")} ${mode} ${n.role} "${n.label ?? ""}"${n.id ? ` #${n.id}` : ""} @${box.map(round).join(",")}`;
        const row = { what };
        // A prototype's fields and rows hold real content (file names with descenders in every
        // cell, a search typed with no descender), which tips an ink band: their text placement is
        // the components' own, measured on the components' entries with chosen labels and by
        // test/cap-centring.mjs from the font's metrics. The rest is measured here as there.
        const content = proto && (n.role === "textbox" || n.role === "row" || n.role === "option");
        // A trigger whose popup is open is measured closed in its own entry: the popup's edge and
        // shadow, 2 pt away, fall inside the box the label is measured in.
        if ((n.states ?? []).includes("expanded")) continue;
        // Text buttons and segments: a label (wider than tall); icon buttons: square.
        const square = Math.abs(box[2] - box[3]) < 0.5;
        // A table row's chevron (T1661) is an icon button too, 20 pt wide and the row's height: read
        // as a label, only a sliver of its middle was measured, which for one that points down is its
        // point alone.
        const isChevron = !!n.id?.endsWith("-disclosure");
        if (n.role === "button" && !square && !isChevron && box[3] <= 32) {
          // After a leading icon, only the label is measured (textPart), as in a field.
          // A popup's trigger (collapsed or expanded) ends in a chevron, measured apart.
          const part = textPart(pic, box, (n.states ?? []).includes("collapsed"));
          const c = labelCentring(pic, part, part === box ? Math.min(box[3] / 2, 8) : 1);
          if (c) {
            row.label = c;
            if (Math.abs(c.dy) > TEXT_TOL[scale]) failures.push(`${what}: label ${c.dy} pt off centre vertically`);
          }
        } else if (content) {
          // (see above)
        } else if (n.role === "textbox" && box[3] <= 32) {
          // A single-line field: its text (value or placeholder) centred vertically, like a label.
          // Only the left part is measured, away from a trailing button in the field.
          // After a leading icon the region starts mid-gap, away from the rounded corner: no inset.
          // An invalid field's coloured border would count as ink: measure inside it.
          const bad = JSON.stringify(n.states ?? []).includes("invalid") ? 1.5 : 0;
          const field = [box[0] + bad, box[1] + bad, Math.min(box[2], 110) - 2 * bad, box[3] - 2 * bad];
          const part = textPart(pic, field);
          const c = labelCentring(pic, part, part === field ? Math.min(box[3] / 2, 8) : 1);
          if (c) {
            row.label = c;
            // The renderer draws a placeholder about 0.3 pt higher than a value in the same field
            // (a renderer matter, reported); an empty field is held to that offset, not hidden by it.
            const want = n.value ? 0 : -0.3;
            if (Math.abs(c.dy - want) > TEXT_TOL[scale]) failures.push(`${what}: text ${c.dy} pt off centre vertically`);
          }
          if (n.label === "Pair") (pairs[`${round(box[1])},${round(box[3])}`] ??= []).push({ what, dy: c ? c.dy : null });
        } else if ((n.role === "row" || n.role === "option") && box[3] <= 28 && box[2] > box[3]
          // Rows built ahead of the scroll position (overscan) lie outside the picture.
          && box[0] >= 0 && box[1] >= 0 && box[0] + box[2] <= pic.w / scale && box[1] + box[3] <= pic.h / scale) {
          // A table's row and its header (all their cells together, so one word's descender does
          // not tip the band), a one-line list row: the text centred vertically
          // in its row (its icon is left out by rowPart).
          // A header row is measured in the 27 pt above its hairline, 2 pt in from its top and
          // bottom and 4 from its sides, clear of a keyboard focus ring drawn inside the table.
          const header = (n.children ?? []).some((k) => k.role === "columnheader");
          const part = header ? [box[0], box[1] + 2, box[2], box[3] - 5] : rowPart(pic, n, box, ox);
          const c = labelCentring(pic, part, header ? 4 : part === box ? 2 : 1);
          if (c) {
            row.label = c;
            if (Math.abs(c.dy) > TEXT_TOL[scale]) failures.push(`${what}: text ${c.dy} pt off centre vertically`);
          }
        } else if (n.role === "slider" && box[3] < 30) {
          // The library's slider: a 4 pt track under a knob, never 30 pt tall. A taller slider is
          // a level bar drawn as one thick track with no knob of the library's (the Control
          // Center's brightness and volume, T203), not held to these.
          const c = sliderCentring(pic, box);
          if (c) {
            row.track = c;
            if (Math.abs(c.dy) > TOL.centre) failures.push(`${what}: knob ${c.dy} pt off the track's centre line`);
            if (c.rows !== 4 * scale) failures.push(`${what}: track ${c.rows / scale} pt thick, not 4`);
          }
        } else if (n.role === "button" && (square || isChevron)) {
          const c = glyphCentring(pic, box);
          if (c) {
            row.glyph = c;
            if (SYMMETRIC.has(n.label) && (Math.abs(c.dx) > TOL.centre || Math.abs(c.dy) > TOL.centre)) failures.push(`${what}: icon off centre by ${c.dx}, ${c.dy} pt`);
            // A chevron is symmetric about the axis it points along, and centred on both.
            if (isChevron && (Math.abs(c.dx) > TOL.sides || Math.abs(c.dy) > TOL.sides)) failures.push(`${what}: chevron off centre by ${c.dx}, ${c.dy} pt`);
          }
        }
        // A slider knob's half-transparent ring lies over the knob's own drop shadow (below) and
        // the track (at the sides), so the colour the width is read from changes by side: read
        // 1.3 to 2 pt where it is drawn 2 pt all round (magnified, both modes, scale 1 and 2).
        // A borderless control on a fill of the ring's own colour (a row's action on a row drawn
        // in a tint of the accent, T127) is on that fill, not inside a ring: its inside, 2 pt in
        // from its start edge, reads as the ring's colour, which a control's own fill never does.
        // In a row, the ring is over the row's fill, which on a selected row is close enough to the
        // ring over the background to be counted as more of it (the name edited in a table, T754).
        const inRow = controls.rowOf.get(n)?.bounds;
        const ground = inRow ? besideIn(pic, [inRow[0] - ox, inRow[1] - oy, inRow[2], inRow[3]], box) : under;
        const ringColour = ringOver(ground);
        const [ix0, iy0, , iy1] = devBox(pic, box);
        const onRingFill = dist(at(pic, ix0 + 2 * scale, Math.round((iy0 + iy1) / 2)), ringColour) <= 60;
        // On a row in the accent, the ring, the accent at half strength, is the row's own color: there
        // is nothing to measure, and the row itself says where the focus is (T642).
        const isRingUnseen = dist(ground, ringColour) <= 4;
        const ring = n.role === "slider" || onRingFill || isRingUnseen ? null : ringWidths(pic, box, ringColour);
        if (ring) {
          row.ring = ring;
          if (Math.max(...ring) - Math.min(...ring) > TOL.ring) failures.push(`${what}: ring uneven ${ring.join(" / ")}`);
        }
        rows.push(row);
      }
      for (const [at, ps] of Object.entries(pairs)) {
        const dys = ps.map((x) => x.dy);
        if (ps.length < 2 || dys.includes(null) || Math.max(...dys) - Math.min(...dys) > TOL.same)
          failures.push(`${slug} ${mode}: the paired fields at ${at} place their text differently (${ps.map((x) => `${x.what.split(" @")[0].split(" ").slice(-1)} @${x.what.split(" @")[1]} dy ${x.dy}`).join(", ")})`);
      }
    }
  }
  // Measured and printed, not held, each for the reason given (to fix, then remove from here).
  const held = [], notes = [];
  for (const f of failures) (NOT_HELD.find(([re]) => re.test(f)) ? notes : held).push(f);
  return { rows, failures: held, notes, hidden, unpictured };
}

if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split("/").pop())) {
  const { rows, failures, notes, hidden, unpictured } = checkFolder(process.argv[2]);
  for (const r of rows) {
    const parts = [];
    if (r.label) parts.push(`label dy ${r.label.dy} sides ${r.label.left}/${r.label.right}`);
    if (r.glyph) parts.push(`icon ${r.glyph.dx},${r.glyph.dy}`);
    if (r.ring) parts.push(`ring ${r.ring.join("/")}`);
    if (r.track) parts.push(`track dy ${r.track.dy} rows ${r.track.rows}`);
    if ("below" in r) parts.push(r.below ? `ink below its box at ${r.below.join(",")}` : "nothing below its box");
    if (parts.length) console.log(`${r.what}: ${parts.join("; ")}`);
  }
  if (notes.length) console.log(`\n${notes.length} measured, not held:\n  ${notes.join("\n  ")}\n  (why: ${NOT_HELD.map(([re, why]) => `${re}: ${why}`).join("; ")})`);
  const skipped = `${hidden} control${hidden === 1 ? "" : "s"} hidden by a declared viewport and ${unpictured} below a picture's end, not measured`;
  console.log(failures.length ? `\n${failures.length} failures (${skipped}):\n  ${failures.join("\n  ")}` : `\nall checks pass (${skipped})`);
  // One line per failure that starts with FAIL, as the other suites print, so that summaries
  // (tests/ci/summary.py, tools/ci status) show them: checks.<entry>: what failed.
  for (const f of failures) console.log(`FAIL checks.${f.split(/[ :]/)[0]}: ${f}`);
  // Not process.exit(): the script leaves no handle open (process.getActiveResourcesInfo() is
  // empty here), so it ends by itself, through Node's orderly teardown. process.exit() tears
  // down abruptly while V8's worker threads still run, and on the loaded build machine it hung
  // there for good more than once (the main thread in futex_wait after the last line printed).
  process.exitCode = failures.length ? 1 : 0;
}
