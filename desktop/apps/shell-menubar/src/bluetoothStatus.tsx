// Bluetooth's item at the bar's end, before Wi-Fi: on or off, and on a press the menu the column's tile
// has too. Nothing without the service or an adapter, and nothing while its state is not known. The
// devices are followed only while the menu is open, so the glyph does not say what is connected.
import { useState, type FC } from "react";
import { bluetooth, bluetoothOff } from "@rouge-kit/icons";
import { Menu } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { bluetoothEntries, bluetoothPick } from "@rouge-kit/shell-controls/bluetoothMenu";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { DEVICE_MENU_WIDTH } from "@rouge-kit/shell-controls/menuNote";
import { StatusItem } from "./statusItem.tsx";

//
// Props.
//

interface BluetoothStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  /** Previews only: this row's submenu showing. */
  readonly initialSubmenu?: string;
}

//
// Component.
//

export const BluetoothStatus: FC<BluetoothStatusProps> = props => {
  const { isMenuInitiallyOpen, initialSubmenu } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const controller = useBluetooth(isMenuOpen, isMenuOpen);
  const settings = useSettingsRow("bluetooth");
  const { shown, isOn } = controller;
  if (shown.kind !== "there") {
    return undefined;
  }
  const label = isOn ? t`Bluetooth` : t`Bluetooth off`;

  return (
    <Menu
      label={label}
      entries={bluetoothEntries(controller, settings)}
      align="end"
      minWidth={DEVICE_MENU_WIDTH}
      isInitiallyOpen={isMenuInitiallyOpen}
      defaultSubmenu={initialSubmenu}
      testID="menu-bar-bluetooth"
      anchor="menu-bar-bluetooth-shape"
      trigger={<StatusItem label={label} icon={isOn ? bluetooth : bluetoothOff} isFaint={false} testID="menu-bar-bluetooth-item" />}
      onAction={bluetoothPick(controller, settings)}
      onOpenChange={setIsMenuOpen}
    />
  );
};
