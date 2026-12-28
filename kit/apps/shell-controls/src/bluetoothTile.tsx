// The Bluetooth tile: what is connected, or why nothing is. A press switches Bluetooth on or off, and
// the chevron opens the same menu as the bar's item. Where switching off would leave no keyboard or
// pointer, the first press only says so.
import { useState, type FC, type Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { deviceName } from "@rouge-kit/system/bluetooth";
import { bluetoothEntries, bluetoothGlyph, bluetoothPick } from "./bluetoothMenu.ts";
import { connectedDevices } from "./bluetoothModel.ts";
import { QuickTile, type QuickTileState } from "./quickTile.tsx";
import { useBluetooth } from "./useBluetooth.ts";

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
  const controller = useBluetooth(isMenuOpen, true);
  const { shown, isOn, isBusy, details, leaving, setOn } = controller;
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
    : leaving === "keyboard" ? t`Press Again: No Keyboard`
    : leaving === "pointer" ? t`Press Again: No Mouse`
    : leaving === "both" ? t`Press Again: No Input`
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
      menu={bluetoothEntries(controller)}
      isMenuInitiallyOpen={isMenuInitiallyOpen}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={() => setOn(!isOn)}
      onMenu={bluetoothPick(controller)}
      onMenuOpenChange={setIsMenuOpen}
    />
  );
};
