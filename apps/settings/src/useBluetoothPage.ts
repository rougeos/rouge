// Bluetooth changes are requests. Only the live details say what is connected (T498).
import { useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import { current, useSystemValue, type SystemValue } from "@rouge-kit/system";
import type { Bluetooth, BluetoothDetails, BluetoothDevice, BluetoothResult } from "@rouge-kit/system/bluetooth";

type Change =
  | { readonly kind: "power"; readonly isOn: boolean }
  | { readonly kind: "connect" | "disconnect"; readonly device: BluetoothDevice };

interface Warning {
  readonly details: BluetoothDetails;
  readonly change: Change;
  readonly losesKeyboard: boolean;
  readonly losesPointer: boolean;
}

export interface BluetoothPageController {
  readonly value: SystemValue<BluetoothDetails>;
  readonly isOn: boolean | undefined;
  readonly pending: Change | undefined;
  readonly failure: Exclude<BluetoothResult, { kind: "done" }> | undefined;
  readonly warning: Warning | undefined;
  readonly onPower: ((isOn: boolean) => void) | undefined;
  readonly onDevice: (device: BluetoothDevice) => void;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

export function linkAction(device: BluetoothDevice): "connect" | "disconnect" | undefined {
  const action = device.link === "connected" ? "disconnect" : device.link === "notConnected" ? "connect" : undefined;
  return action && device.may.includes(action) ? action : undefined;
}

export const useBluetoothPage = controller(function useBluetoothPage(service: Bluetooth): BluetoothPageController {
  const value = useSystemValue(service.details);
  const details = value.kind === "value" ? value.value : undefined;
  const power = details?.power;
  const isOn = power === "on" || power === "onForKeyboard" ? true
    : power === "off" || power === "offBySwitch" ? false : undefined;
  const [pending, setPending] = useState<Change>();
  const [failure, setFailure] = useState<BluetoothPageController["failure"]>();
  const [warning, setWarning] = useState<Warning>();
  const active = useRef<((change: Change) => void) | undefined>(undefined);
  if (warning && warning.details !== details) {
    setWarning(undefined);
  }

  // A press belongs to one reading. Even before React draws a lost connection or a
  // different set of inputs, neither an old button nor its confirmation can act.
  const request = async (change: Change) => {
    if (!details || active.current !== request || current(service.details) !== value) {
      return;
    }
    if (change.kind === "power") {
      if (power === "offBySwitch" || isOn === undefined || isOn === change.isOn) {
        return;
      }
    } else if (!isOn || !details.devices.includes(change.device) || linkAction(change.device) !== change.kind) {
      return;
    }

    active.current = undefined;
    setFailure(undefined);
    // Turning off can remove two keyboards even when neither is the last on its own.
    const losesKeyboard = change.kind === "power" ? !change.isOn && details.offLeavesNoKeyboard
      : change.kind === "disconnect" && change.device.isLastKeyboard;
    const losesPointer = change.kind === "power" ? !change.isOn && details.offLeavesNoPointer
      : change.kind === "disconnect" && change.device.isLastPointer;
    if ((losesKeyboard || losesPointer) && change !== warning?.change) {
      setWarning({ details, change, losesKeyboard, losesPointer });
      return;
    }

    setWarning(undefined);
    setPending(change);
    try {
      const answer = await (change.kind === "power" ? service.setPower(change.isOn) : service[change.kind](change.device.device));
      if (answer.kind !== "done") {
        setFailure(answer);
      }
    } catch {
      setFailure({ kind: "notKnown" });
    } finally {
      setPending(undefined);
    }
  };

  useLayoutEffect(() => {
    active.current = pending ? undefined : request;
    return () => {
      active.current = undefined;
    };
  }, [request, pending]);

  return {
    value, isOn, pending, failure, warning,
    onPower: isOn === undefined || power === "offBySwitch" || pending || warning ? undefined
      : isOn => void request({ kind: "power", isOn }),
    onDevice: device => {
      const kind = linkAction(device);
      if (kind && !warning) {
        void request({ kind, device });
      }
    },
    onConfirm: () => {
      if (mayConfirm() && warning) {
        void request(warning.change);
      }
    },
    onCancel: () => {
      if (active.current === request && warning) {
        active.current = undefined;
        setWarning(undefined);
      }
    },
  };
});
