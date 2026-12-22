// Controls on a window's material (T185; src/material-context.ts), from the prototypes' snapshot
// of "Buttons on a material: solid and raised (try)" (apps/prototypes/materials):
//
//   node packages/components/test/material-buttons.mjs <prototypes snapshot folder> [scale]
//
// The entry draws one row of controls in every state on the #e5e5e5 chrome (#181818 in dark), on
// the material, and the same row off it ("off", on #ececec), in today's look. Measured on the
// pixels, at the regular size, against the material-control tokens (design/theme.css) laid over
// the row's own background, read from the picture:
//
//   - the fill of the light text button, the icon button (filled and bare) and the joined buttons
//     (the first member's part) at rest, pressed, on, open, disabled (the whole control faded by
//     opacity-disabled: 40% in light, 65% in dark) and with keyboard focus; within 3 levels;
//   - in dark, pressed brighter than rest, by 15 levels at least (a press brightens in dark);
//   - in light, a shadow under each control at rest: the first device pixel under its bottom
//     edge 6 levels darker than the background at least;
//   - in light, the segmented control's selected segment: the first device pixel under its bottom
//     edge, on the track, 8 levels darker than the track at least (the short shadow; shadow-xs
//     at 5% darkens it by a few);
//   - in dark, the segmented control's track and its selected segment's fill, and no dark ring:
//     the first device pixel outside each control's start edge, at mid-height, keeps 80% of the
//     background's level (shadow-xs's ring, 0.5 pt of black at 60%, leaves 40%).
//
// Each check is also run on the "off" row, in today's look, which must fail it: a check that today's
// look passes sees nothing, and fails here as "blind". Two are checked on the material row only,
// as today's look passes them too: the ring of the buttons, which today's buttons do not draw
// either (the ring was the first trial's and the segment's, shadow-xs's; the segment's ring, which
// today's look draws, keeps the blind test), and a press brightening in dark, as today's fills do. The prototypes are drawn at scale 2 only (snapshots.sh).
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at, dominant } from "./picture.mjs";

const [dir, scaleArg = "2"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const file = readdirSync(dir).find((f) => /buttons-on-a-material-solid-and-raised-try\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL material-buttons.found: no "Buttons on a material" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = new Map();
(function walk(n) {
  if (n.id) byId.set(n.id, n.bounds);
  for (const c of n.children ?? []) walk(c);
})(tree);

// The material-control tokens: opaque levels in light, white at an opacity in dark.
const TOKENS = {
  light: { rest: 255, pressed: 230, onPressed: 217, segment: 255 },
  dark: { rest: 0.25, pressed: 0.35, onPressed: 0.45, segment: 0.2 },
};
const DISABLED = { light: 0.4, dark: 0.65 };
// A joined member's own press over the shape: fill-3 in light (black 10%), fill-2 in dark (white 12%).
const MEMBER = { light: { k: 0, a: 0.1 }, dark: { k: 255, a: 0.12 } };
const over = (bg, top, a) => bg + (top - bg) * a;
const level = (c) => (c[0] + c[1] + c[2]) / 3;

const STATES = ["rest", "pressed", "on", "open", "disabled", "focus"];
const KINDS = ["edit", "icon", "bare", "joined"];

for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
  const box = (id) => {
    const b = byId.get(id);
    return b && [b[0] - ox, b[1] - oy, b[2], b[3]];
  };
  // The level of the device pixel at a point (points, the picture's own coordinates).
  const px = (x, y) => { const [dx, dy] = devBox(pic, [x, y, 0, 0]); return level(at(pic, dx, dy)); };
  // The row's background: a box at its start, clear of its controls (the row pads 16 pt).
  const background = (row) => {
    const [x, y, , h] = box(`bom-row-${row}`);
    return level(dominant(pic, [x + 3, y + h / 2 - 3, 8, 6]));
  };

  const fill = ([x, y, w], kind) => level(dominant(pic, [(kind === "joined" ? x + w / 4 : x + w / 2) - 0.5, y + 2.5, 1, 1]));

  // What a control on the material draws, over the row's background `bg`.
  const want = (kind, state, bg) => {
    const t = TOKENS[mode];
    const solid = (v) => (mode === "light" ? t[v] : over(bg, 255, t[v]));
    const rest = solid("rest");
    // A joined member fades its ink only: the shape stays whole (joinedButtons.tsx).
    if (state === "disabled") return kind === "joined" ? rest : over(bg, rest, DISABLED[mode]);
    if (state === "rest" || state === "focus" || (state === "on" && kind === "edit")) return rest;
    if (kind === "joined") return over(rest, MEMBER[mode].k, MEMBER[mode].a);
    return solid("pressed");
  };

  // One measure on a row: [what it measured, whether it is right].
  const measures = (row) => {
    const bg = background(row), out = [];
    for (const state of STATES) for (const kind of KINDS) {
      const b = box(`bom-${row}-${state}-${kind}`);
      if (!b) { out.push({ name: `${kind}.${state}`, ok: false, detail: "not found" }); continue; }
      const [x, y, w, h] = b;
      // Clear of the glyph and the label (they start 4 pt down), of the top edge (0.5 pt) and of
      // a joined member's focus ring, drawn 2 pt inside it.
      const got = fill(b, kind);
      const wanted = want(kind, state, bg);
      out.push({ name: `${kind}.${state}.fill`, ok: Math.abs(got - wanted) <= 3, detail: `${got.toFixed(1)}, wanted ${wanted.toFixed(1)} (background ${bg.toFixed(1)})` });
      if (state === "pressed" && mode === "dark") {
        const atRest = fill(box(`bom-${row}-rest-${kind}`), kind);
        out.push({ name: `${kind}.pressed-brighter`, ok: got - atRest >= 15, isBlindAllowed: true, detail: `pressed ${got.toFixed(1)}, rest ${atRest.toFixed(1)}` });
      }
      if (state === "rest" && mode === "light") {
        const under = px(x + w / 2, y + h + 0.1);
        out.push({ name: `${kind}.shadow`, ok: bg - under >= 6, detail: `${under.toFixed(1)} under the edge, background ${bg.toFixed(1)}` });
      }
      if (state === "rest" && mode === "dark") {
        const side = px(x - 1 / scale, y + h / 2);
        out.push({ name: `${kind}.no-ring`, ok: side >= 0.8 * bg, isBlindAllowed: true, detail: `${side.toFixed(1)} outside the edge, background ${bg.toFixed(1)}` });
      }
    }
    if (mode === "light") {
      const track = box(`bom-${row}-segmented`), seg = box(`bom-${row}-segmented-list`);
      if (!track || !seg) { out.push({ name: "segmented", ok: false, detail: "not found" }); return out; }
      // The track beside the segment, at the same height, and the pixel under the segment's edge.
      const trackLevel = px(seg[0] - 1, seg[1] + seg[3] + 0.1), under = px(seg[0] + seg[2] / 2, seg[1] + seg[3] + 0.1);
      out.push({ name: "segmented.shadow", ok: trackLevel - under >= 8, detail: `${under.toFixed(1)} under the edge, the track ${trackLevel.toFixed(1)}` });
    }
    if (mode === "dark") {
      const track = box(`bom-${row}-segmented`), seg = box(`bom-${row}-segmented-list`);
      if (!track || !seg) { out.push({ name: "segmented", ok: false, detail: "not found" }); return out; }
      const trackLevel = level(dominant(pic, [track[0] + 0.5, track[1] + track[3] / 2 - 2, 1, 4]));
      const trackWant = over(bg, 255, TOKENS.dark.rest);
      out.push({ name: "segmented.track", ok: Math.abs(trackLevel - trackWant) <= 3, detail: `${trackLevel.toFixed(1)}, wanted ${trackWant.toFixed(1)}` });
      const segLevel = level(dominant(pic, [seg[0] + seg[2] / 2 - 0.5, seg[1] + 1.5, 1, 1]));
      const segWant = over(trackWant, 255, TOKENS.dark.segment);
      out.push({ name: "segmented.selected", ok: Math.abs(segLevel - segWant) <= 3, detail: `${segLevel.toFixed(1)}, wanted ${segWant.toFixed(1)}` });
      // In the 2 pt gap before the selected segment: its first device pixel against the gap's far side.
      const side = px(seg[0] - 1 / scale, seg[1] + seg[3] / 2), gap = px(seg[0] - 1.5, seg[1] + seg[3] / 2);
      out.push({ name: "segmented.no-ring", ok: side >= 0.8 * gap, detail: `${side.toFixed(1)} outside the edge, the gap ${gap.toFixed(1)}` });
    }
    return out;
  };

  const today = new Map(measures("off").map((m) => [m.name, m]));
  for (const m of measures("e5")) {
    check(`material-buttons.${m.name}.${mode}`, m.ok, m.detail);
    if (m.isBlindAllowed) continue;
    const t = today.get(m.name);
    check(`material-buttons.${m.name}.${mode}.blind`, !!t && !t.ok, t ? `today's look: ${t.detail}` : "not measured on today's look");
  }
}
// Not process.exit(): see toolbar-size.mjs.
process.exitCode = failed;
