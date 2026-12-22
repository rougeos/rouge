// The unified window layout on drawn pixels (T015; windowFrame.tsx, windowContent.tsx), from the snapshots of the
// prototypes' "window layout (compare)" entries (Files and Messages, each unified beside divided):
//
//   node test/window-layout.mjs <snapshot folder> [scale]
//
// For each window, light and dark:
// - the content card is inset 8 pt from the window's right and bottom edges (unified), or meets
//   them (divided); Messages' unified card runs to the window's top, inset 8 pt there too (T128);
// - unified, there is no line under the toolbar (the column over the sidebar is one colour across
//   the bar's bottom edge) and none beside the sidebar (the strip just left of the card is the
//   window's background), and the toolbar, the sidebar and the gap round the card are one
//   background;
// - unified, the card's corners are rounded: the card's outermost corner pixels show the window's
//   background, the card's own colour 12 pt in;
// - divided, the line under the toolbar is there (so the checks can see a line).
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
const BAR = 44;     // the toolbar's height: its large controls (28) and the toolbar inset (8) above and below (window-context.ts)
const INSET = 8;    // the card's inset
const NEAR = 3;     // colour tolerance, per channel
const SEARCH_LARGE = 28; // the large control size's height (scale.ts, CONTROL_SIZES)

const files = readdirSync(dir).filter((f) => /window-layout-compare\.tree\.json$/.test(f));
if (files.length < 2) { console.log(`FAIL window-layout.found: ${files.length} of the 2 "window layout (compare)" entries in ${dir}`); process.exit(1); }

for (const file of files) {
  const slug = file.replace(/\.tree\.json$/, "");
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const [ox, oy] = tree.bounds;
  const byId = {};
  (function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);
  const app = /files/.test(slug) ? "files" : "messages";
  for (const mode of ["light", "dark"]) {
    const pic = readPng(join(dir, `${slug}.${mode}.png`), scale);
    // The colour at a point (points, relative to the entry).
    const px = (x, y) => { const [dx, dy] = devBox(pic, [x - ox, y - oy, 0, 0]); return at(pic, Math.min(dx, pic.w - 1), Math.min(dy, pic.h - 1)).slice(0, 3); };
    for (const layout of ["unified", "divided"]) {
      const id = `${app}-${layout}`, name = `window-layout.${id}.${mode}`;
      // The sidebar (Files) or the conversation list (Messages) is the one thing in the tree that
      // shows where the content starts; the content's own box has no role, so it is not in the
      // tree, and its right and bottom edges are found on the pixels.
      const win = byId[id], side = byId[app === "files" ? `${id}-sidebar` : `${id}-list`];
      if (!win || !side) { check(`${name}.found`, false, "the window or its sidebar not in the tree"); continue; }
      const [wx, wy, ww, wh] = win.bounds;
      // Messages' search field at the large control size (owner, T158), its height as drawn.
      if (app === "messages") {
        const search = byId[`${id}-search`];
        check(`${name}.search-large`, !!search && Math.abs(search.bounds[3] - SEARCH_LARGE) < 0.5,
          `the search field ${search ? search.bounds[3] : "missing"} tall; wanted ${SEARCH_LARGE} (the large control size)`);
        // Where New Message shows (unified): the lights, the button and the header's name on one
        // centre line, and as much room under the button to the search field as above it to the
        // window's top (owner, T163).
        const close = byId[`${id}-close`], compose = byId[`${id}-compose`], title = byId[`${id}-header-title`];
        if (layout === "unified") {
          const mid = (n) => n ? n.bounds[1] + n.bounds[3] / 2 : NaN;
          const mids = [close, compose, title].map(mid);
          check(`${name}.one-centre-line`, mids.every(Number.isFinite) && Math.max(...mids) - Math.min(...mids) <= 0.5,
            `the centres of the lights, New Message and the name at ${mids.map((v) => Math.round(v * 100) / 100).join(", ")}`);
          const above = compose ? compose.bounds[1] - wy : NaN, below = compose && search ? search.bounds[1] - (compose.bounds[1] + compose.bounds[3]) : NaN;
          check(`${name}.even-space-round-compose`, Math.abs(above - below) <= 0.5, `${above} above New Message, ${below} under it to the search field`);
        }
      }
      const bg = px(wx + ww - 4, wy + BAR / 2);   // the bar, right of its last control: the window's background
      const step = 1 / scale;
      // From the second device pixel in (the first holds the frame's hairline ring).
      const first = 2 * step;
      const scan = (from, dx, dy) => { let d = first; while (d < 40 && dist(px(from[0] + dx * d, from[1] + dy * d), bg) <= NEAR) d += step; return d; };
      const midY = wy + BAR + (wh - BAR) / 2;
      const right = scan([wx + ww, midY], -1, 0);
      const cx = side.bounds[0] + side.bounds[2];
      const bottom = scan([(cx + wx + ww) / 2, wy + wh], 0, -1);
      // The card's top: under the bar, or (Messages, unified) at the window's top, under nothing
      // but the bar's empty part, so found on the pixels down its middle (T128).
      const toTop = app === "messages" && layout === "unified";
      const top = toTop ? scan([(cx + wx + ww) / 2, wy], 0, 1) : null;
      const cy = toTop ? wy + top : wy + BAR;
      if (toTop) check(`${name}.content-to-the-top`, Math.abs(top - INSET) <= step, `the card's first pixel ${top} down from the window's top edge; wanted ${INSET}`);
      const cw = wx + ww - right - cx, ch = wy + wh - bottom - cy;
      const want = layout === "unified" ? INSET : first;
      // The card's hairline (line-1, drawn on the card inside its edge) can be the window's own
      // tone: black 10% over the white card is #e5e5e5, the light chrome since T185. The card's
      // first pixel that shows is then one device pixel further in.
      const card = px(wx + ww - right - 2 * step, midY);
      const ring = mode === "light" ? card.map((v) => v * 0.9) : card.map((v) => v + (255 - v) * 0.1);
      const hidden = layout === "unified" && dist(ring, bg) <= NEAR ? step : 0;
      check(`${name}.inset`, Math.abs(right - hidden - want) <= step && Math.abs(bottom - hidden - want) <= step,
        `the content's first pixel ${right} in from the right edge and ${bottom} from the bottom; wanted ${want}${hidden ? ` and a device pixel more, the card's hairline being the window's tone (${ring.map(Math.round)} on ${bg})` : ""} (${first}: the first pixel looked at)`);

      // Under the toolbar, over the sidebar: one colour across the bar's bottom edge, or a line.
      // Where Messages' search field starts right at the bar's bottom (under New Message, T163),
      // the edge is read between the window's edge and the field, which would read as a line.
      const field = app === "messages" && layout === "unified" ? byId[`${id}-search`] : undefined;
      const sx = field && field.bounds[1] - (wy + BAR) < 2 ? (wx + field.bounds[0]) / 2 + 1 : wx + Math.min(60, (cx - wx) / 2);
      const above = px(sx, wy + BAR - 3), edge = [px(sx, wy + BAR - 1), px(sx, wy + BAR), px(sx, wy + BAR + 1)];
      const line = Math.max(...edge.map((c) => dist(c, above)));
      if (layout === "divided") { check(`${name}.toolbar-line`, line > NEAR, `the bar's bottom edge differs from the bar by ${line}`); continue; }
      check(`${name}.no-toolbar-line`, line <= NEAR, `the bar's bottom edge differs from the bar by ${line}`);

      // One background: the bar (right of its controls), the gap right of the card and under it.
      const gap = px(wx + ww - INSET / 2, cy + ch / 2);
      const bar = bg, under = px(cx + cw / 2, wy + wh - INSET / 2);
      check(`${name}.one-background`, dist(bar, gap) <= NEAR && dist(under, gap) <= NEAR, `bar ${bar}, right gap ${gap}, bottom gap ${under}`);

      // For the record: the contrast of the card's edge, the card against the background.
      const lum = (c) => { const l = c.map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]; };
      const inside = px(cx + cw - 4, cy + ch / 2), [hi, lo] = [lum(inside), lum(gap)].sort((a, b) => b - a);
      console.log(`INFO ${name}.card-edge: card ${inside} on ${gap}, ${((hi + 0.05) / (lo + 0.05)).toFixed(2)}:1`);

      // Beside the sidebar: the strip just left of the card is the background at most heights.
      let same = 0, n = 0;
      for (let y = cy + 12; y < cy + ch - 12; y += 4, n++) if (dist(px(cx - 1.5, y), gap) <= NEAR) same++;
      check(`${name}.no-sidebar-line`, same >= n * 0.8, `${same} of ${n} points just left of the card are the background`);

      // The card's corners: the background at the outermost pixel, the card 12 in. In light the
      // card and the chrome are one white (the chrome is the material made opaque, T061): there
      // the card is drawn by its hairline alone (its edge, found above), and only the corners
      // are held.
      const d = 0.5 / scale;
      const corners = [[cx + d, cy + d], [cx + cw - d, cy + d], [cx + d, cy + ch - d], [cx + cw - d, cy + ch - d]];
      const out = corners.map(([x, y]) => dist(px(x, y), gap));
      const isOneTone = dist(inside, gap) <= NEAR, side12 = dist(px(cx + cw - 12, cy + ch / 2), gap);
      check(`${name}.rounded-card`, out.every((v) => v <= NEAR * 2) && (isOneTone || side12 > NEAR),
        `corner pixels differ from the background by ${out.join(", ")}; the card's side 12 in by ${side12}${isOneTone ? " (the card is the background's tone: its edge is the hairline)" : ""}`);
    }
  }
}
// Not process.exit(): it tears the process down while the engine's own threads are still at work,
// and now and then (4 runs in 40 here, on both architectures) the process then never ends. The
// script leaves no handle open, so it ends by itself (see checks.mjs).
process.exitCode = failed;
