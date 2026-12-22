// The sources an app may read, one typed value each (D228, kit/system/README.md). A source names
// the helper's family that serves it and turns the helper's JSON into its type; the list grows by
// need, and is never a general binding to the bus.

/** What a source holds: not known yet (or the helper is away), no service to ask, or a value. */
export type SystemValue<T> =
  | { readonly kind: "unknown" }
  | { readonly kind: "noService" }
  | { readonly kind: "value"; readonly value: T };

export interface Source<T> {
  /** The helper's family (`kit-system FAMILY`). */
  readonly family: string;
  /** The source's name on the helper's lines. */
  readonly name: string;
  /** The value from the helper's JSON. */
  readonly read: (json: unknown) => T;
}

export type BatteryState = "charging" | "discharging" | "empty" | "full" | "notCharging";

/** The machine's battery, as the power service sums it up. Each field is undefined where the
 *  service does not know it: a time, the health or a count is never 0 for "not known". */
export interface Battery {
  /** False on a machine with no battery (the service runs, and says so). */
  readonly isPresent: boolean;
  /** 0 to 100. */
  readonly percentage: number | undefined;
  readonly state: BatteryState | undefined;
  /** Seconds. */
  readonly timeToEmpty: number | undefined;
  readonly timeToFull: number | undefined;
  /** The battery's capacity now against its design, 0 to 100, where the hardware says it. */
  readonly health: number | undefined;
  readonly chargeCycles: number | undefined;
}

const STATES: readonly BatteryState[] = ["charging", "discharging", "empty", "full", "notCharging"];

function numberOf(v: unknown): number | undefined {
  return typeof v === "number" && Number.isFinite(v) ? v : undefined;
}

function readBattery(json: unknown): Battery {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const state = STATES.find((s) => s === o.state);
  return {
    isPresent: o.isPresent === true,
    percentage: numberOf(o.percentage),
    state,
    timeToEmpty: numberOf(o.timeToEmpty),
    timeToFull: numberOf(o.timeToFull),
    health: numberOf(o.health),
    chargeCycles: numberOf(o.chargeCycles),
  };
}

const battery: Source<Battery> = { family: "power", name: "power.battery", read: readBattery };

/** The power family: the battery. */
export const power = { battery } as const;
