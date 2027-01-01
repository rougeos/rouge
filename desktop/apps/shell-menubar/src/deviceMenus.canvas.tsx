// The Wi-Fi and Bluetooth menus as names come and go (T2748), each as it was, at the width of its
// rows, and as it is, with the least width the two share. Every network and device is made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Menu, Pressable, Preview } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { bluetoothFixture, fixtureDevice } from "@rouge-kit/shell-controls/bluetoothFixture";
import { DEVICE_MENU_WIDTH } from "@rouge-kit/shell-controls/menuNote";
import { bluetoothEntries } from "@rouge-kit/shell-controls/bluetoothMenu";
import { useBluetooth, type BluetoothController } from "@rouge-kit/shell-controls/useBluetooth";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useWifi, type WifiController } from "@rouge-kit/shell-controls/useWifi";
import { wifiEntries } from "@rouge-kit/shell-controls/wifiMenu";
import type { WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { tiwi } from "@rouge-kit/style";
import { BatteryStatus } from "./batteryStatus.tsx";
import { SoundStatus } from "./soundStatus.tsx";

//
// Constants.
//

const row = (name: string, more: Partial<WifiRow> = {}): WifiRow => ({
  key: name, name: { text: name, bytes: name }, security: "password", bars: 3, savedId: undefined,
  hasWrongPassword: false, isJoined: false, isGone: false, ...more,
});

const wifiOf = (rows: readonly WifiRow[], isOn = true): WifiController => ({
  shown: !isOn ? { kind: "off" } : rows.some((one) => one.isJoined) ? { kind: "joined", name: rows[0]!.name.text, bars: 3, internet: "usual" } : { kind: "notJoined" },
  isOn, cable: undefined, isHeldOff: false, rows, isBusy: false, failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
});

const SETTINGS = { isOffered: true, open: () => undefined };

const WIFI: readonly (readonly [string, WifiController])[] = [
  ["Wi-Fi: off", wifiOf([], false)],
  ["Wi-Fi: searching, nothing yet", wifiOf([])],
  ["Wi-Fi: one short name", wifiOf([row("Home", { savedId: "a", isJoined: true })])],
  ["Wi-Fi: long names (32 letters)", wifiOf([row("Harbor View Guest Network 5 GHz", { isJoined: true, savedId: "a" }), row("The Corner Cafe and Bakery Upstairs")])],
];

const BLUETOOTH: readonly (readonly [string, BluetoothController])[] = [
  ["Bluetooth: off", bluetoothFixture([], {}, "off")],
  ["Bluetooth: no device", bluetoothFixture([])],
  ["Bluetooth: one short name, connecting", bluetoothFixture([fixtureDevice("MX Mouse", "mouse", { link: "connecting" })])],
  ["Bluetooth: long names", bluetoothFixture([fixtureDevice("Studio Wireless Headphones (2nd gen)", "headphones", { link: "connected", battery: 70 }), fixtureDevice("Living Room Speaker", "speaker", { hasFailed: true })])],
];

const fakesOf = (wifi: WifiController, bluetooth: BluetoothController): readonly Fake[] => [
  fake(useWifi, () => wifi),
  fake(useBluetooth, () => bluetooth),
  fake(useSettingsRow, () => SETTINGS),
  fake(useSound, () => soundFixture()),
  fake(useBattery, () => ({ battery: { percentage: 82, state: "discharging", timeToEmpty: 3 * 3600, timeToFull: undefined } })),
];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
`;

const Cell = tiwi.view`
  flex
  flex-col
  gap-2
  w-[384px]
`;

const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  h-[230px]
  px-2
  pt-0.5
  bg-black
`;

const Trigger = tiwi(Pressable)`
  flex
  h-6
  w-6
  rounded-md
  bg-white/12
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Open: FC<{ readonly label: string; readonly today: boolean; readonly menu: "wifi" | "bluetooth" | "sound" | "battery"; readonly wifi?: WifiController; readonly bluetooth?: BluetoothController }> = props => {
  const { label, today, menu, wifi = WIFI[2]![1], bluetooth = BLUETOOTH[1]![1] } = props;
  return (
    <Cell role="none">
      <Label>{label}</Label>
      <Preview>
        <Fakes fakes={fakesOf(wifi, bluetooth)}>
          <Bar role="none" appearance="dark" style={menu === "sound" ? { h: 420 } : undefined}>
            {menu === "sound" ? <SoundStatus isMenuInitiallyOpen /> : menu === "battery" ? <BatteryStatus isMenuInitiallyOpen /> : (
              // The bar's own item has one key, and here are many: the same menu under a stand-in.
              <Menu label={label} align="end" isInitiallyOpen testID={`${today} ${label}`} minWidth={today ? undefined : DEVICE_MENU_WIDTH}
                entries={menu === "wifi" ? wifiEntries(wifi, SETTINGS) : bluetoothEntries(bluetooth, SETTINGS)} trigger={<Trigger label={label} />} onAction={() => undefined} />
            )}
          </Bar>
        </Fakes>
      </Preview>
    </Cell>
  );
};

//
// Entries.
//

const Pairs: FC<{ readonly menu: "wifi" | "bluetooth" }> = props => {
  const { menu } = props;
  return (
    <Page>
      {[true, false].map((today) => (
        <Page key={`${today}`}>
          <Label>{today ? "Today: as wide as the rows" : "New: never narrower than 280 pt"}</Label>
          <Line role="none">
            {menu === "wifi"
              ? WIFI.map(([label, wifi]) => <Open key={label} label={label} today={today} menu="wifi" wifi={wifi} />)
              : BLUETOOTH.map(([label, bluetooth]) => <Open key={label} label={label} today={today} menu="bluetooth" bluetooth={bluetooth} />)}
          </Line>
        </Page>
      ))}
    </Page>
  );
};

const OPTIONS = { group: "Desktop/Menu bar", size: [4 * 384 + 3 * 12 + 48, 2 * 300 + 48] as [number, number], padding: 24, background: "sunken" as const };

export const WifiWidth = entry("Menu bar: the Wi-Fi menu's width (T2748)", () => <Pairs menu="wifi" />, OPTIONS);

export const BluetoothWidth = entry("Menu bar: the Bluetooth menu's width (T2748)", () => <Pairs menu="bluetooth" />, OPTIONS);

export const BesideThem = entry("Menu bar: Sound's and the battery's menus beside them (T2748)", () => (
  <Line role="none">
    <Open label="Wi-Fi" today={false} menu="wifi" />
    <Open label="Bluetooth" today={false} menu="bluetooth" />
    <Open label="Sound" today={false} menu="sound" />
    <Open label="Battery" today={false} menu="battery" />
  </Line>
), { ...OPTIONS, size: [4 * 384 + 3 * 12 + 48, 500] });
