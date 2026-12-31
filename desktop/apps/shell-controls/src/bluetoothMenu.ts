// The Bluetooth menu, the same under the bar's item and the column's tile, in the form of Wi-Fi's:
// the switch, then the paired devices, a check on a connected one.
import { bluetooth, bluetoothConnected, bluetoothOff, gamepad, headphones, keyboard, laptop, mouse, smartphone, speaker, type Icon } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import { deviceName, type BluetoothDevice, type DeviceKind } from "@rouge-kit/system/bluetooth";
import { connectedDevices, lostInput, type LostInput } from "./bluetoothModel.ts";
import { menuNote } from "./menuNote.ts";
import type { BluetoothController } from "./useBluetooth.ts";
import type { SettingsRowController } from "./useSettingsRow.ts";

//
// Constants.
//

const KINDS: Readonly<Record<DeviceKind, Icon>> = {
  keyboard, mouse, headphones, speaker, gamepad, phone: smartphone, computer: laptop, other: bluetooth,
};

/** Bluetooth's own glyph, on the tile (design/status-items.md, section 4.4). */
export function bluetoothGlyph(controller: BluetoothController): Icon {
  if (controller.isOn === false) return bluetoothOff;
  return connectedDevices(controller.details).length > 0 ? bluetoothConnected : bluetooth;
}

/** What is said before the last keyboard or pointer goes. */
export function lostWords(lost: LostInput): string {
  switch (lost) {
    case "keyboard":
      return t.string`Your keyboard will stop working.`;
    case "pointer":
      return t.string`Your mouse or trackpad will stop working.`;
    case "both":
      return t.string`Your keyboard and mouse will stop working.`;
  }
}

/** The faint words at a row's end: what is under way or went wrong, else the battery. A connection
 *  that failed and a press that was refused say it the same way. */
function detailOf(device: BluetoothDevice, failure: BluetoothController["failure"]): string | undefined {
  if (device.link === "connecting") return t.string`Connecting…`;
  const refused = failure && failure.kind !== "switch" && failure.device.device === device.device ? failure.kind : undefined;
  if (refused === "disconnect") return t.string`Couldn’t Disconnect`;
  if (refused === "connect" || device.hasFailed) return t.string`Couldn’t Connect`;
  if (device.battery === undefined) return undefined;
  const percent = device.battery;
  return t.string`${percent}%`;
}

const mayToggle = (device: BluetoothDevice) => device.may.includes(device.link === "connected" ? "disconnect" : "connect");

function rowOf(device: BluetoothDevice, i: number, failure: BluetoothController["failure"]): MenuEntry {
  const name = String(deviceName(device));
  const row = { value: `device:${i}`, label: name, icon: KINDS[device.kind], detail: detailOf(device, failure), isAmongMany: true };
  const lost = device.link === "connected" ? lostInput(device.isLastKeyboard, device.isLastPointer) : undefined;
  // A press closes a menu, so the last keyboard or pointer is disconnected from a submenu that says
  // first what that does.
  if (lost && mayToggle(device)) {
    return {
      ...row,
      isChecked: true,
      submenu: [{ ...menuNote(`lost:${i}`, lostWords(lost)), isWarning: true }, { value: `drop:${i}`, label: t.string`Disconnect Anyway`, description: lostWords(lost) }],
    };
  }
  return { ...row, isChecked: device.link === "connected", isDisabled: !mayToggle(device) };
}

export function bluetoothEntries(controller: BluetoothController, settings: SettingsRowController): MenuEntry[] {
  const { shown, isOn, details, rows, leaving, failure } = controller;
  // The way to Settings ends the menu in every state of it.
  const end: MenuEntry[] = settings.isOffered ? [{ separator: true }, { value: "settings", label: t`Bluetooth Settings…` }] : [];
  if (shown.kind === "unknown") {
    return [menuNote("unknown", t.string`Bluetooth Status Not Available`), ...end];
  }
  // A switch in the computer's own hardware holds Bluetooth off, whatever was chosen here.
  const isHeldOff = details?.power === "offBySwitch";
  const notes: MenuEntry[] = [];
  if (isHeldOff) notes.push(menuNote("held-off", t.string`Turned Off by a Switch`));
  if (details?.power === "noAdapter") notes.push(menuNote("no-adapter", t.string`No Bluetooth Adapter`));
  if (details?.power === "onForKeyboard") notes.push(menuNote("for-keyboard", t.string`On Because No Other Keyboard Is Connected`));
  if (leaving) {
    // The keys go past the warning to the item under it, which says it again for a reader.
    notes.push({ ...menuNote("leaving", lostWords(leaving)), isWarning: true }, { value: "off", label: t.string`Turn Off Anyway`, description: lostWords(leaving) });
  }
  if (failure?.kind === "switch") {
    notes.push(menuNote("failure", failure.isOn ? t.string`Couldn’t Turn Bluetooth On` : t.string`Couldn’t Turn Bluetooth Off`));
  }
  if (isOn && details && details.devices.length === 0) notes.push(menuNote("none", t.string`No Paired Devices`));
  // Before the devices are known nothing can be said of what switching off leaves.
  const cannotSwitch = isHeldOff || (!!isOn && !details);
  return [
    { value: "switch", label: t`Bluetooth`, isSwitchedOn: !isHeldOff && !!isOn, isDisabled: cannotSwitch },
    ...notes,
    ...(rows.length > 0 ? [{ separator: true } as const, { group: t.string`Devices` }] : []),
    // A row's place stands for it: nothing of a device's name is in an id.
    ...rows.map((device, i) => rowOf(device, i, failure)),
    ...end,
  ];
}

export const bluetoothPick = (controller: BluetoothController, settings: SettingsRowController) => (value: string): void => {
  if (value === "settings") {
    settings.open();
  } else if (value === "switch") {
    controller.setOn(!controller.isOn);
  } else if (value === "off") {
    controller.setOn(false);
  } else if (value.startsWith("device:") || value.startsWith("drop:")) {
    const device = controller.rows[Number(value.slice(value.indexOf(":") + 1))];
    if (device) controller.toggle(device);
  }
};
