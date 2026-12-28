// Contrast and motion, read and set: the Accessibility tile's controller (kit/docs/app-structure.md).
import { useCallback } from "react";
import { controller } from "@rouge-kit/react";
import { appearance, useSystemValue, useSystemWrite } from "@rouge-kit/system";
import { pressedAids, type Aids } from "./aids.ts";

//
// Types.
//

export interface AccessibilityController {
  /** Undefined with no settings to read. */
  readonly aids: Aids | undefined;
  /** A press on the tile (aids.ts). */
  readonly toggle: () => void;
  readonly setContrastHigh: (isHigh: boolean) => void;
  readonly setMotionReduced: (isReduced: boolean) => void;
}

//
// Controller.
//

export const useAccessibility = controller(function useAccessibility(): AccessibilityController {
  const settings = useSystemValue(appearance.settings);
  const { set } = useSystemWrite(appearance.settings);
  const aids = settings.kind === "value"
    ? { isContrastHigh: settings.value.contrast === "high", isMotionReduced: settings.value.isMotionReduced === true }
    : undefined;
  const setContrastHigh = useCallback((isHigh: boolean) => set({ contrast: isHigh ? "high" : undefined }), [set]);
  const setMotionReduced = useCallback((isReduced: boolean) => set({ isMotionReduced: isReduced ? true : undefined }), [set]);

  const toggle = () => {
    if (aids === undefined) {
      return;
    }
    const next = pressedAids(aids);
    if (next.isContrastHigh !== aids.isContrastHigh) {
      setContrastHigh(next.isContrastHigh);
    }
    if (next.isMotionReduced !== aids.isMotionReduced) {
      setMotionReduced(next.isMotionReduced);
    }
  };

  return { aids, toggle, setContrastHigh, setMotionReduced };
});
