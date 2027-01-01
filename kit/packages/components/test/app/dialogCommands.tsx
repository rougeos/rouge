// An open dialog takes the window's commands (test/dialog_commands.py, T3058; docs/commands.md,
// "Scopes and handlers"): a window with a command of its own, Select All handled by the app as in a
// file list, two panels that each do Step, and a dialog with a field and a command of its own, over
// which a second one opens with a surface of its own and unasked. What ran goes to its log: the
// inspect tree leaves out what is under a dialog. With DIALOG_COMMANDS_QUIT the app handles Quit.
import { useEffect, useState, type FC } from "react";
import {
  command, CommandScope, CommandWindow, defineShortcuts, item, role, SelectAll, separator, STANDARD_COMMANDS, STANDARD_SHORTCUTS,
  Quit, useCommandHandler, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CommandButton, Dialog, Row, TextInput } from "../../src/index.ts";

//
// Constants.
//

const New = command("file.new", { title: "New" });
const Ask = command("go.ask", { title: "Ask" });
const Step = command("go.step", { title: "Step" });
const Inside = command("go.inside", { title: "Inside" });
const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, New, Ask, Step, Inside], {
  ...STANDARD_SHORTCUTS, "file.new": "Mod+N", "go.ask": "Mod+O", "go.step": "Mod+D", "go.inside": "Mod+I",
});
const MENUS: readonly MenuBarMenu[] = [
  { title: "File", items: [item(New), separator, role("close"), role("quit")] },
  { title: "Edit", items: [role("undo"), role("redo"), role("cut"), role("copy"), role("paste"), role("selectAll")] },
];

//
// Props.
//

interface RunProps {
  readonly onRun: () => void;
}

interface AskProps {
  readonly onInside: () => void;
  readonly onOver: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

//
// Component.
//

const Stepper: FC<RunProps> = props => {
  const { onRun } = props;
  useCommandHandler(Step, onRun);
  return undefined;
};

const QuitHandler: FC<RunProps> = props => {
  const { onRun } = props;
  useCommandHandler(Quit, onRun);
  return undefined;
};

const AskContent: FC<AskProps> = props => {
  const { onInside, onOver } = props;
  const [name, setName] = useState("");
  useCommandHandler(Inside, onInside);
  return (
    <Column className="gap-2">
      <TextInput label="Name" value={name} spelling="off" shouldAutoFocus testID="ask-field" onChange={setName} />
      <Button testID="over-open" onPress={onOver}>More</Button>
    </Column>
  );
};

const Content: FC = () => {
  const [ran, setRan] = useState({ new: 0, selected: 0, inside: 0, quit: 0, steps: "" });
  const [isAsking, setIsAsking] = useState(false);
  const [isOver, setIsOver] = useState(false);
  const count = (what: "new" | "selected" | "inside" | "quit") => setRan(was => ({ ...was, [what]: was[what] + 1 }));
  const stepped = (side: string) => setRan(was => ({ ...was, steps: was.steps + side }));
  useCommandHandler(New, () => count("new"));
  useCommandHandler(Ask, () => setIsAsking(true));
  useCommandHandler(SelectAll, () => count("selected"));
  useEffect(() => {
    console.error(JSON.stringify({ event: "state", ...ran, ask: isAsking, over: isOver }));
  }, [ran, isAsking, isOver]);
  return (
    <Page>
      {process.env.DIALOG_COMMANDS_QUIT ? <QuitHandler onRun={() => count("quit")} /> : undefined}
      <Row className="gap-2">
        <CommandButton command={New} testID="new-button" />
        <CommandButton command={Ask} testID="ask-button" />
      </Row>
      <Row className="gap-2">
        <CommandScope name="left" isFocusScope>
          <Stepper onRun={() => stepped("l")} />
          <Button testID="left">Left</Button>
        </CommandScope>
        <CommandScope name="right" isFocusScope>
          <Stepper onRun={() => stepped("r")} />
          <Button testID="right">Right</Button>
        </CommandScope>
      </Row>
      {isAsking ? (
        <Dialog title="Ask" testID="ask" onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)}>
          <AskContent onInside={() => count("inside")} onOver={() => setIsOver(true)} />
        </Dialog>
      ) : undefined}
      {isOver ? <Dialog title="Over" testID="over" hasOwnSurface isUnasked onConfirm={() => setIsOver(false)} onCancel={() => setIsOver(false)} /> : undefined}
    </Page>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  return (
    <Window id="main" title="Dialog commands" initialSize={{ width: 520, height: 420 }} onClose={() => console.error(JSON.stringify({ event: "closed" }))}>
      <CommandWindow registry={registry}>
        <Content />
      </CommandWindow>
    </Window>
  );
};

render(<App />);
