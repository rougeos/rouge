// The Wi-Fi menu, the same under the bar's item and the column's tile (T193: one dropdown for both):
// what the computer is connected by where that is not Wi-Fi (T3136), Wi-Fi's switch, then the networks near by with a check on the joined one. A network that
// needs a password is there and takes no press, until one can be typed (T1825).
import { ethernetPort, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type FilledIcon } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import type { NetworkBars } from "@rouge-kit/system";
import { menuNote } from "./menuNote.ts";
import type { SettingsRowController } from "./useSettingsRow.ts";
import type { WifiController } from "./useWifi.ts";
import { canJoin, type WifiShown } from "./wifiModel.ts";

//
// Constants.
//

const SIGNAL: Readonly<Record<NetworkBars, FilledIcon>> = { 1: wifiLow, 2: wifiHigh, 3: wifi };

/** Wi-Fi's own glyph, on the bar and on the tile (design/status-items.md, section 4.1). */
export function wifiGlyph(shown: WifiShown, isOn: boolean | undefined): FilledIcon {
  if (shown.kind === "joined") return SIGNAL[shown.bars];
  return isOn === false ? wifiOff : wifiZero;
}

export function wifiEntries(controller: WifiController, settings: SettingsRowController): MenuEntry[] {
  const { shown, isOn, rows, failure } = controller;
  // The way to Settings ends the menu in every state of it.
  const end: MenuEntry[] = settings.isOffered ? [{ separator: true }, { value: "settings", label: t`Wi-Fi Settings…` }] : [];
  // The first row where the computer is connected by something else: what is so, not a command. It is
  // drawn at full strength, as a warning's line is, so that it does not read as unavailable.
  const other = shown.kind === "cable" ? { label: t`Ethernet`, icon: ethernetPort } : undefined;
  const connection: MenuEntry[] = other
    ? [{ value: "connection", ...other, description: t`Connected`, isChecked: true, isDisabled: true, isWarning: true }, { separator: true }]
    : [];
  if (shown.kind === "unknown") {
    return [menuNote("unknown", t.string`Network Status Not Available`), ...end];
  }
  // A switch in the computer's own hardware holds Wi-Fi off, whatever was chosen here.
  const isHeldOff = shown.kind === "heldOff";
  const notes: MenuEntry[] = isHeldOff ? [menuNote("held-off", t.string`Turned Off by a Switch`)] : [];
  if (failure?.kind === "join") {
    const { name } = failure;
    notes.push(menuNote("failure", t.string`Couldn’t Join ${name}`));
  } else if (failure?.kind === "switch") {
    notes.push(menuNote("failure", failure.isOn ? t.string`Couldn’t Turn Wi-Fi On` : t.string`Couldn’t Turn Wi-Fi Off`));
  }
  if (isOn && shown.kind === "joined" && shown.internet !== "usual") {
    notes.push(menuNote("internet", shown.internet === "none" ? t.string`No Internet Connection` : t.string`Sign In Required`));
  }
  return [
    ...connection,
    { value: "switch", label: t`Wi-Fi`, isSwitchedOn: !isHeldOff && !!isOn, isDisabled: isHeldOff },
    ...notes,
    ...(rows.length > 0 ? [{ separator: true } as const] : []),
    // A row's place stands for it: nothing of a network's name is in an id.
    ...rows.map((row, i): MenuEntry => ({
      value: `join:${i}`,
      label: row.name.text,
      icon: SIGNAL[row.bars],
      isChecked: row.isJoined,
      isDisabled: !row.isJoined && !canJoin(row),
    })),
    ...end,
  ];
}

export const wifiPick = (controller: WifiController, settings: SettingsRowController) => (value: string): void => {
  if (value === "settings") {
    settings.open();
  } else if (value === "switch") {
    controller.setOn(!controller.isOn);
  } else if (value.startsWith("join:")) {
    const row = controller.rows[Number(value.slice("join:".length))];
    if (row) controller.join(row);
  }
};
