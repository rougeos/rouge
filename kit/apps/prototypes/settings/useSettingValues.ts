// The settings' values and changing one: the Settings window's controller (kit/docs/app-structure.md).
// The real one reads and writes the settings store (the open question Q133) and the services
// behind it; this one keeps the values in memory, starting from the catalog's, so that every
// control in the prototype answers and nothing outside changes.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { SETTINGS } from "./catalog.ts";

export type SettingValue = boolean | string | number;

export interface SettingValuesController {
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly setValue: (id: string, value: SettingValue) => void;
}

const startValue = (id: string): SettingValue | undefined => {
  const control = SETTINGS.find((p) => p.setting.id === id)?.setting.control;
  if (!control) {
    return undefined;
  }
  return "value" in control ? control.value : undefined;
};

const START: ReadonlyMap<string, SettingValue> = new Map(
  SETTINGS.flatMap((p) => {
    const value = startValue(p.setting.id);
    return value === undefined ? [] : [[p.setting.id, value] as const];
  }),
);

export const useSettingValues = controller(function useSettingValues(initial?: Readonly<Record<string, SettingValue>>): SettingValuesController {
  const [values, setValues] = useState<ReadonlyMap<string, SettingValue>>(() => new Map([...START, ...Object.entries(initial ?? {})]));
  const setValue = (id: string, value: SettingValue) => setValues((was) => new Map(was).set(id, value));
  return { values, setValue };
});
