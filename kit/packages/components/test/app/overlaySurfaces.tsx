// Menus in a surface of their own (test/overlay_surfaces.py, T535's spike): a small window with
// a menu at its bottom right, which leaves the window when it opens in a popup, a button under
// where the menu falls in the window (a press outside must not reach it), and a button the check
// presses through the inspect interface to make the menu's rows longer a moment later, once open.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const SHORT: MenuEntry[] = [
  { value: "alpha", label: "Alpha" },
  { value: "bravo", label: "Bravo" },
  { value: "charlie", label: "Charlie" },
  { value: "delta", label: "Delta" },
  { value: "echo", label: "Echo" },
];
// The rows change this long after the press on Longer: the check presses it, then opens the
// menu, so the rows change while the menu is open and with no press meanwhile.
const LONGER_AFTER_MS = 1500;
const LONG: MenuEntry[] = [
  ...SHORT,
  { value: "foxtrot", label: "Foxtrot" },
  { value: "golf", label: "Golf" },
  { value: "hotel", label: "Hotel" },
  { value: "india", label: "India" },
];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  justify-between
  w-full
  h-full
  p-3
  bg-surface-1
`;

const Top = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Bottom = tiwi.view`
  flex
  flex-row
  justify-end
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [picked, setPicked] = useState("none");
  const [presses, setPresses] = useState(0);
  const [isLong, setIsLong] = useState(false);
  return (
    <Page>
      <Top>
        <Button testID="behind" onPress={() => setPresses(presses + 1)}>Behind</Button>
        <Button testID="longer" onPress={() => setTimeout(() => setIsLong(!isLong), LONGER_AFTER_MS)}>Longer</Button>
        <Out id="out-picked" v={picked} />
        <Out id="out-presses" v={presses} />
      </Top>
      <Bottom>
        <Menu testID="edge" label="Edge" entries={isLong ? LONG : SHORT} onAction={setPicked} trigger={<Button>Edge</Button>} />
      </Bottom>
    </Page>
  );
};

render(<App />);
