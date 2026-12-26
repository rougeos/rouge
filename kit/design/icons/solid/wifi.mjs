// Our own Wi-Fi: the drawing the owner approved in the menu bar's round (T430), its signal levels
// and its off form (T676), written to ../overrides/<name>.solid.svg.
//
//   node kit/design/icons/solid/wifi.mjs
//
// A fan: a wedge and two bands on one center, all on the same angle either side of straight up, as
// filled shapes on the 24 unit grid. The wedge's corners are rounded at 0.9; each band ends in a
// half circle, as a stroke's round cap. It is centered, top to bottom, on the filled speaker's
// middle, 12.0 (its body runs from 2.69 to 21.31).
//
// The owner's words behind the numbers, 2026-12-22: "Let's try a filled icon for sound, and a
// thicker icon for Wifi (with only 3 bands)."; "Have the wifi icon be just a little less tall. Take
// the height from the lower band, which shouldn't be that much taller than the others." (the wedge
// was 7, reaching 19); "Make it a little wider." (the 38 degrees keep the width of 33 degrees at a
// reach of 19: 0.8 to 23.2 with the round ends); "It's a little too low. Center it vs the sound."
//
// The levels keep Lucide's names: wifi-high has the wedge and the first band lit, wifi-low the
// wedge, wifi-zero nothing; the parts that are not lit are the icon's faint layer (`opacity` in the
// SVG). wifi-off is the whole fan under the set's slash (Lucide's, from 2 2 to 22 22, 2 wide), with
// the twins' knock gap of 1.5 above it; below it the bands run into the slash. A gap on both sides
// left three loose dots there, which at 16 px no longer read as a fan (tried at scale 1, T676).
//
// Plain arithmetic, no path library: the drawing's arcs are written as arcs, to the third decimal,
// and the slash's gap is cut by intersecting them with its edge.
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const SPEAKER_MIDDLE = (2.692 + 21.311) / 2;
const ROUND = 0.9;
const DEGREES = 38;
const BAND = 3.6;
const GAP = 2.4;
const WEDGE = 5;

const SLASH = 2;
const KNOCK = 1.5; // as the filled twins' (lucide-filled/twins.mjs)
/** How strong the parts that are not lit are drawn. */
const FAINT = 0.3;

const { PI, SQRT2, sin, cos } = Math;

// ------------------------------------------------------------------ outlines
//
// A closed outline is a list of segments, each from where the last one ended: a line, or an arc
// about a center between two angles. Angles are clockwise from straight up.

const on = (c, r, a) => ({ x: c.x + r * sin(a), y: c.y - r * cos(a) });
const arc = (c, r, from, to) => ({ kind: "arc", c, r, from, to, start: on(c, r, from), end: on(c, r, to) });
const line = (start, end) => ({ kind: "line", start, end });

const half = DEGREES * PI / 180;
// From the top of the outer band, `reach` above the fan's center, to the rounded point's lowest
// edge, ROUND below the center of its rounding, which is ROUND / sin above the fan's center.
const reach = WEDGE + 2 * GAP + 2 * BAND;
const center = { x: 12, y: SPEAKER_MIDDLE + (reach + ROUND / sin(half) - ROUND) / 2 };

/** A band whose middle is `mid` from the fan's center. */
function band(mid) {
  const h = BAND / 2;
  return [
    arc(center, mid + h, -half, half),
    arc(on(center, mid, half), h, half, half + PI),
    arc(center, mid - h, half, -half),
    arc(on(center, mid, -half), h, PI - half, 2 * PI - half),
  ];
}

/** The wedge: a smaller sector, moved up so that its sides are ROUND inside the wedge's, grown by
 *  ROUND all round. */
function wedge() {
  const tip = { x: center.x, y: center.y - ROUND / sin(half) };
  const r = WEDGE - ROUND - ROUND / sin(half);
  const left = arc(on(tip, r, -half), ROUND, -PI / 2 - half, -half);
  const right = arc(on(tip, r, half), ROUND, half, PI / 2 + half);
  const point = arc(tip, ROUND, PI / 2 + half, 3 * PI / 2 - half);
  return [line(point.end, left.start), left, arc(tip, r + ROUND, -half, half), right, line(right.end, point.start), point];
}

// ------------------------------------------------------------------ cutting

const at = (s, t) => (s.kind === "arc" ? on(s.c, s.r, s.from + (s.to - s.from) * t) : { x: s.start.x + (s.end.x - s.start.x) * t, y: s.start.y + (s.end.y - s.start.y) * t });
const part = (s, t0, t1) => (s.kind === "arc" ? arc(s.c, s.r, s.from + (s.to - s.from) * t0, s.from + (s.to - s.from) * t1) : line(at(s, t0), at(s, t1)));

/** The part of `outline` where `n . p >= k` (`n` a unit vector), as closed outlines. */
function beyond(outline, n, k) {
  const side = (p) => n.x * p.x + n.y * p.y - k;
  const chains = [];
  let open;
  let hasCrossing = false;
  for (const s of outline) {
    const ts = [];
    if (s.kind === "line") ts.push(side(s.start) / (side(s.start) - side(s.end)));
    else {
      // side(on(c, r, a)) = side(c) + r cos(a - phi), with phi the direction of n.
      const phi = Math.atan2(n.x, -n.y), c = -side(s.c) / s.r;
      if (Math.abs(c) < 1) for (const a of [phi + Math.acos(c), phi - Math.acos(c)]) for (const turn of [-1, 0, 1, 2]) ts.push((a + turn * 2 * PI - s.from) / (s.to - s.from));
    }
    const cuts = [0, ...ts.filter((t) => t > 1e-9 && t < 1 - 1e-9).sort((a, b) => a - b), 1];
    hasCrossing ||= cuts.length > 2;
    for (let i = 1; i < cuts.length; i++) {
      if (side(at(s, (cuts[i - 1] + cuts[i]) / 2)) < 0) { open = undefined; continue; }
      if (!open) chains.push(open = []);
      open.push(part(s, cuts[i - 1], cuts[i]));
    }
  }
  if (!hasCrossing) return chains;
  // The outline may start inside: its last chain then runs on into its first.
  const [first, last] = [chains[0], chains.at(-1)];
  if (first !== last && Math.abs(side(first[0].start)) > 1e-6) { first.unshift(...last); chains.pop(); }
  // Along the cutting line the inside is between the first and second crossing, the third and
  // fourth, and so on: each chain's end is joined to the crossing it is paired with.
  const along = (p) => n.y * p.x - n.x * p.y;
  const ends = chains.flatMap((c) => [{ c, t: along(c[0].start) }, { c, t: along(c.at(-1).end), isEnd: true }]).sort((a, b) => a.t - b.t);
  const next = new Map(ends.flatMap((e, i) => (e.isEnd ? [[e.c, ends[i ^ 1].c]] : [])));
  const out = [];
  const left = new Set(chains);
  for (const c of chains) {
    if (!left.has(c)) continue;
    const whole = [];
    for (let k2 = c; left.delete(k2); k2 = next.get(k2)) whole.push(...k2, line(k2.at(-1).end, next.get(k2)[0].start));
    out.push(whole.slice(0, -1)); // Z draws the last line
  }
  return out;
}

// ------------------------------------------------------------------ writing

const num = (v) => String(Math.round(v * 1000) / 1000);
const point = (p) => `${num(p.x)} ${num(p.y)}`;
const path = (outline) => `M${point(outline[0].start)}` + outline.map((s) => (s.kind === "line"
  ? `L${point(s.end)}`
  : `A${num(s.r)} ${num(s.r)} 0 ${Math.abs(s.to - s.from) > PI + 1e-9 ? 1 : 0} ${s.to > s.from ? 1 : 0} ${point(s.end)}`)).join("") + "Z";

const parts = [wedge(), band(WEDGE + GAP + BAND / 2), band(WEDGE + 2 * GAP + 1.5 * BAND)];

const n = { x: 1 / SQRT2, y: -1 / SQRT2 }; // across the slash, up and to the right
// Below, up to the slash's middle: under it, and wound the same way, so the two draw as one.
const cutParts = parts.flatMap((p) => [...beyond(p, n, SLASH / 2 + KNOCK), ...beyond(p, { x: -n.x, y: -n.y }, 0)]);
const slash = (() => {
  const [a, b, r, q] = [{ x: 2, y: 2 }, { x: 22, y: 22 }, SLASH / 2, PI / 4];
  const [start, end] = [arc(a, r, -3 * q, q), arc(b, r, q, 5 * q)];
  return [start, line(start.end, end.start), end];
})();

const element = (outlines, extra = "") => (outlines.length ? `<path fill="currentColor"${extra} d="${outlines.map(path).join("")}"/>` : "");
const drawings = {
  "wifi": [parts, []],
  "wifi-high": [parts.slice(0, 2), parts.slice(2)],
  "wifi-low": [parts.slice(0, 1), parts.slice(1)],
  "wifi-zero": [[], parts],
  "wifi-off": [[...cutParts, slash], []],
};
const folder = join(dirname(fileURLToPath(import.meta.url)), "..", "overrides");
for (const [name, [lit, faint]] of Object.entries(drawings)) {
  writeFileSync(join(folder, `${name}.solid.svg`), `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">${element(lit)}${element(faint, ` opacity="${FAINT}"`)}</svg>\n`);
}
