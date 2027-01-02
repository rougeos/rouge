// What the power service keeps and does beside the battery's level (T3225): the level's history and
// the charge limit, as the helper's power family says them (desktop/system/README.md, "power").
import type { BatteryState } from "./sources.ts";

const STATES: readonly BatteryState[] = ["charging", "discharging", "empty", "full", "notCharging"];

/** The level as it was at one moment. */
export interface BatteryHistoryPoint {
  /** Milliseconds since 1970, as `Date.now()` counts. */
  readonly at: number;
  /** 0 to 100. */
  readonly level: number;
  readonly state: BatteryState | undefined;
  /** The power service was not watching between the point before and this one (the computer was off,
   *  or the service was). Draw nothing between the two. */
  readonly isAfterGap: boolean;
}

/** The battery's level over the last seven days, as the power service keeps it. */
export interface BatteryHistory {
  /** False on a computer with no battery. */
  readonly isPresent: boolean;
  /** The oldest first: real points only, no more than one for each five minutes and state. Empty
   *  where nothing is kept yet. */
  readonly points: readonly BatteryHistoryPoint[];
}

/** Whether the battery can stop charging short of full, to last longer. */
export interface ChargeLimit {
  /** False on a computer with no such limit, one with no battery among them. */
  readonly isPresent: boolean;
  readonly isOn: boolean;
  /** The percent below which charging starts again while the limit is on; undefined where the
   *  service does not say. */
  readonly start: number | undefined;
  /** The percent at which charging stops; undefined where the service does not say. */
  readonly end: number | undefined;
}

export interface ChargeLimitWrite {
  readonly isOn: boolean;
}

export interface BatteryHistorySpan {
  /** How far back from `now`. */
  readonly seconds: number;
  /** The most points to give. */
  readonly points: number;
  /** `Date.now()`, taken once by the caller. */
  readonly now: number;
}

/** The history's points of the last `seconds`, at most `points` of them: the span is cut into so
 *  many equal parts, and each part that has points gives its last. None is made up, so a part with
 *  none gives none: the level did not change, unless the next point is after a gap. */
export function batteryHistoryOver(history: BatteryHistory, { seconds, points, now }: BatteryHistorySpan): readonly BatteryHistoryPoint[] {
  const count = Math.floor(points);
  if (!(seconds > 0) || !(count > 0)) return [];
  const from = now - seconds * 1000;
  const width = (seconds * 1000) / count;
  const kept: BatteryHistoryPoint[] = [];
  let part = -1;
  for (const point of history.points) {
    if (point.at < from || point.at > now) continue;
    const its = Math.min(count - 1, Math.floor((point.at - from) / width));
    // A gap before a point that is passed over is still there before the one that stays.
    if (its === part) kept[kept.length - 1] = { ...point, isAfterGap: kept[kept.length - 1]!.isAfterGap || point.isAfterGap };
    else kept.push(point);
    part = its;
  }
  return kept;
}

const record = (json: unknown) => (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;

export function readBatteryHistory(json: unknown): BatteryHistory {
  const o = record(json);
  const rows: readonly unknown[] = Array.isArray(o.points) ? o.points : [];
  return {
    isPresent: o.isPresent === true,
    points: rows.flatMap((row): BatteryHistoryPoint[] => {
      const [at, level, state, isAfterGap]: readonly unknown[] = Array.isArray(row) ? row : [];
      if (typeof at !== "number" || !Number.isFinite(at) || typeof level !== "number" || !(level >= 0 && level <= 100)) return [];
      return [{ at: at * 1000, level, state: STATES.find((s) => s === state), isAfterGap: isAfterGap === 1 }];
    }),
  };
}

export function readChargeLimit(json: unknown): ChargeLimit {
  const o = record(json);
  const percent = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : undefined);
  return { isPresent: o.isPresent === true, isOn: o.isOn === true, start: percent(o.start), end: percent(o.end) };
}
