// The Edit menu and the text field with the focus (test/edit_menu.py, T1094): two fields, a secure one,
// a long text and a list that copies its rows itself, with the edits in a menu bar, in a submenu, in a button's
// menu and in a context menu. Go > Second Field moves the focus. What the check reads and no field
// shows is in the readouts: how often the list copied, and how long the secure text is.
//
// EDIT_MENU_WINDOWS: the names of the windows to open, each with all of it and the same ids, as two
// documents of an app have them. None: the app's one window.
import { useRef, useState, type FC, type ReactNode } from "react";
import {
  command, CommandScope, CommandWindow, Copy, defineShortcuts, item, role, separator, STANDARD_COMMANDS, STANDARD_SHORTCUTS, submenu,
  useCommandHandler, useCommandRegistry, type MenuBarMenu, type MenuItem,
} from "@rouge-kit/commands";
import { native, quit, render, Window, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CommandContextMenu, CommandMenu, CommandMenuBar, List, Row, type ListItem } from "../../src/index.ts";

//
// Constants.
//

const SecondField = command("go.secondField", { title: "Second Field" });
const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, SecondField], { ...STANDARD_SHORTCUTS, "go.secondField": "none" });
const EDITS: readonly MenuItem[] = [role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll")];
const MENUS: readonly MenuBarMenu[] = [
  { title: "Edit", items: [...EDITS, separator, submenu("More", EDITS)] },
  { title: "Go", items: [item(SecondField)] },
];
const LINES = Array.from({ length: 40 }, (_, i) => `Line ${i + 1}`).join("\n");
const WINDOWS = (process.env.EDIT_MENU_WINDOWS ?? "").split(",").filter(Boolean);
const ROWS: readonly ListItem[] = [{ id: "r1", title: "One" }, { id: "r2", title: "Two" }];

//
// Props.
//

interface HandlerProps {
  readonly onRun: () => void;
}

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface ListPartProps {
  readonly children: ReactNode;
  readonly onCopy: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  pt-10
  px-4
  bg-surface-1
`;

const Field = tiwi.input`
  w-56
  h-8
  bg-fill-2
`;

const Long = tiwi(Field)`
  h-16
`;

const Area = tiwi.view`
  w-56
  h-10
  bg-fill-3
`;

const Rows = tiwi.view`
  w-56
  h-20
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const GoHandler: FC<HandlerProps> = props => {
  const { onRun } = props;
  useCommandHandler(SecondField, onRun);
  return undefined;
};

const CopyHandler: FC<HandlerProps> = props => {
  const { onRun } = props;
  useCommandHandler(Copy, onRun);
  return undefined;
};

/** The list's part of the window, which copies in its own way. */
const ListPart: FC<ListPartProps> = props => {
  const { children, onCopy } = props;
  return (
    <CommandScope name="list" isFocusScope>
      <CopyHandler onRun={onCopy} />
      {children}
    </CommandScope>
  );
};

const Content: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const [copied, setCopied] = useState(0);
  const [secret, setSecret] = useState(0);
  const second = useRef<HostNode>(null);

  return (
    <CommandWindow registry={registry}>
      <GoHandler onRun={() => { if (second.current) { native.focus(second.current); } }} />
      <Page>
        <Row className="gap-2">
          <CommandMenuBar registry={registry} testID="bar" title={menu => <Button>{menu.title}</Button>} />
          <CommandMenu label="Edits" items={EDITS} testID="tools" trigger={<Button>Tools</Button>} />
        </Row>
        <Field testID="first" role="textbox" aria-label="First" spelling="off" />
        <Field ref={second} testID="second" role="textbox" aria-label="Second" spelling="off" />
        <Field testID="secret" role="textbox" aria-label="Secret" secure onChangeText={text => setSecret(text.length)} />
        <Long testID="long" role="textbox" aria-label="Long" multiline spelling="off" defaultValue={LINES} />
        <CommandContextMenu label="Edits" items={EDITS} testID="area">
          <Area />
        </CommandContextMenu>
        <ListPart onCopy={() => setCopied(n => n + 1)}>
          <Rows>
            <List label="Rows" items={ROWS} testID="rows" />
          </Rows>
        </ListPart>
        <Out id="copied" value={String(copied)} />
        <Out id="secret" value={String(secret)} />
      </Page>
    </CommandWindow>
  );
};

const App: FC = () => {
  if (WINDOWS.length === 0) {
    return <Content />;
  }
  return WINDOWS.map(id => (
    <Window key={id} id={id} title={`Window ${id}`} initialSize={{ width: 420, height: 500 }} onClose={quit}>
      <Content />
    </Window>
  ));
};

render(<App />);
