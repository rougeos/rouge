// The design round of T2360: a menu in which several rows can be on has taller rows, each with its
// sign in a disc, filled while the row is on. One entry to try, live, and one that shows the states,
// beside Wi-Fi's menu, where one row can be on and the check stays. The menus and tiles are the
// desktop's own, over made-up devices and apps.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Menu, Preview, type MenuEntry } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { bluetoothFixture, fixtureDevice } from "@rouge-kit/shell-controls/bluetoothFixture";
import { bluetoothEntries } from "@rouge-kit/shell-controls/bluetoothMenu";
import { KeepAwakeTile } from "@rouge-kit/shell-controls/keepAwakeTile";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useKeepAwake, type KeepAwakeApp } from "@rouge-kit/shell-controls/useKeepAwake";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { useWifi, type WifiController } from "@rouge-kit/shell-controls/useWifi";
import { wifiEntries } from "@rouge-kit/shell-controls/wifiMenu";
import type { BluetoothDevice } from "@rouge-kit/system/bluetooth";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { BluetoothStatus } from "./bluetoothStatus.tsx";
import { WifiStatus } from "./wifiStatus.tsx";

//
// Constants.
//

const SPEAKER = "The Big Speaker in the Upstairs Studio";

const devices = (on: readonly string[]): readonly BluetoothDevice[] => [
  fixtureDevice("Aria Headphones", "headphones", { link: on.includes("Aria Headphones") ? "connected" : "notConnected", battery: on.includes("Aria Headphones") ? 70 : undefined }),
  fixtureDevice("Slate Keys", "keyboard", { link: on.includes("Slate Keys") ? "connected" : "notConnected", battery: on.includes("Slate Keys") ? 45 : undefined }),
  fixtureDevice(SPEAKER, "speaker", { link: on.includes(SPEAKER) ? "connected" : "notConnected" }),
  fixtureDevice("Field Mouse", "mouse", { link: on.includes("Field Mouse") ? "connected" : "notConnected" }),
];

const app = (name: ApprovedApp, label: string, isOn: boolean): KeepAwakeApp => ({ id: `org.example.${name}`, name: label, icon: approvedIconFile(name), isStopped: !isOn });

const apps = (on: number) => [app("Photos", "Photos", on > 0), app("Files", "Files", on > 1), app("Notes", "Very Long Name Photo Library Importer", on > 2)];

const NETWORKS = ["Home", "Studio", "Corner Cafe"];

const SETTINGS = fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined }));

//
// Controller.
//

// A press turns a row on or off here as the real services would say back.
function useLiveBluetooth() {
  const [on, setOn] = useState<readonly string[]>(["Aria Headphones"]);
  const [isOn, setPower] = useState(true);
  return bluetoothFixture(devices(on), {
    setOn: setPower,
    toggle: (device) => {
      // A device's key in the fixture is its kind, then its name.
      const name = device.device.slice(device.kind.length + 1);
      setOn((was) => (was.includes(name) ? was.filter((one) => one !== name) : [...was, name]));
    },
  }, isOn ? "on" : "off");
}

function useLiveKeepAwake() {
  const [list, setList] = useState(() => apps(1));
  const [until, setUntil] = useState<number | undefined>(undefined);
  const setStopped = (id: string, isStopped: boolean) => setList((was) => was.map((one) => (one.id === id ? { ...one, isStopped } : one)));
  const setHour = (isOn: boolean) => setUntil(isOn ? Date.now() + 3600_000 : undefined);
  const toggle = () => {
    const isOn = until !== undefined || list.some((one) => !one.isStopped);
    setList((was) => was.map((one) => ({ ...one, isStopped: isOn })));
    setUntil(undefined);
  };
  return { apps: list, until, toggle, setStopped, setHour };
}

function useLiveWifi(): WifiController {
  const [joined, setJoined] = useState("Home");
  const [isOn, setOn] = useState(true);
  return {
    shown: isOn ? { kind: "joined", name: joined, bars: 3, internet: "usual" } : { kind: "off" }, isOn, isBusy: false, failure: undefined, question: undefined,
    rows: isOn ? NETWORKS.map((name) => ({
      key: name, name: { text: name, bytes: name }, security: "open" as const, bars: 3 as const, savedId: undefined, hasWrongPassword: false, isJoined: name === joined, isGone: false,
    })) : [],
    setOn, join: (row) => setJoined(row.name.text),
  };
}

const TRY_FAKES: readonly Fake[] = [
  fake(useBluetooth, useLiveBluetooth), fake(useKeepAwake, useLiveKeepAwake), fake(useWifi, useLiveWifi), SETTINGS, ...approvedIconFakes(),
];

//
// Props.
//

interface DevicesCaseProps {
  readonly title: string;
  readonly on: readonly string[];
  /** The row drawn as under the pointer. */
  readonly lit?: string;
  readonly testID: string;
}

interface AwakeCaseProps {
  readonly on: number;
  readonly hasHour?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-6
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-start
  w-[1440px]
`;

const Cell = tiwi.view`
  flex
  flex-col
  items-start
  w-[360px]
  h-[320px]
`;

// The bar's black, with the item at its end, where the menu has its room below.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[320px]
  h-7
  px-4
  bg-black
`;

// The Control Center's black, always dark.
const Black = tiwi.view`
  flex
  flex-col
  items-end
  w-[344px]
  h-[300px]
  p-4
  bg-black
  rounded-xl
`;

//
// Component.
//

const DevicesCase: FC<DevicesCaseProps> = props => {
  const { title, on, lit, testID } = props;
  const settings = { isOffered: true, open: () => undefined };
  return (
    <Cell role="none">
      <Menu label={title} entries={bluetoothEntries(bluetoothFixture(devices(on)), settings)} minWidth={240} isInitiallyOpen defaultSubmenu={lit} testID={testID} trigger={<Button>{title}</Button>} onAction={() => undefined} />
    </Cell>
  );
};

const AwakeCase: FC<AwakeCaseProps> = props => {
  const { on, hasHour, testID } = props;
  return (
    <Cell role="none">
      <Fakes fakes={[fake(useKeepAwake, () => ({ apps: apps(on), until: hasHour ? Date.now() + 3600_000 : undefined, toggle: () => undefined, setStopped: () => undefined, setHour: () => undefined }))]}>
        <Black appearance="dark">
          <KeepAwakeTile toggleRef={() => undefined} isMenuInitiallyOpen testID={testID} />
        </Black>
      </Fakes>
    </Cell>
  );
};

const WifiCase: FC = () => {
  const wifi = useLiveWifi();
  const entries: MenuEntry[] = wifiEntries(wifi, { isOffered: true, open: () => undefined });
  return (
    <Cell role="none">
      <Menu label="Wi-Fi: only one can be on" entries={entries} minWidth={240} isInitiallyOpen testID="marks-wifi" trigger={<Button>Wi-Fi: only one can be on</Button>} onAction={() => undefined} />
    </Cell>
  );
};

const TryIt: FC = () => (
  <Preview>
    <Fakes fakes={TRY_FAKES}>
      <Page role="none">
        <Bar role="none">
          <BluetoothStatus isMenuInitiallyOpen />
        </Bar>
        <Black appearance="dark">
          <KeepAwakeTile toggleRef={() => undefined} isMenuInitiallyOpen testID="marks-try-awake" />
        </Black>
        <Bar role="none">
          <WifiStatus isMenuInitiallyOpen />
        </Bar>
      </Page>
    </Fakes>
  </Preview>
);

const States: FC = () => (
  <Preview>
    <Fakes fakes={approvedIconFakes()}>
      <Grid role="none">
        <DevicesCase title="Bluetooth, none on" on={[]} testID="marks-none" />
        <DevicesCase title="Bluetooth, one on" on={["Aria Headphones"]} testID="marks-one" lit="device:1" />
        <DevicesCase title="Bluetooth, three on" on={["Aria Headphones", "Slate Keys", SPEAKER]} testID="marks-three" lit="device:0" />
        <WifiCase />
        <AwakeCase on={0} testID="marks-awake-none" />
        <AwakeCase on={1} testID="marks-awake-one" />
        <AwakeCase on={3} hasHour testID="marks-awake-three" />
      </Grid>
    </Fakes>
  </Preview>
);

//
// Entries.
//

const OPTIONS = { group: "Desktop/Menu marks", padding: 24, background: "sunken" as const };

export const Try = entry("Discs: try it", () => <TryIt />, { ...OPTIONS, size: [1090, 380] as [number, number] });

export const AllStates = entry("Discs: the states", () => <States />, { ...OPTIONS, size: [1490, 690] as [number, number] });
