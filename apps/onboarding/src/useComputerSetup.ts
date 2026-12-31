import { useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import {
  computer, current, keyboardLayouts, network, power, useSystemValue, write,
  type Battery, type KeyboardLayout, type NetworkConnection, type SystemValue,
} from "@rouge-kit/system";
import { useFirstAccount } from "@rouge-kit/system/first-account";
import {
  saveComputerAnswers, type ComputerAnswers, type ComputerReading, type ComputerSettings, type SaveFailure,
} from "./computerAnswers.ts";

//
// Types.
//

export interface ComputerSetupController {
  readonly isNew: boolean;
  readonly reading: ComputerReading;
  readonly layouts: readonly KeyboardLayout[];
  readonly battery: Battery | undefined;
  readonly connection: NetworkConnection | undefined;
  readonly isSaving: boolean;
  readonly failure: SaveFailure | undefined;
  readonly askAgain: (() => void) | undefined;
  readonly save: (answers: ComputerAnswers) => Promise<boolean> | undefined;
}

//
// Controller.
//

function valueOf<T>(reading: SystemValue<T>): T | undefined {
  return reading.kind === "value" ? reading.value : undefined;
}

export const useComputerSetup = controller(function useComputerSetup(
  settings: typeof computer | undefined,
): ComputerSetupController {
  const account = useFirstAccount();
  const language = useSystemValue(computer.language);
  const keyboard = useSystemValue(computer.keyboard);
  const timeZone = useSystemValue(computer.timeZone);
  const layouts = useSystemValue(keyboardLayouts);
  const battery = useSystemValue(power.battery);
  const connection = useSystemValue(network.connection);
  const isUnavailable = language.kind === "noService" || keyboard.kind === "noService"
    || layouts.kind === "noService" || (layouts.kind === "value" && !layouts.value.length);
  const pending = useRef(false);
  const [isSaving, setSaving] = useState(false);
  const [failure, setFailure] = useState<SaveFailure>();

  const save = (answers: ComputerAnswers) => {
    if (!mayConfirm() || !settings || account.kind !== "ready" || pending.current) {
      return undefined;
    }
    pending.current = true;
    setSaving(true);
    setFailure(undefined);
    const service: ComputerSettings = {
      read: () => ({ language: valueOf(current(settings.language)), keyboard: valueOf(current(settings.keyboard)) }),
      setLanguage: value => write(settings.language, value),
      setKeyboard: value => write(settings.keyboard, value),
    };
    return saveComputerAnswers(service, answers).then(reason => {
      setFailure(reason);
      return !reason;
    }, () => {
      setFailure("unknown");
      return false;
    }).finally(() => {
      pending.current = false;
      setSaving(false);
    });
  };

  return {
    isNew: account.kind === "ready",
    reading: { language: valueOf(language), keyboard: valueOf(keyboard), timeZone: valueOf(timeZone) },
    layouts: valueOf(layouts) ?? [],
    battery: valueOf(battery),
    connection: valueOf(connection),
    isSaving,
    failure: isUnavailable ? "unavailable" : failure,
    askAgain: account.kind === "notKnown" ? account.askAgain : undefined,
    save,
  };
});
