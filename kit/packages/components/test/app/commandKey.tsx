// Which key is Command (test/command_key.py, T1796): two fields, a list that takes several rows, a
// command on Mod+N with its written shortcut, and readouts of what each did.
import { useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, formatShortcut, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CommandMenu, List, Shortcut, type ListItem } from "../../src/index.ts";

//
// Constants.
//

const New = command("item.new", { title: "New" });
const KEYMAP = defineShortcuts([New], { "item.new": "Mod+N" });
const MENU = [{ kind: "command", command: New }] as const;
// Written while the module loads, before anything is drawn.
const AT_LOAD = formatShortcut("Mod+N");
const ROWS: readonly ListItem[] = [{ id: "r1", title: "One" }, { id: "r2", title: "Two" }, { id: "r3", title: "Three" }];

//
// Props.
//

interface NewsProps {
  readonly onNew: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Field = tiwi.input`
  w-60
  h-8
  bg-fill-2
`;

const Out = tiwi.text`
  text-xs
  text-primary
`;

const Hint = tiwi.view`
  flex
  flex-row
`;

const Rows = tiwi.view`
  flex
  flex-col
  h-40
`;

//
// Component.
//

const News: FC<NewsProps> = props => {
  const { onNew } = props;
  useCommandHandler(New, onNew);
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [count, setCount] = useState(0);
  const [picked, setPicked] = useState("");
  return (
    <CommandWindow registry={registry}>
      <News onNew={() => setCount(n => n + 1)} />
      <Layout>
        <Field testID="first" aria-label="First" />
        <Field testID="second" aria-label="Second" />
        <Out testID="out-new" aria-label={`out-new=${count}`}>{count}</Out>
        <Out testID="out-picked" aria-label={`out-picked=${picked}`}>{picked}</Out>
        <Out testID="out-at-load" aria-label={`out-at-load=${AT_LOAD}`}>{AT_LOAD}</Out>
        <CommandMenu testID="more" label="More" items={MENU} trigger={<Button testID="more-trigger">More</Button>} />
        <Hint testID="hint">
          <Shortcut shortcut="Mod+N" form="text" />
        </Hint>
        <Rows>
          <List testID="list" label="List" items={ROWS} selectionMode="multiple" onSelectionChange={ids => setPicked([...ids].sort().join(","))} />
        </Rows>
      </Layout>
    </CommandWindow>
  );
};

render(<App />);
