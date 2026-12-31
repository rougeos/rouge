// The computer's battery in the desktop's database, and what reads it: the one writer of the table
// `battery`, and the controller of the parts that show it (T2223). The power service is its one source
// (`power.battery`), and no part asks anywhere else.
//
// The table has one row from before the first read on. Its columns are null wherever no battery is to
// be shown: the computer has none, there is no power service, or the service does not say the charge.
// So no part draws an old figure, or one nobody gave. The first reader starts the writer, which then
// follows the service for as long as the program runs. No file is behind the table.
import { useMemo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { current, power, shownBatteryState, watch, type BatteryState } from "@rouge-kit/system";
import { memoryTable } from "./index.ts";

//
// Types.
//

export interface KnownBattery {
  /** Its charge, 0 to 100. */
  readonly percentage: number;
  /** As it is shown: with the adapter's word (`shownBatteryState`). */
  readonly state: BatteryState | undefined;
  /** Seconds; each undefined where the service gives no estimate. */
  readonly timeToEmpty: number | undefined;
  readonly timeToFull: number | undefined;
}

export interface BatteryController {
  /** Undefined where no battery is to be shown. */
  readonly battery: KnownBattery | undefined;
}

interface BatteryRow {
  readonly id: number;
  readonly percentage: number | null;
  readonly state: BatteryState | null;
  readonly timeToEmpty: number | null;
  readonly timeToFull: number | null;
}

//
// Writer.
//

let isFollowed = false;

function follow(): void {
  if (isFollowed) {
    return;
  }
  isFollowed = true;
  const store = memoryTable({ name: "battery", columns: "id INTEGER PRIMARY KEY, percentage REAL, state TEXT, timeToEmpty REAL, timeToFull REAL" });
  const write = () => {
    const now = current(power.battery);
    const read = now.kind === "value" && now.value.isPresent && now.value.percentage !== undefined ? now.value : undefined;
    store.put("battery", {
      id: 1,
      percentage: read?.percentage ?? null,
      state: (read && shownBatteryState(read)) ?? null,
      timeToEmpty: read?.timeToEmpty ?? null,
      timeToFull: read?.timeToFull ?? null,
    });
  };
  watch(power.battery, write);
  // What it says now, before it has changed.
  write();
}

//
// Controller.
//

export const useBattery = controller(function useBattery(): BatteryController {
  // Before the first query: it makes the table.
  follow();
  const [row] = useLiveQuery<BatteryRow>("SELECT * FROM battery", [], ["battery"]);
  return useMemo((): BatteryController => {
    const { percentage, state, timeToEmpty, timeToFull } = row!;
    return {
      battery: percentage === null
        ? undefined
        : { percentage, state: state ?? undefined, timeToEmpty: timeToEmpty ?? undefined, timeToFull: timeToFull ?? undefined },
    };
  }, [row]);
});
