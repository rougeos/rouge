// The battery's tile: its charge and, where the power service knows it, the time left or to full.
// It is no control: there is no power mode to choose yet.
import type { FC } from "react";
import { batteryLevel, batteryMedium } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { QuickTile } from "./quickTile.tsx";
import { useBatteryTile } from "./useBatteryTile.ts";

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
  const { battery } = useBatteryTile();
  if (battery === undefined) {
    return null;
  }
  const { percentage, state, timeToEmpty, timeToFull } = battery;
  const percent = Math.round(percentage);
  const seconds = state === "charging" ? timeToFull : state === "discharging" ? timeToEmpty : undefined;
  const hours = seconds === undefined ? 0 : Math.floor(seconds / 3600);
  const minutes = seconds === undefined ? 0 : Math.floor((seconds % 3600) / 60);
  const time = hours === 0 ? t`${minutes} min`
    : minutes === 0 ? t`${hours} h`
    : t`${hours} h ${minutes} min`;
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
      filledIcon={batteryLevel(percent, state === "charging")}
      state="off"
      isFixedWidth
      testID={testID}
    />
  );
};
