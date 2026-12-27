// A menu whose choice is said on standard error, a button and a field beside it (test/menu_blink.py,
// T1592): what the chosen row's blink may not change is when the choice and what is done next
// arrive.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Popover, Row, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two" },
  { value: "more", label: "More", submenu: [{ value: "deep", label: "Deep" }] },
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

const Field = tiwi.input`
  w-24
`;

//
// Component.
//

const App: FC = () => {
  const [text, setText] = useState("");
  const [isAsking, setIsAsking] = useState(false);
  const onAction = (v: string) => {
    console.error(`menu-blink: chose ${v}`);
    if (v === "one") setIsAsking(true);
  };
  const onChangeText = (next: string) => {
    setText(next);
    console.error(`menu-blink: typed ${next}`);
  };
  return (
    <Page>
      <Menu label="Menu" entries={ENTRIES} testID="edge" trigger={<Button>Menu</Button>} onAction={onAction} />
      <Button testID="behind" onPress={() => console.error("menu-blink: pressed")}>Behind</Button>
      <Field aria-label="Field" testID="field" value={text} onChangeText={onChangeText} />
      {isAsking ? (
        <Popover label="Ask" anchor="edge" testID="asking" onClose={() => setIsAsking(false)}>
          <Row>
            <Button onPress={() => console.error("menu-blink: first")}>First</Button>
            <Button onPress={() => console.error("menu-blink: second")}>Second</Button>
          </Row>
        </Popover>
      ) : undefined}
    </Page>
  );
};

render(<App />);
