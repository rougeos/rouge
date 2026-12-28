// A name edited in its row of a table (test/table_edit.py; T754): 200 rows under a table that
// renders again every 100 ms, as an app whose data changes does. Return starts the edit, "taken"
// is refused, and buttons change the rows while the field is open (pressed by the check without
// moving the focus). "Names" shows rows named by their names and sorted by them, as files are: a new
// name is a new row in another place, and the app selects it. Readouts: what was committed, refused
// and canceled, the selection, and how often the window's own Return and Escape commands ran.
import { useEffect, useMemo, useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Table, type TableColumn, type TableEdit } from "../../src/index.ts";

//
// Types.
//

interface Item {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const ITEMS: readonly Item[] = Array.from({ length: 200 }, (_, i) => ({ id: `r${i}`, name: `Item ${i}.txt` }));
// A row's key is its name.
const FILES: readonly Item[] = ["Apple.txt", "Grape.txt", "Lemon.txt", "Mango.txt", "Peach.txt"].map(name => ({ id: name, name }));
const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: item => item.name },
  { id: "id", title: "Key", value: item => item.id, width: 80 },
];

const Rename = command("file.rename", { title: "Rename" });
const Close = command("file.close", { title: "Close" });
const KEYMAP = defineShortcuts([Rename, Close], { "file.rename": "Enter", "file.close": "Escape" });

const rowKey = (item: Item) => item.id;
const byName = (a: Item, b: Item) => a.name.localeCompare(b.name);

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface KeysProps {
  readonly onRename: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[420px]
  h-[260px]
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const Keys: FC<KeysProps> = props => {
  const { onRename, onClose } = props;
  useCommandHandler(Rename, onRename);
  useCommandHandler(Close, onClose);
  return null;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [items, setItems] = useState(ITEMS);
  const [isNamed, setNamed] = useState(false);
  const [isReversed, setReversed] = useState(false);
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const [commits, setCommits] = useState<readonly string[]>([]);
  const [refusals, setRefusals] = useState(0);
  const [cancels, setCancels] = useState(0);
  const [renames, setRenames] = useState(0);
  const [closes, setCloses] = useState(0);
  const [, setTick] = useState(0);
  const rows = useMemo(() => (isReversed ? [...items].reverse() : items), [items, isReversed]);

  useEffect(() => {
    const timer = setInterval(() => setTick(n => n + 1), 100);
    return () => clearInterval(timer);
  }, []);

  const item = items.find(({ id }) => id === editing);
  const edit: TableEdit | undefined = item && {
    row: item.id,
    column: "name",
    label: "Name",
    text: item.name,
    initialSelection: { start: 0, end: item.name.lastIndexOf(".") },
    error,
    onChange: () => setError(undefined),
    onCommit: name => {
      if (name.startsWith("taken")) {
        setError("Name already in use.");
        setRefusals(n => n + 1);
        return;
      }
      setCommits([...commits, `${item.id}:${name}`]);
      const next = items.map(other => (other.id === item.id ? { id: isNamed ? name : item.id, name } : other));
      setItems(isNamed ? next.sort(byName) : next);
      if (isNamed) {
        setSelected([name]);
      }
      setEditing(undefined);
    },
    onCancel: () => {
      setCancels(n => n + 1);
      setError(undefined);
      setEditing(undefined);
    },
  };

  return (
    <CommandWindow registry={registry}>
      <Keys
        onRename={() => {
          setRenames(n => n + 1);
          setEditing(selected[0]);
        }}
        onClose={() => setCloses(n => n + 1)}
      />
      <Page>
        <Line>
          <Button testID="do-sort" onPress={() => setReversed(v => !v)}>Sort</Button>
          <Button testID="do-remove" onPress={() => setItems(items.filter(({ id }) => id !== selected[0]))}>Remove</Button>
          <Button testID="do-add" onPress={() => setItems([{ id: `n${items.length}`, name: "New.txt" }, ...items])}>Add</Button>
          <Button
            testID="do-names"
            onPress={() => {
              setNamed(true);
              setItems(FILES);
              setSelected([]);
            }}
          >
            Names
          </Button>
        </Line>
        <Pane>
          <Table label="Files" rows={rows} rowKey={rowKey} columns={COLUMNS} selected={selected} edit={edit} testID="t" onSelectionChange={setSelected} />
        </Pane>
        <Out id="out-commits" value={commits.join(",")} />
        <Out id="out-refusals" value={String(refusals)} />
        <Out id="out-cancels" value={String(cancels)} />
        <Out id="out-renames" value={String(renames)} />
        <Out id="out-closes" value={String(closes)} />
        <Out id="out-selected" value={selected.join(",")} />
      </Page>
    </CommandWindow>
  );
};

render(<App />);
