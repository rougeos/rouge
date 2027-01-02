// The battery as the power service reports it now. The shape and the name are the app's own
// controller's (T498), copied here because the prototype has no system package: when the screen
// moves to the app, this file goes and that one is imported. History, the last full charge and
// the capacity in watt-hours are not in it: they stay in useSystem.ts, each missing by itself.
//
// Only `noBattery` means a computer without a battery. `unknown` is "no answer yet" (the first
// moment, or its helper is away) and `noService` is "nobody to ask"; neither says that there is
// no battery, and neither carries an older reading.
import { controller } from "@rouge-kit/react";

export type BatteryState = "charging" | "discharging" | "empty" | "full" | "notCharging";

export type BatteryStatusController =
  | { readonly status: "unknown" | "noService" | "noBattery" }
  | {
      readonly status: "battery";
      /** Charge and health are percentages. The two estimates are in seconds. */
      readonly level: number | undefined;
      readonly state: BatteryState | undefined;
      readonly timeToEmpty: number | undefined;
      readonly timeToFull: number | undefined;
      readonly health: number | undefined;
      readonly chargeCycles: number | undefined;
    };

/** The made-up laptop's (exported for the fakes that leave one reading out). */
export const LAPTOP_BATTERY = {
  status: "battery", level: 46, state: "discharging", timeToEmpty: 14400, timeToFull: undefined, health: 91, chargeCycles: 214,
} as const satisfies BatteryStatusController;

export const useBatteryStatus = controller(function useBatteryStatus(): BatteryStatusController {
  return LAPTOP_BATTERY;
});
