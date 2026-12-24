// The system's power service, com.rougeos.Power (T601, D300), as an app reads it (T1137): the one
// switch for automatic brightness, of the display and the keys together. The service decides when and
// how much, and keeps each person's choice; nothing of that is here. Its levels are not read yet: no
// page asks for them.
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

function recordOf(v: unknown): Record<string, unknown> {
  if (typeof v !== "object" || v === null || Array.isArray(v)) throw new TypeError("not an object");
  return v as Record<string, unknown>;
}

function booleanOf(v: unknown): boolean {
  if (typeof v !== "boolean") throw new TypeError("not true or false");
  return v;
}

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
