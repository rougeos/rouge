// The built-in screen's brightness, read and set through the power service: the brightness bar's
// controller (kit/docs/app-structure.md). The level shown is the one the service says.
import { useCallback } from "react";
import { controller } from "@rouge-kit/react";
import { brightness, useSystemValue, useSystemWrite } from "@rouge-kit/system";

//
// Types.
//

export interface DisplayBrightnessController {
  /** 0 to 1; undefined with no service or no light it can set. */
  readonly level: number | undefined;
  readonly setLevel: (level: number) => void;
}

//
// Controller.
//

export const useDisplayBrightness = controller(function useDisplayBrightness(): DisplayBrightnessController {
  const read = useSystemValue(brightness.display);
  const { set } = useSystemWrite(brightness.display);
  const level = read.kind === "value" && read.value.isPresent ? read.value.level : undefined;
  const setLevel = useCallback((next: number) => set({ level: next }), [set]);

  return { level, setLevel };
});
