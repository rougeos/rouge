// The computer's Bluetooth as the bar's item and the column's tile show it, and what they ask of it: the
// controller of both (kit/docs/app-structure.md). The devices are followed only while the one that calls
// this says that somebody looks.
import { useCallback, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { useSystemValue } from "@rouge-kit/system";
import { bluetooth, type BluetoothDetails, type BluetoothDevice } from "@rouge-kit/system/bluetooth";
import { bluetoothRows, bluetoothShown, lostInput, type BluetoothShown, type LostInput } from "./bluetoothModel.ts";

//
// Types.
//

/** The last press's end, when it did not do what it asked. */
export type BluetoothFailure =
  | { readonly kind: "switch"; readonly isOn: boolean }
  | { readonly kind: "connect" | "disconnect"; readonly device: BluetoothDevice };

export interface BluetoothController {
  readonly shown: BluetoothShown;
  /** As last asked for while that is under way, so that a switch stays where it was put. */
  readonly isOn: boolean | undefined;
  /** Undefined while nobody looks, and while it is not known: never "no devices". */
  readonly details: BluetoothDetails | undefined;
  /** Empty until the menu is open and the devices are known. */
  readonly rows: readonly BluetoothDevice[];
  /** Bluetooth is being switched, or a device is connecting. */
  readonly isBusy: boolean;
  /** Switching off was pressed once and would leave the computer without this: the next press does
   *  it. */
  readonly leaving: LostInput | undefined;
  readonly failure: BluetoothFailure | undefined;
  readonly setOn: (isOn: boolean) => void;
  /** Says what switching off would leave the computer without, and switches nothing. */
  readonly warn: () => void;
  /** Connects a device that is not connected, and disconnects one that is. */
  readonly toggle: (device: BluetoothDevice) => void;
}

//
// Controller.
//

export const useBluetooth = controller(function useBluetooth(isMenuOpen: boolean, isFollowing: boolean): BluetoothController {
  const read = useSystemValue(bluetooth.state);
  const followed = useSystemValue(isFollowing ? bluetooth.details : undefined);
  const details = followed.kind === "value" ? followed.value : undefined;
  const wasThere = useRef(false);
  if (read.kind !== "unknown") {
    wasThere.current = read.kind === "value" && read.value.hasAdapter;
  }
  // What is being asked of the switch.
  const [asked, setAsked] = useState<boolean | undefined>(undefined);
  const isOn = asked ?? (read.kind === "value" ? read.value.isOn : undefined);
  const shownRows = useRef<readonly BluetoothDevice[]>([]);
  shownRows.current = isMenuOpen && isOn && details ? bluetoothRows(shownRows.current, details.devices) : [];

  const [isLeaving, setLeaving] = useState(false);
  // A warning is for this look only.
  const wasOpen = useRef(isMenuOpen);
  if (wasOpen.current && !isMenuOpen && isLeaving) {
    setLeaving(false);
  }
  wasOpen.current = isMenuOpen;
  const leaving = isLeaving && isOn && details ? lostInput(details.offLeavesNoKeyboard, details.offLeavesNoPointer) : undefined;

  const [failure, setFailure] = useState<BluetoothFailure | undefined>(undefined);
  const latest = useRef(0);

  const setOn = useCallback((isOn: boolean) => {
    if (!isOn) {
      // What it would leave is not known, so it cannot be said first: nothing is switched off.
      if (!details) return;
      if (!isLeaving && lostInput(details.offLeavesNoKeyboard, details.offLeavesNoPointer)) {
        setLeaving(true);
        return;
      }
    }
    const press = ++latest.current;
    setLeaving(false);
    setFailure(undefined);
    setAsked(isOn);
    void bluetooth.setPower(isOn).then((result) => {
      if (press !== latest.current) return;
      setAsked(undefined);
      // Not known: the state says what is so.
      if (result.kind === "refused" || result.kind === "unavailable") setFailure({ kind: "switch", isOn });
    });
  }, [details, isLeaving]);

  const warn = useCallback(() => setLeaving(true), []);

  const toggle = useCallback((device: BluetoothDevice) => {
    const kind = device.link === "connected" ? "disconnect" : "connect";
    const press = ++latest.current;
    setLeaving(false);
    setFailure(undefined);
    setAsked(undefined);
    void bluetooth[kind](device.device).then((result) => {
      if (press !== latest.current) return;
      if (result.kind === "refused" || result.kind === "unavailable") setFailure({ kind, device });
    });
  }, []);

  return {
    shown: bluetoothShown(read, wasThere.current),
    isOn,
    details,
    rows: shownRows.current,
    isBusy: asked !== undefined || !!details?.devices.some((device) => device.link === "connecting"),
    leaving,
    failure,
    setOn,
    warn,
    toggle,
  };
});
