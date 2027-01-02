// What is shown when the computer cannot say something. A reading that is missing takes its row
// with it, and never becomes a zero or an older value; one that cannot be read just now is said
// once, in the battery's status. Used by the pages and by search, so that a result never leads
// to a row that is not there.
import { ACCENTS } from "./accents.ts";
import { thingOf, type Setting, type Thing } from "./catalog.ts";
import type { Block } from "./structures.ts";
import type { BatteryStatusController } from "./useBatteryStatus.ts";
import type { SettingValue } from "./useSettingValues.ts";
import type { AppUpdatesState, SystemController } from "./useSystem.ts";
import { strings } from "./strings.ts";

export const isShown = (setting: Setting, battery: BatteryStatusController, system: SystemController): boolean => {
  if (battery.status === "noBattery" ? setting.needsBattery : setting.needsNoBattery) {
    return false;
  }
  switch (setting.id) {
    case "battery.history":
      return battery.status !== "noBattery";
    case "battery.limit":
      return battery.status === "battery";
    case "battery.lastSleep":
      return battery.status === "battery" && system.batteryLastSleep != null;
    case "battery.usage":
      return battery.status === "battery" && system.batteryRecord != null;
    case "battery.health":
      return battery.status === "battery" && (battery.health != null || battery.chargeCycles != null);
    case "display.autoBrightness":
      return system.hasLightSensor;
    case "storage.bar":
      return system.storage != null;
    default:
      return true;
  }
};

/** Whether anything of a thing is shown: a part of an area with nothing left goes, tab and all. */
export const hasShown = (thing: Thing, battery: BatteryStatusController, system: SystemController): boolean =>
  thing.groups.some((g) => g.items.some((s) => !s.isDeeper && isShown(s, battery, system)));

/** A part's name: over it on a page, or on the page that it is alone on. */
export const titleOf = (block: Block, battery: BatteryStatusController): string =>
  block.title ?? (block.thing === "battery" && battery.status === "noBattery" ? strings.noBattery : thingOf(block.thing).title);

type Values = ReadonlyMap<string, SettingValue>;

/** The accent chosen, for the small pictures of the desktop. */
export const accentOf = (values: Values): string => ACCENTS[String(values.get("appearance.accent") ?? "Yellow")] ?? ACCENTS.Yellow!;

/** Whether the desktop in a small picture is dark: as chosen, or as the window is now. */
export const isDarkIn = (values: Values): boolean | undefined => {
  const mode = values.get("appearance.mode");
  return mode === "dark" ? true : mode === "light" ? false : undefined;
};

/** What stands between "Update Apps Automatically" and its saved value now. The prototype's
 *  service answers the first press, so that every state leads out of itself. */
export const appUpdatesNow = (values: Values, system: SystemController): AppUpdatesState =>
  values.get("updates.apps.answered") === true ? "ready" : system.appUpdates;

/** Whether a setting can be changed now. Updating apps while the person is away is part of
 *  updating them automatically: it waits while that is off, not settled or not known, and keeps
 *  showing its own choice, which nothing else writes. */
export const canChange = (setting: Setting, values: Values, system: SystemController): boolean => {
  if (setting.id !== "updates.appsAway") {
    return true;
  }
  const state = appUpdatesNow(values, system);
  return (state === "ready" || state === "refused") && values.get("updates.apps") === true;
};

/** Whether a search result may turn the setting's switch itself: only where its saved value is
 *  known. Otherwise the result leads to the row, which says what is wrong. */
export const canTurnInResult = (setting: Setting, values: Values, system: SystemController): boolean =>
  setting.control.kind === "switch" && (setting.id !== "updates.apps" || appUpdatesNow(values, system) === "ready") && canChange(setting, values, system);

/** The battery now, in words: only what is known of it. */
export const batteryLine = (battery: BatteryStatusController): string => {
  if (battery.status !== "battery") {
    return battery.status === "noService" ? strings.batteryNoService : strings.batteryUnknown;
  }
  const { level, state, timeToEmpty, timeToFull } = battery;
  if (level == null) {
    return strings.batteryNoLevel;
  }
  const percent = Math.round(level);
  switch (state) {
    case "charging":
      return timeToFull != null ? strings.batteryFullIn(percent, strings.about(timeToFull)) : strings.batteryCharging(percent);
    case "full":
      return strings.batteryFull(percent);
    case "notCharging":
      return strings.batteryHeld(percent);
    default:
      return timeToEmpty != null ? strings.batteryLeft(percent, strings.about(timeToEmpty)) : `${percent}%`;
  }
};

/** What a row that leads to a thing says under its title: nothing where the reading is missing. */
export const summaryOf = (thing: Thing, battery: BatteryStatusController, system: SystemController): string | undefined => {
  if (thing.id === "battery") {
    return battery.status === "battery" ? batteryLine(battery) : undefined;
  }
  if (thing.id === "storage") {
    if (system.storage == null) {
      return undefined;
    }
    const { free, growth } = system.storage.account;
    return growth != null ? strings.spaceAvailableShort(strings.size(free + growth)) : strings.spaceFreeShort(strings.size(free));
  }
  return thing.summary;
};
