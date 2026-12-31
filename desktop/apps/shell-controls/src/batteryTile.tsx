// The battery's tile: its charge and, where the power service knows it, the time left or to full.
// It is no control: there is no power mode to choose yet.
import type { FC } from "react";
import { batteryLevel, batteryMedium } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { batteryTime } from "./batteryTime.ts";
import { QuickTile } from "./quickTile.tsx";

//
// Props.
//

interface BatteryTileProps {
  readonly testID: string;
}

//
// Component.
//

export const BatteryTile: FC<BatteryTileProps> = props => {
  const { testID } = props;
  const { battery } = useBattery();
  if (battery === undefined) {
    return null;
  }
  const { percentage, state, timeToEmpty, timeToFull } = battery;
  const percent = Math.round(percentage);
  const seconds = state === "charging" ? timeToFull : state === "discharging" ? timeToEmpty : undefined;
  const time = batteryTime(seconds ?? 0);
  const status = state === "full" ? t`Charged`
    : state === "charging" ? (seconds === undefined ? t`${percent}%, charging` : t`${percent}%, ${time} to full`)
    : state === "notCharging" ? t`${percent}%, on power`
    : seconds === undefined ? t`${percent}%`
    : t`${percent}%, ${time} left`;

  return (
    <QuickTile
      label={t`Battery`}
      status={status}
      icon={batteryMedium}
      filledIcon={batteryLevel(percent, state === "charging", undefined, state === "full" || state === "notCharging")}
      state="off"
      isFixedWidth
      testID={testID}
    />
  );
};
