// The battery at the bar's end, before the clock, at the status icons' size (16 pt, the size the
// icon context gives by default; the prototype draws its status icons at 16 and a stroke of 1.75).
// Nothing on a machine without a battery.
//
// A battery with a bar inside filled to its level (owner, 2026-12-22, in T430's thread: "Let's try
// a battery icon with a fill bar inside rather than discrete steps."). The icon set has a battery
// only in four steps, so this glyph is drawn here, on the set's own battery: its body and its tip,
// at the set's stroke of 1.75, as one filled shape, with the bar inside the body. When charging, a
// bolt is cut through it: dark where it crosses the bar, light where it crosses the empty part.
// The level itself is in the icon's name for assistive technology.
import type { FC } from "react";
import { battery as batteryOutline, type FilledIcon } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useBattery } from "./useBattery.ts";

//
// Constants.
//

// On the icon set's 24 unit grid. The set's battery is a body from 2,6 to 18,18 with corners of 2
// and a tip from 22,10 to 22,14, stroked at 1.75: half of it, 0.875, either side of the line.
const HALF = 1.75 / 2;
const BODY = { x0: 2, y0: 6, x1: 18, y1: 18, r: 2 };
const TIP = { x: 22, y0: 10, y1: 14 };

/** The space between the body's inner edge and the bar. */
const GAP = 1.25;

const BAR = {
  x0: BODY.x0 + HALF + GAP,
  y0: BODY.y0 + HALF + GAP,
  x1: BODY.x1 - HALF - GAP,
  y1: BODY.y1 - HALF - GAP,
  r: 0.5,
};

/** The narrowest bar drawn for a level above zero, so that 1% still shows: 1.5 units is one pixel
 *  at 16 pt on a screen at 1x (a narrower one, 0.75, blurred into the empty body). */
const MIN_BAR = 1.5;

// The bolt, wound against the bar: where the two overlap the shape is a hole.
const BOLT = "M11 7.5L6.5 12.6L9.6 12.6L9 16.5L13.5 11.4L10.4 11.4Z";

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

/** The battery filled to `level` (0 to 100), with the bolt when charging. */
const glyphOf = (level: number, isCharging: boolean): FilledIcon => {
  const outer = roundedRect(BODY.x0 - HALF, BODY.y0 - HALF, BODY.x1 + HALF, BODY.y1 + HALF, BODY.r + HALF, false);
  const inner = roundedRect(BODY.x0 + HALF, BODY.y0 + HALF, BODY.x1 - HALF, BODY.y1 - HALF, BODY.r - HALF, true);
  const tip = roundedRect(TIP.x - HALF, TIP.y0 - HALF, TIP.x + HALF, TIP.y1 + HALF, HALF, false);
  const clamped = Math.min(100, Math.max(0, level));
  const width = clamped === 0 ? 0 : Math.max(MIN_BAR, (BAR.x1 - BAR.x0) * clamped / 100);
  const bar = width === 0 ? "" : roundedRect(BAR.x0, BAR.y0, BAR.x0 + width, BAR.y1, Math.min(BAR.r, width / 2), false);
  return { name: "battery-level", o: batteryOutline.o, f: outer + inner + tip + bar + (isCharging ? BOLT : "") };
};

//
// Component.
//

export const BatteryStatus: FC = () => {
  const { battery } = useBattery();
  if (battery === undefined) {
    return undefined;
  }
  const { level, state } = battery;
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "discharging" ? t`Battery ${level}%`
    : t`Battery ${level}%, on power`;

  return <Icon icon={glyphOf(level, state === "charging")} isFilled label={label} testID="menu-bar-battery" />;
};
