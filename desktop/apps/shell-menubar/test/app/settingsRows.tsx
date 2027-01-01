// The bar's items and the Wi-Fi tile whose menus end in a row to a page of Settings, over fakes of
// their controllers, and the real way to Settings (test/settings_rows.py, T2533). PAGES says which
// pages Settings has: unset, the real list; `one`, a list of the check's own with the battery's page
// alone; `all`, the real list and every page of these menus, so that each row can be pressed.
import type { FC } from "react";
import { BUILT_SETTINGS_PAGES } from "@rouge-kit/apps";
import { fake, Fakes, render } from "@rouge-kit/react";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { bluetoothFixture } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useWifi, type WifiController } from "@rouge-kit/shell-controls/useWifi";
import { WifiTile } from "@rouge-kit/shell-controls/wifiTile";
import { tiwi } from "@rouge-kit/style";
import { BatteryStatus } from "../../src/batteryStatus.tsx";
import { BluetoothStatus } from "../../src/bluetoothStatus.tsx";
import { TypingStatus } from "../../src/typingStatus.tsx";
import { useTyping } from "../../src/useTyping.ts";
import { WifiStatus } from "../../src/wifiStatus.tsx";

//
// Constants.
//

const built = BUILT_SETTINGS_PAGES as unknown as string[];
if (process.env.PAGES === "one") {
  built.splice(0, built.length, "battery");
} else if (process.env.PAGES === "all") {
  built.push("battery", "wifi", "bluetooth", "keyboard");
}

const WIFI: WifiController = {
  shown: { kind: "off" }, isOn: false, cable: undefined, isHeldOff: false, rows: [], isBusy: false, failure: undefined, question: undefined,
  setOn: () => undefined, join: () => undefined,
};

const BLUETOOTH = bluetoothFixture([]);

const TYPING = { methods: [{ layout: "us", name: "English (US)" }, { typing: "korean" }], on: 0, plain: undefined };

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-8
  p-4
`;

// The bar's black, which the items are drawn on.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  gap-2
  w-[360px]
  h-7
  bg-black
`;

//
// Component.
//

const App: FC = () => (
  <Fakes fakes={[
    fake(useWifi, () => WIFI),
    fake(useBluetooth, () => BLUETOOTH),
    fake(useTyping, () => ({ typing: TYPING, choose: () => undefined })),
    fake(useBattery, () => ({ battery: { percentage: 57, state: "discharging" as const, timeToEmpty: undefined, timeToFull: undefined } })),
  ]}>
    <Page>
      <Bar role="none">
        <TypingStatus />
        <BluetoothStatus />
        <WifiStatus />
        <BatteryStatus />
      </Bar>
      <WifiTile toggleRef={() => undefined} testID="tile" />
    </Page>
  </Fakes>
);

render(<App />);
