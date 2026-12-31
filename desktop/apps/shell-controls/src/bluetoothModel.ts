// What the Bluetooth item of the bar and the Bluetooth tile show of the service's state, and the rows
// of their menu (T2224). No words here.
import type { SystemValue } from "@rouge-kit/system";
import type { BluetoothDetails, BluetoothDevice, BluetoothState } from "@rouge-kit/system/bluetooth";

export type BluetoothShown =
  /** No item and no tile: no service, no adapter, or nothing read yet. */
  | { readonly kind: "absent" }
  /** It was there, and is not known now. */
  | { readonly kind: "unknown" }
  | { readonly kind: "there"; readonly isOn: boolean };

export function bluetoothShown(read: SystemValue<BluetoothState>, wasThere: boolean): BluetoothShown {
  if (read.kind === "unknown") return wasThere ? { kind: "unknown" } : { kind: "absent" };
  if (read.kind === "noService" || !read.value.hasAdapter) return { kind: "absent" };
  return { kind: "there", isOn: read.value.isOn };
}

/** What a person is left without. */
export type LostInput = "keyboard" | "pointer" | "both";

export function lostInput(isKeyboard: boolean, isPointer: boolean): LostInput | undefined {
  return isKeyboard && isPointer ? "both" : isKeyboard ? "keyboard" : isPointer ? "pointer" : undefined;
}

/** The rows of a menu that opens have the connected devices first, then the others, each in the
 *  service's order. While it is open no row moves under the pointer: what is new comes at the end. */
export function bluetoothRows(shown: readonly BluetoothDevice[], devices: readonly BluetoothDevice[]): readonly BluetoothDevice[] {
  const found = new Map(devices.map((device) => [device.device, device]));
  const kept = shown.flatMap((row) => found.get(row.device) ?? []);
  const listed = new Set(kept.map((row) => row.device));
  const added = devices.filter((device) => !listed.has(device.device));
  const rank = (device: BluetoothDevice) => (device.link === "connected" ? 0 : 1);
  return [...kept, ...added.sort((a, b) => rank(a) - rank(b))];
}

/** What the details say of the devices, for the tile's line. */
export function connectedDevices(details: BluetoothDetails | undefined): readonly BluetoothDevice[] {
  return details?.devices.filter((device) => device.link === "connected") ?? [];
}
