// The Bluetooth tile: what is connected, or why nothing is. A press switches Bluetooth on or off, and
// the chevron opens the same menu as the bar's item. Where switching off would leave no keyboard or
// pointer, a press opens that menu too, with what it would leave and "Turn Off Anyway".
import { useState, type FC, type Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { deviceName } from "@rouge-kit/system/bluetooth";
import { bluetoothEntries, bluetoothGlyph, bluetoothPick } from "./bluetoothMenu.ts";
import { connectedDevices, lostInput } from "./bluetoothModel.ts";
import { DEVICE_MENU_WIDTH } from "./menuNote.ts";
import { QuickTile, type QuickTileState } from "./quickTile.tsx";
import { useBluetooth } from "./useBluetooth.ts";
import { useSettingsRow } from "./useSettingsRow.ts";

//
// Props.
//

interface BluetoothTileProps {
  readonly toggleRef: Ref<HostNode>;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Component.
//

export const BluetoothTile: FC<BluetoothTileProps> = props => {
  const { toggleRef, isMenuInitiallyOpen, testID } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const [menuRequest, setMenuRequest] = useState(0);
  const controller = useBluetooth(isMenuOpen, true);
  const settings = useSettingsRow("bluetooth");
  const { shown, isOn, isBusy, details, setOn, warn } = controller;
  if (shown.kind === "absent") {
    return null;
  }
  const isHeldOff = details?.power === "offBySwitch";
  const isUnavailable = shown.kind === "unknown" || isHeldOff;
  const state: QuickTileState = isUnavailable ? "unavailable" : isBusy ? "busy" : isOn ? "on" : "off";
  const connected = connectedDevices(details);
  const count = connected.length;
  const status = shown.kind === "unknown" ? t`Not Available`
    : isHeldOff ? t`Off by a Switch`
    : !isOn ? (isBusy ? t`Turning On…` : t`Off`)
    : details?.devices.some((device) => device.link === "connecting") ? t`Connecting…`
    : count === 1 ? deviceName(connected[0]!)
    : count > 1 ? t`${count} Connected`
    : t`On`;

  return (
    <QuickTile
      label={t`Bluetooth`}
      status={status}
      icon={bluetoothGlyph(controller)}
      state={state}
      menuLabel={t`Bluetooth Options`}
      menu={bluetoothEntries(controller, settings)}
      menuMinWidth={DEVICE_MENU_WIDTH}
      isMenuInitiallyOpen={isMenuInitiallyOpen}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      menuOpenRequest={menuRequest}
      onToggle={() => {
        if (isOn && details && lostInput(details.offLeavesNoKeyboard, details.offLeavesNoPointer)) {
          warn();
          setMenuRequest(menuRequest + 1);
        } else {
          setOn(!isOn);
        }
      }}
      onMenu={bluetoothPick(controller, settings)}
      onMenuOpenChange={setIsMenuOpen}
    />
  );
};
