// The battery's charge for the locked screen: from the power service, the one source of it (T2223).
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { power, shownBatteryState, useSystemValue, type Battery, type BatteryState } from "@rouge-kit/system";

//
// Types.
//

export interface BatteryCharge {
  /** Its charge, 0 to 100. */
  readonly level: number;
  readonly state: BatteryState | undefined;
}

export interface BatteryController {
  /** Undefined: no battery, no power service, or a charge not known. */
  readonly battery: BatteryCharge | undefined;
}

//
// Controller.
//

function chargeOf(battery: Battery): BatteryCharge | undefined {
  const { isPresent, percentage } = battery;
  return isPresent && percentage !== undefined ? { level: Math.round(percentage), state: shownBatteryState(battery) } : undefined;
}

/** While it is not `isFollowed`, what was known last. */
export const useBattery = controller(function useBattery(isFollowed: boolean): BatteryController {
  const read = useSystemValue(power.battery);
  const known = useRef<BatteryCharge>(undefined);
  if (isFollowed || known.current === undefined) {
    known.current = read.kind === "value" ? chargeOf(read.value) : undefined;
  }

  return { battery: known.current };
});
