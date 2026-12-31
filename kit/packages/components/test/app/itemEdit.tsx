// A name edited in its place in a grid of icons, a list and a sidebar's list (test/item_edit.py;
// T2382). Return starts the edit of the selected item, "taken" is refused, and buttons move and
// remove items while the field is open (pressed by the check without moving the focus). "Names"
// shows items named by their names and sorted by them, as files are. Readouts: what was committed,
// refused and canceled, the selection, and how often the window's own commands ran.
import { useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { fileText } from "@rouge-kit/icons";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, drawnIcons, IconGrid, List, Row, type ItemEdit, type ListItem } from "../../src/index.ts";

//
// Types.
//

interface Item {
  readonly id: string;
  readonly name: string;
}

type View = "grid" | "list" | "rows";

//
// Constants.
//

const LONG = "quarterly figures and forecast for the northern region final version 3.txt";
const make = (n: number): readonly Item[] => Array.from({ length: n }, (_, i) => ({
  id: `n${String(i + 1).padStart(2, "0")}`, name: i === 2 ? LONG : `item ${i + 1}.txt`,
}));
const SETS = { few: make(6), base: make(40), many: make(200) };
// An item's key is its name.
const FILES: readonly Item[] = ["apple.txt", "grape.txt", "lemon.txt", "mango.txt", "peach.txt"].map(name => ({ id: name, name }));

const Rename = command("file.rename", { title: "Rename" });
const Close = command("file.close", { title: "Close" });
const KEYMAP = defineShortcuts([Rename, Close, ShowQuickLook], { "file.rename": "Enter", "file.close": "Escape", "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"] });

const keyOf = (item: Item) => item.id;
const nameOf = (item: Item) => item.name;
// The second item is a folder, whose icon is a drawing (drawn-icons.ts).
const iconOf = (item: Item) => (item.id === "n02" ? drawnIcons.folder : fileText);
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
  readonly onLook: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Bar = tiwi(Row)`
  shrink-0
  flex-wrap
  gap-controls
  p-2
`;

const Status = tiwi.text`
  w-8
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Status testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Status>;
};

const Keys: FC<KeysProps> = props => {
  const { onRename, onClose, onLook } = props;
  useCommandHandler(Rename, onRename);
  useCommandHandler(Close, onClose);
  useCommandHandler(ShowQuickLook, onLook);
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [view, setView] = useState<View>("grid");
  const [round, setRound] = useState(0);
  const [items, setItems] = useState(SETS.base);
  const [isNamed, setNamed] = useState(false);
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const [commits, setCommits] = useState<readonly string[]>([]);
  const [refusals, setRefusals] = useState(0);
  const [cancels, setCancels] = useState(0);
  const [renames, setRenames] = useState(0);
  const [closes, setCloses] = useState(0);
  const [looks, setLooks] = useState(0);
  const show = (next: View, set: readonly Item[], named: boolean) => {
    setView(next);
    setRound(n => n + 1);
    setItems(set);
    setNamed(named);
    setSelected([]);
    setEditing(undefined);
    setError(undefined);
    setCommits([]);
    setRefusals(0);
    setCancels(0);
    setRenames(0);
    setCloses(0);
    setLooks(0);
  };

  const item = items.find(({ id }) => id === editing);
  const edit: ItemEdit | undefined = item && {
    item: item.id,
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
  const rows: readonly ListItem[] = items.map(({ id, name }) => ({ id, title: name, icon: iconOf({ id, name }), subtitle: view === "rows" ? "Plain text" : undefined }));

  return (
    <CommandWindow registry={registry}>
      <Keys
        onRename={() => {
          setRenames(n => n + 1);
          setEditing(selected[0]);
        }}
        onClose={() => setCloses(n => n + 1)}
        onLook={() => setLooks(n => n + 1)}
      />
      <Page>
        <Bar role="none">
          <Button testID="do-grid" onPress={() => show("grid", SETS.base, false)}>Grid</Button>
          <Button testID="do-list" onPress={() => show("list", SETS.base, false)}>List</Button>
          <Button testID="do-rows" onPress={() => show("rows", SETS.base, false)}>Rows</Button>
          <Button testID="do-few" onPress={() => show(view, SETS.few, false)}>Few</Button>
          <Button testID="do-many" onPress={() => show(view, SETS.many, false)}>Many</Button>
          <Button testID="do-names" onPress={() => show(view, FILES, true)}>Names</Button>
          <Button testID="do-add" onPress={() => setItems([{ id: `a${items.length}`, name: "added.txt" }, ...items])}>Add</Button>
          <Button testID="do-reverse" onPress={() => setItems([...items].reverse())}>Reverse</Button>
          <Button testID="do-remove" onPress={() => setItems(items.filter(({ id }) => id !== editing))}>Remove</Button>
          <Out id="out-commits" value={commits.join(",")} />
          <Out id="out-refusals" value={String(refusals)} />
          <Out id="out-cancels" value={String(cancels)} />
          <Out id="out-renames" value={String(renames)} />
          <Out id="out-closes" value={String(closes)} />
          <Out id="out-looks" value={String(looks)} />
          <Out id="out-selected" value={selected.join(",")} />
        </Bar>
        {view === "grid" ? (
          <IconGrid key={round} label="Files" items={items} itemKey={keyOf} title={nameOf} icon={iconOf} selected={selected} edit={edit} shouldAutoFocus testID="grid" onSelectionChange={setSelected} />
        ) : (
          <List key={round} label="Files" items={rows} isInSidebar={view === "rows"} selected={selected} edit={edit} shouldAutoFocus testID={view} onSelectionChange={setSelected} />
        )}
      </Page>
    </CommandWindow>
  );
};

render(<App />);
