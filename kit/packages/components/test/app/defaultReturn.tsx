// Who takes Return where nothing is chosen in a List, a Table or a Sidebar (test/default_return.py,
// T3071): beside a default button that can be pressed, one that cannot, and none; with no rows; and
// in a dialog over a window and in a popover; what came of it goes to the log, with the keys that
// came to the window's own listeners. The field before the control brings the keyboard to it on Return, for a
// key that is held down. The "over" cases open what takes the keys over a control that has the keyboard:
// a popover of text, a menu of the bar and a context menu, nothing lit in either.
import { useEffect, useRef, useState, type FC } from "react";
import { addKeyListener, native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, ContextMenu, Dialog, List, MenuBar, Popover, Row, Sidebar, Table, TextInput, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const KINDS = ["list", "table", "side"] as const;
const CASES = ["on", "off", "none", "later", "empty", "arriving", "dialog-plain", "dialog-default", "popover-plain", "popover-default", "over-text", "over-menu", "over-context"] as const;
const ENTRIES = [{ value: "new", label: "New" }, { value: "close", label: "Close" }];
const IDS = ["r0", "r1", "r2"];
const ITEMS = IDS.map(id => ({ id, title: id }));
const ROWS = IDS.map(id => ({ id }));
const COLUMNS: readonly TableColumn<{ id: string }>[] = [{ id: "name", title: "Name", value: row => row.id }];

const keyOf = (row: { id: string }) => row.id;

//
// Props.
//

interface ControlProps {
  readonly kind: typeof KINDS[number];
  readonly isEmpty: boolean;
  readonly onChange: (chosen: string) => void;
}

interface LaterProps {
  readonly isInitiallyDisabled: boolean;
  readonly onPress: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Picks = tiwi(Row)`
  flex-wrap
  gap-2
`;

const Box = tiwi(Column)`
  w-[240px]
  h-[200px]
  gap-2
`;

//
// Component.
//

const Control: FC<ControlProps> = props => {
  const { kind, isEmpty, onChange } = props;
  const [selected, setSelected] = useState<readonly string[]>([]);
  const select = (keys: readonly string[]) => {
    setSelected(keys);
    onChange(keys.join("+"));
  };

  if (kind === "list") {
    return <List testID="control" label="List" items={isEmpty ? [] : ITEMS} selected={selected} shouldAutoFocus={false} onSelectionChange={select} />;
  }
  if (kind === "table") {
    return <Table testID="control" label="Table" rows={isEmpty ? [] : ROWS} rowKey={keyOf} columns={COLUMNS} selected={selected} onSelectionChange={select} />;
  }
  const sections = [{ id: "all", title: "All", items: isEmpty ? [] : IDS.map(id => ({ id, label: id })) }];
  return <Sidebar testID="control" label="Sidebar" sections={sections} selected={selected[0] ?? null} onSelect={id => select([id])} />;
};

// Holds whether the button can be pressed itself, so that enabling it draws nothing else again.
const Later: FC<LaterProps> = props => {
  const { isInitiallyDisabled, onPress } = props;
  const [isDisabled, setDisabled] = useState(isInitiallyDisabled);
  return (
    <Row>
      <Button testID="enable" onPress={() => setDisabled(false)}>Enable</Button>
      <Button testID="save" isDefault isDisabled={isDisabled} onPress={onPress}>Save</Button>
    </Row>
  );
};

const App: FC = () => {
  const [kind, setKind] = useState<typeof KINDS[number]>("list");
  const [at, setAt] = useState<typeof CASES[number]>("on");
  const [turn, setTurn] = useState(0);
  const [chosen, setChosen] = useState("");
  const [saves, setSaves] = useState(0);
  const [confirms, setConfirms] = useState(0);
  const [isFilled, setFilled] = useState(false);
  const [heard, setHeard] = useState(0);
  const [isOver, setOver] = useState(false);
  const box = useRef<HostNode>(null);
  useEffect(() => addKeyListener(key => {
    if (key.key === "Enter") setHeard(count => count + 1);
  }), []);
  const show = (next: typeof KINDS[number], nextAt: typeof CASES[number]) => {
    setKind(next);
    setAt(nextAt);
    setTurn(turn + 1);
    setChosen("");
    setSaves(0);
    setConfirms(0);
    setFilled(false);
    setHeard(0);
    setOver(false);
  };
  const isInDialog = at === "dialog-plain" || at === "dialog-default";
  const isInPopover = at === "popover-plain" || at === "popover-default";
  const control = <Box ref={box}><Control key={turn} kind={kind} isEmpty={at === "empty" || (at === "arriving" && !isFilled)} onChange={setChosen} /></Box>;

  console.error(JSON.stringify({ event: "state", chosen, saves, confirms, heard }));
  return (
    <Page>
      <Picks>
        {KINDS.flatMap(next => CASES.map(nextAt => (
          <Button key={`${next}-${nextAt}`} testID={`show-${next}-${nextAt}`} onPress={() => show(next, nextAt)}>{`${next} ${nextAt}`}</Button>
        )))}
      </Picks>
      <TextInput testID="before" label="Before" onSubmit={() => { void native.focusFirst(box); }} />
      {isInDialog || isInPopover ? <Button testID="behind" isDefault onPress={() => setSaves(count => count + 1)}>Behind</Button>
        : at === "over-context" ? <ContextMenu label="Rows" testID="context" entries={ENTRIES} onAction={() => {}}>{control}</ContextMenu> : control}
      {at === "over-text" && <Button testID="open-over" onPress={() => setOver(true)}>Open</Button>}
      {isOver && (
        <Popover label="Note" anchor="open-over" testID="over" onClose={() => setOver(false)}>Nothing here to press</Popover>
      )}
      {at === "over-menu" && <MenuBar testID="bar" menus={[{ title: "File", entries: ENTRIES }]} title={menu => <Button>{menu.title}</Button>} onAction={() => {}} />}
      {!isInDialog && !isInPopover && !at.startsWith("over") && at !== "none" && at !== "arriving" && <Later key={turn} isInitiallyDisabled={at === "off" || at === "later"} onPress={() => setSaves(count => count + 1)} />}
      {at === "arriving" && <Button testID="fill" onPress={() => setFilled(true)}>Fill</Button>}
      {isInPopover && (
        <Popover label="Pick" anchor="behind" testID="popover" onClose={() => show(kind, "on")}>
          {control}
          {at === "popover-default" && <Button testID="inside" isDefault onPress={() => setConfirms(count => count + 1)}>Choose</Button>}
        </Popover>
      )}
      {isInDialog && (
        <Dialog title="Pick" testID="dialog" hasNoDefaultButton={at === "dialog-plain"} onConfirm={() => setConfirms(count => count + 1)} onCancel={() => show(kind, "on")}>
          {control}
        </Dialog>
      )}
    </Page>
  );
};

render(<App />);
