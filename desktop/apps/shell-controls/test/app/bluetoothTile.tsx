// The Bluetooth tile over a stand-in of its controller (test/bluetooth_tile.py, T2224): what a press
// does where switching off would leave no keyboard. An open menu is modal and hides the page from
// the inspect tree, so what was asked of the switch is also the tile's state once the menu is shut.
// With OTHER_KEYBOARD another keyboard stays.
import { useState, type FC } from "react";
import { fake, Fakes, render } from "@rouge-kit/react";
import { Text } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { bluetoothFixture, fixtureDevice } from "../../src/bluetoothFixture.ts";
import { BluetoothTile } from "../../src/bluetoothTile.tsx";
import { useBluetooth, type BluetoothController } from "../../src/useBluetooth.ts";

//
// Constants.
//

const KEYBOARD = fixtureDevice("Slate Keys", "keyboard", { link: "connected" });

const HAS_OTHER_KEYBOARD = !!process.env.OTHER_KEYBOARD;

//
// Controller.
//

// What was asked of the switch, for the page to say.
let tell: (asked: string) => void = () => undefined;

function useStandIn(): BluetoothController {
  const [isOn, setOn] = useState(true);
  const [isLeaving, setLeaving] = useState(false);
  const given = bluetoothFixture([KEYBOARD], {}, isOn ? "on" : "off");
  return {
    ...given,
    details: { ...given.details!, offLeavesNoKeyboard: isOn && !HAS_OTHER_KEYBOARD },
    leaving: isOn && isLeaving ? "keyboard" : undefined,
    warn: () => setLeaving(true),
    setOn: (next) => {
      tell(next ? "on" : "off");
      setOn(next);
    },
  };
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-end
  gap-3
  p-4
`;

//
// Component.
//

const App: FC = () => {
  const [asked, setAsked] = useState("");
  tell = (next) => setAsked((was) => `${was}${next};`);
  return (
    <Fakes fakes={[fake(useBluetooth, useStandIn)]}>
      <Page>
        <BluetoothTile toggleRef={() => undefined} testID="tile" />
        <Text testID="out-asked" role="status" aria-label={`out-asked=${asked || "nothing"}`}>{asked}</Text>
      </Page>
    </Fakes>
  );
};

render(<App />);
