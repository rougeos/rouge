// Bluetooth on the canvas (T2224): the bar's item and the column's tile, each with its menu open, in
// the states of design/status-items.md, section 4.4. Both over a fake of their one controller, with
// made-up devices; a snapshot draws each in light and in dark.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { bluetoothFixture, fixtureDevice, fixtureHeadphones, NO_BLUETOOTH } from "@rouge-kit/shell-controls/bluetoothFixture";
import { BluetoothTile } from "@rouge-kit/shell-controls/bluetoothTile";
import { useBluetooth, type BluetoothController } from "@rouge-kit/shell-controls/useBluetooth";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { tiwi } from "@rouge-kit/style";
import { BluetoothStatus } from "./bluetoothStatus.tsx";

//
// Constants.
//

const KEYBOARD = fixtureDevice("Slate Keys", "keyboard", { link: "connected", battery: 45 });
const MOUSE = fixtureDevice("Field Mouse", "mouse");
const SPEAKER = fixtureDevice("Kitchen Speaker", "speaker");
const PAD = fixtureDevice(undefined, "gamepad");

const DEVICES = [fixtureHeadphones, KEYBOARD, MOUSE, SPEAKER, PAD];
const ONLY_KEYBOARD = [{ ...KEYBOARD, isLastKeyboard: true }, fixtureHeadphones, MOUSE];
const TWO_KEYBOARDS = [KEYBOARD, fixtureDevice("Travel Keys", "keyboard", { link: "connected" }), fixtureHeadphones, MOUSE];

//
// Controller.
//

// The switch works in a preview, so that a round can turn it, and warns as the real one does.
function useTurnable(given: BluetoothController): BluetoothController {
  const [isOn, setOn] = useState(given.isOn);
  const [isLeaving, setLeaving] = useState(given.leaving !== undefined);
  const losesKeyboard = !!given.details?.offLeavesNoKeyboard;
  return {
    ...given,
    shown: given.shown.kind === "there" ? { kind: "there", isOn: !!isOn } : given.shown,
    isOn,
    rows: isOn ? given.details?.devices ?? [] : [],
    leaving: isOn && isLeaving ? "keyboard" : undefined,
    warn: () => setLeaving(true),
    setOn: (next) => {
      if (!next && losesKeyboard && !isLeaving) return setLeaving(true);
      setLeaving(false);
      setOn(next);
    },
  };
}

//
// Props.
//

interface CaseProps {
  readonly controller: BluetoothController;
  /** The row whose submenu the bar's menu shows. */
  readonly submenu?: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

// The bar's black, with the item at its end, where the menu has its room below.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[360px]
  h-7
  px-4
  bg-black
`;

const Column = tiwi.view`
  flex
  flex-col
  items-end
  w-[460px]
  h-[460px]
  p-4
  bg-black
  rounded-xl
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { controller, submenu } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useBluetooth, () => useTurnable(controller)), fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined }))]}>
        <Page role="none">
          <Bar role="none">
            <BluetoothStatus isMenuInitiallyOpen initialSubmenu={submenu} />
          </Bar>
          <Column appearance="dark">
            <BluetoothTile toggleRef={() => undefined} isMenuInitiallyOpen testID="bluetooth-tile" />
          </Column>
        </Page>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Bluetooth", size: [900, 520] as [number, number], padding: 24, background: "sunken" as const };

export const Connected = entry("Devices connected", () => <Case controller={bluetoothFixture(DEVICES)} />, OPTIONS);

export const NoneConnected = entry("Nothing connected", () => <Case controller={bluetoothFixture(DEVICES.map(one => ({ ...one, link: "notConnected" as const, battery: undefined })))} />, OPTIONS);

export const Connecting = entry("Connecting", () => <Case controller={bluetoothFixture([{ ...MOUSE, link: "connecting" }, KEYBOARD, SPEAKER], { isBusy: true })} />, OPTIONS);

export const Failed = entry("Couldn't connect", () => <Case controller={bluetoothFixture([KEYBOARD, { ...SPEAKER, hasFailed: true }])} />, OPTIONS);

export const Refused = entry("A press that was refused", () => <Case controller={bluetoothFixture(DEVICES, { failure: { kind: "connect", device: SPEAKER } })} />, OPTIONS);

export const LongName = entry("A long name", () => <Case controller={bluetoothFixture([fixtureDevice("The Big Over-Ear Headphones in the Studio", "headphones", { link: "connected", battery: 100 }), MOUSE])} />, OPTIONS);

export const NoneYet = entry("No paired devices", () => <Case controller={bluetoothFixture([])} />, OPTIONS);

export const Off = entry("Off", () => <Case controller={bluetoothFixture(DEVICES, {}, "off")} />, OPTIONS);

export const HeldOff = entry("Off by a switch", () => <Case controller={bluetoothFixture(DEVICES, {}, "offBySwitch")} />, OPTIONS);

export const ForKeyboard = entry("On for the keyboard", () => <Case controller={bluetoothFixture(ONLY_KEYBOARD, {}, "onForKeyboard")} />, OPTIONS);

export const LeavingOnlyKeyboard = entry("Switching off the only keyboard", () => <Case controller={bluetoothFixture(ONLY_KEYBOARD, { leaving: "keyboard" })} />, OPTIONS);

export const DisconnectingOnlyKeyboard = entry("Disconnecting the only keyboard", () => <Case controller={bluetoothFixture(ONLY_KEYBOARD)} submenu="device:0" />, OPTIONS);

export const LeavingTwoKeyboards = entry("Switching off two keyboards", () => <Case controller={bluetoothFixture(TWO_KEYBOARDS, { leaving: "keyboard" })} />, OPTIONS);

// A wired or built-in keyboard stays, so nothing is said: the switch turns at once.
export const AnotherKeyboard = entry("Switching off, another keyboard stays", () => {
  const given = bluetoothFixture(DEVICES);
  return <Case controller={{ ...given, details: { ...given.details!, offLeavesNoKeyboard: false } }} />;
}, OPTIONS);

export const Unknown = entry("Status not known, no item", () => <Case controller={{ ...bluetoothFixture([]), shown: { kind: "unknown" }, isOn: undefined, details: undefined }} />, OPTIONS);

export const NoAdapter = entry("No adapter, nothing", () => <Case controller={NO_BLUETOOTH} />, OPTIONS);
