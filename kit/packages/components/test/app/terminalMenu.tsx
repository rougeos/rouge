// A terminal with a command context menu around it, and two tabs (test/terminal_menu.py, T2989).
// "Ask" has the program ask for the mouse; after "End" the app answers that its input is over. Each
// thing that happens is a line on the error output, "tm: {…}".
import { useEffect, useRef, useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, item, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import {
  Button, CommandContextMenu, Tabs, TerminalView, useHasTerminalSelection, useTerminal, type TerminalHandle,
} from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const Mark = command("edit.mark", { title: "Mark" });
const KEYMAP = defineShortcuts([Mark], { "edit.mark": "Mod+M" });

/** Each engine reads its own half and leaves the other: the title says which it was. */
const ASKING = "t stand-in\n\u001b]0;real\u0007\n";
const TEXT = { real: "some words to select\r\n", "stand-in": "p some words to select\nn\n" };
const MOUSE = { real: "\u001b[?1000h\u001b[?1006h", "stand-in": "mode mouse on\n" };

type Engine = keyof typeof TEXT;

const say = (what: object) => console.error(`tm: ${JSON.stringify(what)}`);

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  flex-col
  bg-surface-1
`;

const Buttons = tiwi.view`
  flex-row
  gap-2
  p-2
`;

const Body = tiwi.view`
  flex-1
  flex-col
`;

//
// Component.
//

const Selected: FC<{ readonly terminal: TerminalHandle }> = props => {
  const { terminal } = props;
  const isSelected = useHasTerminalSelection(terminal);
  // Each drawing says itself.
  say({ drawn: isSelected });
  return null;
};

const send = (terminal: TerminalHandle, text: string) => void terminal.write(new TextEncoder().encode(text));
const nothing = () => {};
const refused = async () => false;

// The command's handler is under the window's registry.
const Handled: FC = () => {
  useCommandHandler(Mark, nothing);
  return null;
};

const Contents: FC = () => {
  const [tab, setTab] = useState("one");
  const engine = useRef<Engine>(undefined);
  const isOver = useRef(false);
  const terminal = useTerminal({
    onInput: async bytes => {
      say({ input: new TextDecoder().decode(bytes), isOver: isOver.current });
      return isOver.current ? "over" : "written";
    },
    onBell: nothing,
    onTitleChange: said => {
      if (!engine.current) {
        engine.current = said as Engine;
        say({ engine: said });
        terminal.reset();
        send(terminal, TEXT[engine.current]);
        terminal.goLive();
      }
    },
  });
  useEffect(() => send(terminal, ASKING), [terminal]);

  return (
    <Page>
      <Buttons>
        <Button testID="ask" onPress={() => send(terminal, MOUSE[engine.current!])}>Ask</Button>
        <Button testID="end" onPress={() => void (isOver.current = true)}>End</Button>
        <Button testID="all" onPress={() => terminal.selectAll()}>All</Button>
      </Buttons>
      <Tabs label="Tabs" testID="tabs" tabs={[{ id: "one", title: "One" }, { id: "two", title: "Two" }]} selected={tab}
        onSelect={(id, by) => {
          say({ tab: id, by });
          setTab(id);
        }} />
      <Selected terminal={terminal} />
      <Body testID="body">
        <CommandContextMenu label="Shell" items={[item(Mark)]} shouldFill testID="menu" onOpenChange={isOpen => say({ isOpen })}>
          <TerminalView terminal={terminal} label="Terminal" testID="term" onResize={async () => "written"} onInputRefused={nothing}
            onOpenLink={nothing} onConfirmPaste={refused} />
        </CommandContextMenu>
      </Body>
    </Page>
  );
};

const App: FC = () => (
  <CommandWindow registry={useCommandRegistry(KEYMAP)}>
    <Handled />
    <Contents />
  </CommandWindow>
);

render(<App />);
