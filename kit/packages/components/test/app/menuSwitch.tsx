// A menu whose first row is a switch (test/menu_switch.py, T1897): what stands below it comes and
// goes as it is turned, and a note right under it has no icon while the rows after the separator
// have one. A Switch of its own stands beside the menu, for what the row is compared with. An open
// menu is modal and hides the page from the inspect tree, so the menu's last row says what the page
// says. The trigger stands in the middle, with room for the menu to either side, so that the edge
// it hangs from is the menu's own choice. With MENU_SWITCH_HELD the row's switch is disabled. With
// MENU_DETAIL the menu is instead the rows a status menu has beside its switch: a line that warns, a
// faded one, a row with a detail and a checked row that opens a submenu (T2224).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { wifi } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Switch, Text, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const IS_HELD = !!process.env.MENU_SWITCH_HELD;

const DETAILS: MenuEntry[] | undefined = process.env.MENU_DETAIL ? [
  { value: "warns", label: "HHHHHHHH", isDisabled: true, isWarning: true },
  { value: "fades", label: "HHHHHHHH", isDisabled: true },
  { value: "charged", label: "Charged", detail: "70%" },
  { value: "kept", label: "Kept", isChecked: true, submenu: [{ value: "drop", label: "Drop" }] },
] : undefined;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-center
  gap-3
  p-4
`;

//
// Component.
//

const App: FC = () => {
  const [isOn, setIsOn] = useState(!IS_HELD);
  const [turns, setTurns] = useState(0);
  const [picked, setPicked] = useState("");
  const [closings, setClosings] = useState(0);
  const entries: MenuEntry[] = [
    { value: "switch", label: "Wi-Fi", isSwitchedOn: isOn, isDisabled: IS_HELD },
    { value: "note", label: "A note", isDisabled: true },
    ...(isOn ? [{ separator: true } as const, { value: "one", label: "One", icon: wifi }, { value: "two", label: "A much longer row than the switch's", icon: wifi }] : []),
    { separator: true },
    { value: "state", label: `s:${isOn ? "on" : "off"} ${turns} ${picked || "none"} ${closings}`, isDisabled: true },
  ];
  const onAction = (value: string) => {
    if (value === "switch") {
      setIsOn((was) => !was);
      setTurns((n) => n + 1);
    } else {
      setPicked(value);
    }
  };
  return (
    <Page>
      <Menu testID="menu" label="Network" align="end" entries={DETAILS ?? entries} onAction={onAction} onOpenChange={(isOpen) => !isOpen && setClosings((n) => n + 1)} trigger={<Button>Network</Button>} />
      <Switch testID="plain" label="Plain" isInitiallyChecked />
      <Text testID="out-on" role="status" aria-label={`out-on=${isOn ? "on" : "off"}`}>{isOn ? "on" : "off"}</Text>
      <Text testID="out-turns" role="status" aria-label={`out-turns=${turns}`}>{turns}</Text>
      <Text testID="out-picked" role="status" aria-label={`out-picked=${picked || "none"}`}>{picked}</Text>
      <Text testID="out-closings" role="status" aria-label={`out-closings=${closings}`}>{closings}</Text>
    </Page>
  );
};

render(<App />);
