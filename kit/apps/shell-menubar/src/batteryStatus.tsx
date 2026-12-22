// The battery at the bar's end, before the clock, at the status icons' size (16 pt, the size the
// icon context gives by default; the prototype draws its status icons at 16 and a stroke of 1.75).
// Nothing on a machine without a battery.
//
// A battery with a bar inside filled to its level (owner, 2026-12-22, in T430's thread: "Let's try
// a battery icon with a fill bar inside rather than discrete steps."). The icon set has a battery
// only in four steps, so this glyph is drawn here, on the set's own battery: its body and its tip,
// at the stroke the icon context gives (the set's 1.75 by default), as one filled shape, with the
// bar inside the body. When charging, a
// bolt is cut through it: dark where it crosses the bar, light where it crosses the empty part.
// The level itself is in the icon's name for assistive technology.
import { useContext, type FC } from "react";
import { battery as batteryOutline, type FilledIcon } from "@rouge-kit/icons";
import { Icon, IconContext } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useBattery } from "./useBattery.ts";

//
// Constants.
//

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
const glyphOf = (level: number, isCharging: boolean, stroke: number): FilledIcon => {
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

//
// Component.
//

export const BatteryStatus: FC = () => {
  const { battery } = useBattery();
  const { stroke } = useContext(IconContext);
  if (battery === undefined) {
    return undefined;
  }
  const { level, state } = battery;
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "discharging" ? t`Battery ${level}%`
    : t`Battery ${level}%, on power`;

  return <Icon icon={glyphOf(level, state === "charging", stroke)} isFilled label={label} testID="menu-bar-battery" />;
};
