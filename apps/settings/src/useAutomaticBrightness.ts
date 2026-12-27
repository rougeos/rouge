import { useLayoutEffect, useRef } from "react";
import { controller } from "@rouge-kit/react";
import {
  brightness, current, useSystemValue, useSystemWrite, type AutomaticBrightness, type SystemRefusal, type SystemValue,
} from "@rouge-kit/system";

export interface AutomaticBrightnessController {
  /** The subscription alone confirms the saved choice for the screen and keys. */
  readonly value: SystemValue<AutomaticBrightness>;
  readonly isPending: boolean;
  readonly refusal: SystemRefusal | undefined;
  readonly onChange: ((isOn: boolean) => void) | undefined;
}

export const useAutomaticBrightness = controller(function useAutomaticBrightness(): AutomaticBrightnessController {
  const value = useSystemValue(brightness.automatic);
  const { set, isPending, refusal } = useSystemWrite(brightness.automatic);
  const active = useRef<AutomaticBrightnessController["onChange"]>(undefined);

  // A new reading can arrive before the page renders it. A press belongs to the old reading.
  const change = (isOn: boolean) => {
    if (active.current !== change || current(brightness.automatic) !== value) return;
    if (value.kind !== "value" || isOn === value.value.isOn) return;
    active.current = undefined;
    set({ isOn });
  };
  const onChange = value.kind === "value" && value.value.isPresent && !isPending ? change : undefined;
  useLayoutEffect(() => {
    active.current = onChange;
    return () => { active.current = undefined; };
  }, [onChange]);

  return { value, isPending, refusal, onChange };
});
