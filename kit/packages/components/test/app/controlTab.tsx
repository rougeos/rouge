// Control-Tab as an app's shortcut (test/control_tab_mac.py, T991): a window that says which tab it is
// at, whose next and previous tab are on Control-Tab and Shift-Control-Tab, with two fields.
import { useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "../../src/index.ts";

//
// Constants.
//

const NextTab = command("tabs.next", { title: "Next Tab" });
const PreviousTab = command("tabs.previous", { title: "Previous Tab" });
const KEYMAP = defineShortcuts([NextTab, PreviousTab], { "tabs.next": "Ctrl+Tab", "tabs.previous": "Ctrl+Shift+Tab" });

//
// Props.
//

interface TabsProps {
  readonly onMove: (by: number) => void;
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
  w-40
  h-8
  bg-fill-2
`;

//
// Component.
//

const Tabs: FC<TabsProps> = props => {
  const { onMove } = props;
  useCommandHandler(NextTab, () => onMove(1));
  useCommandHandler(PreviousTab, () => onMove(-1));
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [at, setAt] = useState(0);
  return (
    <CommandWindow registry={registry}>
      <Tabs onMove={by => setAt(n => n + by)} />
      <Layout testID="at" role="group" aria-label={`Tab ${at}`}>
        <Field testID="first" aria-label="First" />
        <Field testID="second" aria-label="Second" />
      </Layout>
    </CommandWindow>
  );
};

render(<App />);
