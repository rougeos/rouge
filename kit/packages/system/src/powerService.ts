// The system's power service, com.rougeos.Power (T601, D300), as an app reads it: the one switch for
// automatic brightness, of the display and the keys together (T1137), and a step of a light's
// brightness, for the keys (T1262). The service decides when and how much, and keeps each person's
// choice; nothing of that is here.
import type { ServiceAddress, ServiceMethod } from "./serviceCall.ts";
import { serviceSource } from "./serviceSource.ts";

/** Whether the light around the computer sets the brightness of its display and its keys. */
export interface AutomaticBrightness {
  /** False on a computer that cannot (the service runs, and says so). */
  readonly isPresent: boolean;
  /** The person's choice, as the service has saved it. */
  readonly isOn: boolean;
}

export interface AutomaticBrightnessWrite {
  readonly isOn: boolean;
}

/** Where it listens. */
export const powerService: ServiceAddress = { interface: "com.rougeos.Power", socket: { perPerson: "rouge-power/power" } };

/** A light whose brightness the service sets: the display's, or the keyboard's. */
export type Light = "display" | "keyboard";

function recordOf(v: unknown): Record<string, unknown> {
  if (typeof v !== "object" || v === null || Array.isArray(v)) throw new TypeError("not an object");
  return v as Record<string, unknown>;
}

function booleanOf(v: unknown): boolean {
  if (typeof v !== "boolean") throw new TypeError("not true or false");
  return v;
}

function levelOf(v: unknown): number {
  if (typeof v !== "number" || !Number.isInteger(v) || v < 0 || v > 10_000) throw new TypeError("not a level");
  return v;
}

/** One step of a light, by `delta_bps` in hundredths of a percent of its range. The answer is the
 *  level it then has, 0 to 10000; 0 also for a light that the computer does not have (`lights`). */
export const brightnessStep: ServiceMethod<{ readonly target: Light; readonly delta_bps: number }, number> = {
  service: powerService, method: "StepBrightness", read: (parameters) => levelOf(recordOf(parameters).effective_bps),
};

/** Which lights the computer has. */
export const lights: ServiceMethod<Record<string, never>, Readonly<Record<Light, boolean>>> = {
  service: powerService,
  method: "GetState",
  read: (parameters) => {
    const { display, keyboard } = recordOf(parameters);
    return { display: booleanOf(recordOf(display).available), keyboard: booleanOf(recordOf(keyboard).available) };
  },
};

/** It throws at what it cannot read, which makes the value unknown: never "off". */
function readAutomaticBrightness(parameters: unknown): AutomaticBrightness | undefined {
  const { auto_brightness_capable: isCapable, prefs } = recordOf(parameters);
  const isOn = booleanOf(recordOf(prefs).auto_brightness);
  // null, or not there: the service has not learned yet what the computer has, or is one that never says.
  return isCapable === null || isCapable === undefined ? undefined : { isPresent: booleanOf(isCapable), isOn };
}

const subscription: ServiceMethod<Record<string, never>, AutomaticBrightness | undefined> = {
  service: powerService, method: "Subscribe", read: readAutomaticBrightness, isSubscription: true, timeoutMs: 10_000,
};

const change: ServiceMethod<{ readonly auto_brightness: boolean }, void> = { service: powerService, method: "SetPreferences", read: () => {} };

export const automaticBrightness = serviceSource<AutomaticBrightness, AutomaticBrightnessWrite, { readonly auto_brightness: boolean }>({
  family: "brightness",
  name: "brightness.automatic",
  subscription,
  change,
  parametersOf: ({ isOn }) => ({ auto_brightness: isOn }),
  isShown: (value, asked) => value.isOn === asked.isOn,
});

/** The built-in screen's light. */
export interface DisplayBrightness {
  /** False on a computer with no light the service can set (the service runs, and says so). */
  readonly isPresent: boolean;
  /** The level it has now, 0 to 1. */
  readonly level: number;
}

export interface DisplayBrightnessWrite {
  readonly level: number;
}

function readDisplayBrightness(parameters: unknown): DisplayBrightness {
  const display = recordOf(recordOf(parameters).display);
  return { isPresent: booleanOf(display.available), level: levelOf(display.effective_bps) / 10_000 };
}

const following: ServiceMethod<Record<string, never>, DisplayBrightness> = {
  service: powerService, method: "Subscribe", read: readDisplayBrightness, isSubscription: true, timeoutMs: 10_000,
};

const setting: ServiceMethod<{ readonly target: Light; readonly level_bps: number }, void> = { service: powerService, method: "SetBrightness", read: () => {} };

export const displayBrightness = serviceSource<DisplayBrightness, DisplayBrightnessWrite, { readonly target: Light; readonly level_bps: number }>({
  family: "displayBrightness",
  name: "brightness.display",
  subscription: following,
  change: setting,
  parametersOf: ({ level }) => ({ target: "display", level_bps: Math.round(Math.min(1, Math.max(0, level)) * 10_000) }),
  isShown: (value, asked) => Math.abs(value.level - asked.level) < 0.001,
});
