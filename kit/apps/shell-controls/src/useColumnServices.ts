// What the column's part keeps going while the column is shut: the controller of ControlCenter
// (kit/docs/app-structure.md). The system's values its tiles read are watched from the program's
// start, so that the column is whole in its first frame, and the compositor is told at the start and
// at each change whether motion is reduced (T1731).
import { useEffect } from "react";
import { controller } from "@rouge-kit/react";
import { sayMotion } from "@rouge-kit/shell-feed";
import { appearance, brightness, power, sound, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface ColumnServicesController {
  /** Undefined while the setting is not known. */
  readonly isMotionReduced: boolean | undefined;
}

//
// Controller.
//

export const useColumnServices = controller(function useColumnServices(isEdgeAvailable: boolean): ColumnServicesController {
  const settings = useSystemValue(appearance.settings);
  useSystemValue(sound.output);
  useSystemValue(brightness.display);
  useSystemValue(power.battery);
  const isMotionReduced = settings.kind === "value" ? settings.value.isMotionReduced === true : undefined;

  useEffect(() => {
    if (isEdgeAvailable && isMotionReduced !== undefined) {
      sayMotion(isMotionReduced);
    }
  }, [isEdgeAvailable, isMotionReduced]);

  return { isMotionReduced };
});
