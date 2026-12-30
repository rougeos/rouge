import { controller } from "@rouge-kit/react";
import { useSystemValue, useSystemWrite, type appReopening, type SystemRefusal } from "@rouge-kit/system";

//
// Types.
//

export interface ReopeningController {
  /** Whether the apps that were open are opened again; undefined while that is not known. */
  readonly isOn: boolean | undefined;
  /** There is nothing that keeps the setting here, or it cannot be read. */
  readonly isUnavailable: boolean;
  readonly refusal: SystemRefusal | undefined;
  /** Undefined while it cannot be changed. */
  readonly onChange: ((isOn: boolean) => void) | undefined;
}

//
// Controller.
//

export const useReopening = controller(function useReopening(source: typeof appReopening.settings): ReopeningController {
  const value = useSystemValue(source);
  const { set, isPending, refusal } = useSystemWrite(source);
  return {
    isOn: value.kind === "value" ? value.value.isReopeningApps !== false : undefined,
    isUnavailable: value.kind === "noService" || value.kind === "unknown",
    refusal,
    onChange: value.kind === "value" && !isPending ? isOn => set({ isReopeningApps: isOn }) : undefined,
  };
});
