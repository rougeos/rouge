import { controller } from "@rouge-kit/react";
import { power, useSystemValue, type BatteryState } from "@rouge-kit/system";

// Only noBattery means the computer has no battery. A missing reading,
// even the charge level, says nothing about whether one is present.
export type BatteryStatusController =
  | { readonly status: "unknown" | "noService" | "noBattery" }
  | {
      readonly status: "battery";
      /** Percentage of charge remaining. */
      readonly level: number | undefined;
      readonly state: BatteryState | undefined;
      /** The two time estimates are in seconds. */
      readonly timeToEmpty: number | undefined;
      readonly timeToFull: number | undefined;
      /** Full capacity as a percentage of design capacity. */
      readonly health: number | undefined;
      readonly chargeCycles: number | undefined;
    };

export const useBatteryStatus = controller(function useBatteryStatus(): BatteryStatusController {
  const source = useSystemValue(power.battery);
  if (source.kind !== "value") {
    return { status: source.kind };
  }
  const { isPresent, percentage, state, timeToEmpty, timeToFull, health, chargeCycles } = source.value;
  if (!isPresent) {
    return { status: "noBattery" };
  }
  return { status: "battery", level: percentage, state, timeToEmpty, timeToFull, health, chargeCycles };
});
