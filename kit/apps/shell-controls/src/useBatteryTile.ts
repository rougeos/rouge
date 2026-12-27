// The machine's battery as the power service sums it up: the battery tile's controller
// (kit/docs/app-structure.md).
import { controller } from "@rouge-kit/react";
import { power, useSystemValue, type Battery } from "@rouge-kit/system";

//
// Types.
//

export type TileBattery = Battery & { readonly percentage: number };

export interface BatteryTileController {
  /** Undefined with no battery, no power service, or a charge not known. */
  readonly battery: TileBattery | undefined;
}

//
// Controller.
//

export const useBatteryTile = controller(function useBatteryTile(): BatteryTileController {
  const read = useSystemValue(power.battery);
  const value = read.kind === "value" && read.value.isPresent ? read.value : undefined;

  return { battery: value?.percentage === undefined ? undefined : { ...value, percentage: value.percentage } };
});
