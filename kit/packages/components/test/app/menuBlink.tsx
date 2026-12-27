// A menu whose choice is said on standard error, and a button beside it (test/menu_blink.py,
// T1592): what the chosen row's blink may not change is when the choice and what is done next
// arrive.
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Row, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two" },
];

//
// Style.
//

const Page = tiwi(Row)`
  w-full
  h-full
  items-start
  justify-between
  p-3
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Menu label="Menu" entries={ENTRIES} testID="edge" trigger={<Button>Menu</Button>} onAction={v => console.error(`menu-blink: chose ${v}`)} />
    <Button testID="behind" onPress={() => console.error("menu-blink: pressed")}>Behind</Button>
  </Page>
);

render(<App />);
