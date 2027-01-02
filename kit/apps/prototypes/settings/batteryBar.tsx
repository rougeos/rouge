// The battery now, drawn as Storage's bar is (T372): how it stands in words, then one bar of its
// charge and what is used up, and under it what each color is. The charge's color is the chart's
// below: green, a lighter green while charging, amber when low. With no level to show, the words
// stand alone: never an empty bar, never a zero.
import type { FC } from "react";
import { SplitBar, type SplitPart } from "./splitBar.tsx";
import { batteryLine } from "./shown.ts";
import { strings } from "./strings.ts";
import type { BatteryStatusController } from "./useBatteryStatus.ts";

//
// Props.
//

interface BatteryBarProps {
  readonly battery: BatteryStatusController;
  /** When it was last full, where that is known. */
  readonly lastFull: string | undefined;
  readonly testID: string;
}

//
// Component.
//

export const BatteryBar: FC<BatteryBarProps> = props => {
  const { battery, lastFull, testID } = props;
  const level = battery.status === "battery" && battery.level != null ? Math.round(battery.level) : undefined;
  const tone = battery.status === "battery" && battery.state === "charging" ? "charging" : (level ?? 0) < 20 ? "low" : "battery";

  const parts: readonly SplitPart[] = level == null ? [] : [
    { tone, label: strings.spacePart(strings.charge, `${level}%`), share: level / 100 },
    { tone: "free", label: strings.spacePart(strings.usedUp, `${100 - level}%`), share: (100 - level) / 100 },
  ];

  return (
    <SplitBar headline={batteryLine(battery)} aside={undefined} over={undefined} testID={testID}
      note={battery.status === "noService" ? strings.batteryComesBack : lastFull != null ? strings.lastFull(lastFull) : undefined}
      parts={parts.filter((p) => p.share > 0)} />
  );
};
