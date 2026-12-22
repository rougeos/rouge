// The battery at the bar's end, before the clock, in the status's icon size (16 pt at a stroke of
// 1.75, as the prototype draws its status icons). Nothing on a machine without a battery.
//
// The icon set has a battery in four steps (empty, low, medium, full) and one charging, not a
// battery filled to its level: the step is chosen from the level. A battery drawn to its exact
// level would be an icon of our own, not drawn yet. The level itself is in the icon's name for
// assistive technology.
import type { FC } from "react";
import { battery as batteryEmpty, batteryCharging, batteryFull, batteryLow, batteryMedium } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useBattery } from "./useBattery.ts";

//
// Component.
//

export const BatteryStatus: FC = () => {
  const { battery } = useBattery();
  if (battery === undefined) {
    return undefined;
  }
  const { level, state } = battery;
  const icon = state === "charging" ? batteryCharging
    : level >= 75 ? batteryFull
    : level >= 40 ? batteryMedium
    : level >= 15 ? batteryLow
    : batteryEmpty;
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "discharging" ? t`Battery ${level}%`
    : t`Battery ${level}%, on power`;

  return <Icon icon={icon} size={16} stroke={1.75} label={label} testID="menu-bar-battery" />;
};
