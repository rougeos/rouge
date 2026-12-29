// Made-up Bluetooth devices for the desktop's canvas entries (T2224): a fake of the one controller
// (useBluetooth.ts) over a list of devices. No real device.
import { BluetoothName, type BluetoothDevice, type BluetoothPower, type DeviceKind } from "@rouge-kit/system/bluetooth";
import type { BluetoothController } from "./useBluetooth.ts";

export function fixtureDevice(name: string | undefined, kind: DeviceKind, more: Partial<BluetoothDevice> = {}): BluetoothDevice {
  return {
    device: `${kind} ${name}`, name: name === undefined ? undefined : new BluetoothName(name), number: 1, kind, link: "notConnected",
    hasFailed: false, battery: undefined, isLastKeyboard: false, isLastPointer: false, may: ["connect", "disconnect", "forget"], ...more,
  };
}

export const fixtureHeadphones = fixtureDevice("Aria Headphones", "headphones", { link: "connected", battery: 70 });

export function bluetoothFixture(
  devices: readonly BluetoothDevice[], more: Partial<BluetoothController> = {}, power: BluetoothPower = "on",
): BluetoothController {
  const isOn = power === "on" || power === "onForKeyboard";
  return {
    shown: { kind: "there", isOn }, isOn,
    details: {
      power,
      offLeavesNoKeyboard: isOn && devices.some((device) => device.kind === "keyboard" && device.link === "connected"),
      offLeavesNoPointer: false, devices,
    },
    rows: isOn ? devices : [], isBusy: false, leaving: undefined, failure: undefined, setOn: () => undefined, warn: () => undefined, toggle: () => undefined,
    ...more,
  };
}

/** A computer with no adapter: no item and no tile. */
export const NO_BLUETOOTH: BluetoothController = { ...bluetoothFixture([]), shown: { kind: "absent" }, isOn: undefined, details: undefined };
