// Which battery notice stands, from the words of the base's charge service (WatchCharge,
// com.rougeos.Sleep). It has no screen and keeps nothing: the caller keeps what it was last given.
//
// A warning that was told stands until the computer is on mains again, so a charge that goes up and
// down around a limit says nothing twice. The second takes the place of the first. Where the two
// differ from what was told, the caller has a new notice to show.

//
// Types.
//

/** Low, then nearly empty. Each is a kind of notice. */
export type BatteryWarning = "battery" | "batteryOut";

export interface ChargeWords {
  readonly isOnBattery: boolean;
  /** 0 to 100; undefined: not known. */
  readonly percent: number | undefined;
  /** Until the computer turns itself off, at `offPercent`; undefined: not known. */
  readonly minutes: number | undefined;
  /** It is time to warn, by the base's rule. */
  readonly isLow: boolean;
  /** The percent at which the computer turns itself off. */
  readonly offPercent: number;
}

//
// Constants.
//

/** The percent of the second, more urgent warning. */
export const NEARLY_EMPTY = 5;

//
// The rule.
//

/** What stands now, where `told` stood before; undefined: nothing. */
export function batteryWarning(told: BatteryWarning | undefined, { isOnBattery, percent, isLow }: ChargeWords): BatteryWarning | undefined {
  if (!isOnBattery) {
    return undefined;
  }
  if (told === "batteryOut" || (percent !== undefined && percent <= NEARLY_EMPTY)) {
    return "batteryOut";
  }
  return isLow ? "battery" : told;
}
