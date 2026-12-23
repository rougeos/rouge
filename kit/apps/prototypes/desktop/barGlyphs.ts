// The menu bar's own glyphs, Wi-Fi and the battery, as the menu bar draws them (T430, settled with
// the owner on 2026-12-22): copied from kit/apps/shell-menubar (src/topBar.canvas.tsx and
// src/batteryStatus.tsx), so that this prototype's bar is the validated one (the owner,
// 2026-12-23, in T203's thread: "a final design was validated for the rest of the menu bar, make
// sure you're building on the latest."). A copy, not an import: an app does not depend on another
// app, and these two live in the bar's own files. When they move into the icon set, this file
// goes and both take them from there.
import { battery as batteryOutline, wifi, type FilledIcon } from "@rouge-kit/icons";

//
// Constants.
//

// Wi-Fi as a fan: a wedge and two bands on one centre, all on the same angle either side of
// straight up, as filled shapes on the 24 unit grid. The wedge's corners are rounded at 0.9; each
// band ends in a half circle, as a stroke's round cap. It is centred, top to bottom, on the filled
// speaker's middle, 12.0 (its body runs from 2.69 to 21.31): the owner first asked for its point on
// the speaker's bottom edge ("The wifi icon is too wide, and still not tall enough. I want the
// bottom edge to align with the speaker's bottom edge."), then, once it was shorter, "It's a
// little too low. Center it vs the sound." Bands 3.6 thick with gaps of
// 2.4, and a wedge of 5, not much more than a band ("Have the wifi icon be just a little less
// tall. Take the height from the lower band, which shouldn't be that much taller than the
// others."; it was 7, reaching 19): so it reaches 16.6 up from its centre. Its half angle is 38
// degrees, which keeps the width the owner asked for at 33 degrees and a reach of 19 ("Make it a
// little wider."): 0.8 to 23.2 wide with its round ends.
const SPEAKER_MIDDLE = (2.692 + 21.311) / 2;
const ROUND = 0.9;
const DEGREES = 38;
const BAND = 3.6;
const BAND_GAP = 2.4;
const WEDGE = 5;

const point = (x: number, y: number) => `${x.toFixed(3)} ${y.toFixed(3)}`;

/** The Wi-Fi glyph. */
const fan = (): FilledIcon => {
  const half = DEGREES * Math.PI / 180;
  const [sin, cos] = [Math.sin(half), Math.cos(half)];
  const cx = 12;
  // From the top of the outer band, `reach` above the fan's centre, to the rounded point's lowest
  // edge, `ROUND` below the centre of its rounding, which is `ROUND / sin` above the fan's centre.
  const reach = WEDGE + 2 * BAND_GAP + 2 * BAND;
  const cy = SPEAKER_MIDDLE + (reach + ROUND / sin - ROUND) / 2;
  const at = (r: number, angle: number) => point(cx + r * Math.sin(angle), cy - r * Math.cos(angle));
  const [band, gap, wedge] = [BAND, BAND_GAP, WEDGE];

  const bandPath = (mid: number): string => {
    const h = band / 2;
    const outer = mid + h;
    const inner = mid - h;
    return `M${at(outer, -half)}A${outer} ${outer} 0 0 1 ${at(outer, half)}`
      + `A${h} ${h} 0 0 1 ${at(inner, half)}A${inner} ${inner} 0 0 0 ${at(inner, -half)}`
      + `A${h} ${h} 0 0 1 ${at(outer, -half)}Z`;
  };

  // A smaller sector, moved up so that its sides are `ROUND` inside the wedge's, grown by `ROUND`
  // all round.
  const ay = cy - ROUND / sin;
  const r = wedge - ROUND - ROUND / sin;
  const left = { x: cx - r * sin, y: ay - r * cos };
  const right = { x: cx + r * sin, y: ay - r * cos };
  const wedgePath = `M${point(cx - ROUND * cos, ay + ROUND * sin)}`
    + `L${point(left.x - ROUND * cos, left.y + ROUND * sin)}`
    + `A${ROUND} ${ROUND} 0 0 1 ${point(left.x - ROUND * sin, left.y - ROUND * cos)}`
    + `A${r + ROUND} ${r + ROUND} 0 0 1 ${point(right.x + ROUND * sin, right.y - ROUND * cos)}`
    + `A${ROUND} ${ROUND} 0 0 1 ${point(right.x + ROUND * cos, right.y + ROUND * sin)}`
    + `L${point(cx + ROUND * cos, ay + ROUND * sin)}`
    + `A${ROUND} ${ROUND} 0 0 1 ${point(cx - ROUND * cos, ay + ROUND * sin)}Z`;

  return {
    name: "wifi-fan",
    o: wifi.o,
    f: wedgePath + bandPath(wedge + gap + band / 2) + bandPath(wedge + 2 * gap + 1.5 * band),
  };
};

export const WIFI_FAN = fan();

// On the icon set's 24 unit grid. The set's battery is a body from 2,6 to 18,18 with corners of 2
// and a tip from 22,10 to 22,14; its stroke lies half either side of the line. This one is wider
// (owner, 2026-12-22, in T430's thread: "Also if possible: make battery icon slightly wider."):
// a body from 1 to 19.5, its tip a unit nearer at 22.5, as high as the set's.
const BODY = { x0: 1, y0: 6, x1: 19.5, y1: 18, r: 2 };
const TIP = { x: 22.5, y0: 10, y1: 14 };

/** The space between the body's inner edge and the bar. */
const GAP = 1.25;

const BAR_RADIUS = 0.5;

/** The narrowest bar drawn for a level above zero, so that 1% still shows: 1.5 units is one pixel
 *  at 16 pt on a screen at 1x (a narrower one, 0.75, blurred into the empty body). */
const MIN_BAR = 1.5;

// The bolt, wound against the bar: where the two overlap the shape is a hole.
// Centred on the body, at 10.25,12.
const BOLT = "M11.25 7.5L6.75 12.6L9.85 12.6L9.25 16.5L13.75 11.4L10.65 11.4Z";

//
// Helpers.
//

const n = (v: number) => Number(v.toFixed(3));

/** A rounded rectangle's path, clockwise on screen, or against it for a hole. */
const roundedRect = (x0: number, y0: number, x1: number, y1: number, r: number, isHole: boolean): string => {
  const s = isHole ? 0 : 1;
  const arc = (x: number, y: number) => `A${n(r)} ${n(r)} 0 0 ${s} ${n(x)} ${n(y)}`;
  return isHole
    ? `M${n(x0 + r)} ${n(y0)}${arc(x0, y0 + r)}V${n(y1 - r)}${arc(x0 + r, y1)}H${n(x1 - r)}${arc(x1, y1 - r)}V${n(y0 + r)}${arc(x1 - r, y0)}Z`
    : `M${n(x0 + r)} ${n(y0)}H${n(x1 - r)}${arc(x1, y0 + r)}V${n(y1 - r)}${arc(x1 - r, y1)}H${n(x0 + r)}${arc(x0, y1 - r)}V${n(y0 + r)}${arc(x0 + r, y0)}Z`;
};

/** The battery at `stroke` filled to `level` (0 to 100), with the bolt when charging. */
export const batteryGlyph = (level: number, isCharging: boolean, stroke: number): FilledIcon => {
  const half = stroke / 2;
  const inside = { x0: BODY.x0 + half + GAP, y0: BODY.y0 + half + GAP, x1: BODY.x1 - half - GAP, y1: BODY.y1 - half - GAP };
  const outer = roundedRect(BODY.x0 - half, BODY.y0 - half, BODY.x1 + half, BODY.y1 + half, BODY.r + half, false);
  const inner = roundedRect(BODY.x0 + half, BODY.y0 + half, BODY.x1 - half, BODY.y1 - half, BODY.r - half, true);
  const tip = roundedRect(TIP.x - half, TIP.y0 - half, TIP.x + half, TIP.y1 + half, half, false);
  const clamped = Math.min(100, Math.max(0, level));
  const width = clamped === 0 ? 0 : Math.max(MIN_BAR, (inside.x1 - inside.x0) * clamped / 100);
  const bar = width === 0 ? "" : roundedRect(inside.x0, inside.y0, inside.x0 + width, inside.y1, Math.min(BAR_RADIUS, width / 2), false);
  return { name: "battery-level", o: batteryOutline.o, f: outer + inner + tip + bar + (isCharging ? BOLT : "") };
};
