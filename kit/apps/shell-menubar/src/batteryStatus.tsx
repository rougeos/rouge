// The battery at the bar's end, before the clock, at the status icons' size (16 pt, the size the
// icon context gives by default; the prototype draws its status icons at 16 and a stroke of 1.75).
// Nothing on a machine without a battery. The drawing is the icon set's, filled to the level
// (batteryLevel); the level itself is in the icon's name for assistive technology.
import { useContext, type FC } from "react";
import { batteryLevel } from "@rouge-kit/icons";
import { Icon, IconContext } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useBattery } from "@rouge-kit/system/battery";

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

  return <Icon icon={batteryLevel(level, state === "charging", stroke)} label={label} testID="menu-bar-battery" />;
};
