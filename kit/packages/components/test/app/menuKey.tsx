// A menu that a key opens and closes (test/menu_key.py, T1790): Control and the period stand for a
// key that leads to it, as the system menu's does. The focus starts in the field, so that where the
// keyboard goes back to can be seen; what was chosen is written under it. The first entry is
// switched off, so that the one highlighted at the opening is the first that can be chosen.
// MENU_KEY_FROM is the number of requests before the menu is mounted. Control and the comma do the same to
// a menu bar's `openRequest` (T1639): its first menu.
import { useEffect, useState, type FC } from "react";
import { addKeyListener, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, MenuBar, Text, TextInput, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "off", label: "Not Now", isDisabled: true },
  { value: "about", label: "About" },
  { value: "settings", label: "Settings" },
];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
  p-4
`;

//
// Component.
//

const App: FC = () => {
  const [request, setRequest] = useState(Number(process.env.MENU_KEY_FROM ?? 0));
  const [barRequest, setBarRequest] = useState(0);
  const [picked, setPicked] = useState("");
  useEffect(() => addKeyListener((k) => {
    if (k.ctrl && !k.repeat && k.key === ".") {
      setRequest((n) => n + 1);
    }
    if (k.ctrl && !k.repeat && k.key === ",") {
      setBarRequest((n) => n + 1);
    }
  }), []);
  return (
    <Page>
      <Menu testID="menu" label="Keyed" entries={ENTRIES} openRequest={request} onAction={setPicked} trigger={<Button>Keyed</Button>} />
      <TextInput testID="field" label="Field" shouldAutoFocus />
      <MenuBar
        testID="bar"
        menus={[{ id: "app", title: "App", entries: ENTRIES }, { id: "file", title: "File", entries: ENTRIES }]}
        openRequest={barRequest}
        title={({ title }) => <Button>{title}</Button>}
        onAction={setPicked}
      />
      <Text testID="picked" role="status" aria-label={`picked:${picked}`}>{picked}</Text>
    </Page>
  );
};

render(<App />);
