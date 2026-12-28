// The machine's battery, where it has one, for a program that draws it all day (the menu bar, the locked
// screen): the battery's controller (kit/docs/app-structure.md).
//
// Read from the kernel's generic power-supply files (/sys/class/power_supply/*/: `type`,
// `scope`, `present`, `capacity`, `status`), which every laptop's driver fills the same way; no
// service, nothing written. The first supply of type Battery that powers the system (not a
// device's own, a mouse's say, whose scope is Device) and is present is the machine's; with none,
// the machine has no battery and none is shown. A machine with two batteries shows the first.
//
// When it is read: at the start and then once a minute, on the clock's tick (minute.ts), so the
// program still wakes once a minute and no more; and not at all while `isFollowed` is false, and at
// once when it is true again. There is no cheaper notice of a change: the kernel
// tells of one by a device event (a netlink message for udev), not by a change a file watch
// sees. So plugging the charger in shows within a minute, not at once.
//
// `--power-supply DIR` among the app's arguments (before any `--`) reads another folder, for the
// checks.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { onMinute } from "./minute.ts";

//
// Types.
//

export interface BatteryCharge {
  /** Its charge, 0 to 100. */
  readonly level: number;
  /** `charging`; `discharging` (on battery); `full` or `notCharging` (on power, not charging: full,
   *  or held below full by a charge limit). */
  readonly state: "charging" | "discharging" | "full" | "notCharging";
}

export interface BatteryController {
  /** The machine's battery; undefined on a machine with none. */
  readonly battery: BatteryCharge | undefined;
}

//
// Constants.
//

/** The value of `--NAME VALUE` among the app's own arguments, else `fallback`. */
function argument(name: string, fallback: string): string {
  const all = process.argv;
  const own = all.slice(0, all.includes("--") ? all.indexOf("--") : undefined);
  const at = own.indexOf(`--${name}`);
  return (at >= 0 ? own[at + 1] : undefined) || fallback;
}

const FOLDER = argument("power-supply", "/sys/class/power_supply");

const STATES: Readonly<Record<string, BatteryCharge["state"]>> = {
  Charging: "charging",
  Discharging: "discharging",
  Full: "full",
  "Not charging": "notCharging",
};

//
// Reading.
//

/** A supply's attribute, trimmed; undefined when it has none or it cannot be read. */
function attribute(supply: string, name: string): string | undefined {
  try {
    return readFileSync(join(FOLDER, supply, name), "utf8").trim();
  } catch {
    return undefined;
  }
}

/** The level from `capacity`, else from the charge or the energy left of the full. */
function levelOf(supply: string): number | undefined {
  const capacity = attribute(supply, "capacity");
  if (capacity !== undefined && capacity !== "" && Number.isFinite(Number(capacity))) {
    return Math.max(0, Math.min(100, Math.round(Number(capacity))));
  }
  const [now, full] = ["charge", "energy"]
    .map((kind) => [Number(attribute(supply, `${kind}_now`)), Number(attribute(supply, `${kind}_full`))])
    .find(([n, f]) => Number.isFinite(n) && Number.isFinite(f) && f > 0) ?? [];
  return now === undefined || full === undefined ? undefined : Math.max(0, Math.min(100, Math.round((now / full) * 100)));
}

function readBattery(): BatteryCharge | undefined {
  let supplies: string[];
  try {
    supplies = readdirSync(FOLDER).sort();
  } catch {
    return undefined;
  }
  const supply = supplies.find((s) =>
    attribute(s, "type") === "Battery" && attribute(s, "scope") !== "Device" && attribute(s, "present") !== "0");
  if (supply === undefined) {
    return undefined;
  }
  const level = levelOf(supply);
  if (level === undefined) {
    return undefined;
  }
  const status = attribute(supply, "status") ?? "";
  return { level, state: STATES[status] ?? (level >= 100 ? "full" : "discharging") };
}

const isSame = (a: BatteryCharge | undefined, b: BatteryCharge | undefined) => a?.level === b?.level && a?.state === b?.state;

//
// Controller.
//

export const useBattery = controller(function useBattery(isFollowed = true): BatteryController {
  const [battery, setBattery] = useState(readBattery);

  useEffect(() => {
    if (!isFollowed) {
      return undefined;
    }
    const look = () => {
      const read = readBattery();
      setBattery((was) => (isSame(was, read) ? was : read));
    };
    look();
    return onMinute(look);
  }, [isFollowed]);

  return { battery };
});
