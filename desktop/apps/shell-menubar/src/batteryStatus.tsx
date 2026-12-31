// The battery's item at the bar's end, before the clock, and on a press its menu, in the form of
// Wi-Fi's and Bluetooth's (design/status-items.md, section 4.3): the charge, the power source, the time
// left or until full, and the way to Settings. Only what the power service says: nothing without a
// battery it knows, and no time it gives no estimate of. The drawing is the icon set's, filled to the
// level (batteryLevel); the level itself is in the item's name for assistive technology.
import { useContext, type FC } from "react";
import { batteryLevel } from "@rouge-kit/icons";
import { IconContext, Menu, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { batteryTime } from "@rouge-kit/shell-controls/batteryTime";
import { menuNote } from "@rouge-kit/shell-controls/menuNote";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { StatusItem } from "./statusItem.tsx";

//
// Props.
//

interface BatteryStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Component.
//

export const BatteryStatus: FC<BatteryStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const { battery } = useBattery();
  const settings = useSettingsRow("battery");
  const { stroke } = useContext(IconContext);
  if (battery === undefined) {
    return undefined;
  }
  const { percentage, state, timeToEmpty, timeToFull } = battery;
  const level = Math.round(percentage);
  // A state the service does not say leaves the charge alone: it is not known whether it is on power.
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "full" || state === "notCharging" ? t`Battery ${level}%, on power`
    : t`Battery ${level}%`;
  const source = state === undefined ? undefined
    : state === "discharging" || state === "empty" ? t.string`Power Source: Battery`
    : t.string`Power Source: Power Adapter`;
  const seconds = state === "charging" ? timeToFull : state === "discharging" ? timeToEmpty : undefined;
  const time = seconds === undefined ? undefined : batteryTime(seconds);
  const status = state === "full" ? t.string`Fully Charged`
    : state === "notCharging" ? t.string`Not Charging`
    : state === "charging" ? (time === undefined ? t.string`Charging` : t.string`${time} Until Full`)
    : time === undefined ? undefined : t.string`About ${time} Left`;
  const entries: MenuEntry[] = [
    { ...menuNote("charge", t.string`Battery`), detail: t.string`${level}%` },
    ...(source === undefined ? [] : [menuNote("source", source)]),
    ...(status === undefined ? [] : [menuNote("time", status)]),
    ...(settings.isOffered ? [{ separator: true } as const, { value: "settings", label: t`Battery Settings…` }] : []),
  ];

  return (
    <Menu
      label={label}
      entries={entries}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-battery"
      anchor="menu-bar-battery-shape"
      trigger={<StatusItem label={label} icon={batteryLevel(level, state === "charging", stroke, state === "full" || state === "notCharging")} isFaint={false} testID="menu-bar-battery-item" />}
      onAction={settings.open}
    />
  );
};
