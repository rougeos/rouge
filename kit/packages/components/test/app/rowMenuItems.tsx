// The menu of a list's rows and of a grid's items (test/row_menu_items.py; T2539): a List or an
// IconGrid, one at a time, inside a ContextMenu whose entries are made for the rows. The entries are
// asked for by the keys, which the readouts tell, as in rowMenu.tsx. "Soon" buttons act a moment
// later, while a menu is open.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { fileText } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, ContextMenu, IconGrid, List, Row as Line, type MenuEntry } from "../../src/index.ts";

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

const made = (prefix: string): readonly Item[] => Array.from({ length: 60 }, (_, i) => ({ id: `${prefix}${i}`, name: `File ${i}` }));
const ROWS = made("r");
const OTHER_FOLDER = made("n");
// Long enough for a press and its menu, on a slow runner.
const SOON_MS = 1500;

const keyOf = (item: Item) => item.id;
const nameOf = (item: Item) => item.name;
const iconOf = () => fileText;

/** Every list of rows the entries were asked for. */
const asked = new Set<string>();

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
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

const Pane = tiwi(Column)`
  w-[420px]
  h-[330px]
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [isGrid, setGrid] = useState(false);
  const [rows, setRows] = useState(ROWS);
  const [shut, setShut] = useState<readonly string[]>(["r2"]);
  const [selected, setSelected] = useState<readonly string[]>(["r1"]);
  const [draft, setDraft] = useState<string>();
  const [saved, setSaved] = useState("");
  const [done, setDone] = useState("");
  const [told, setTold] = useState("");

  const entriesFor = (keys: readonly string[]): MenuEntry[] => {
    asked.add(keys.join("+") || "none");
    if (keys.length === 0) {
      return [{ value: "new", label: "New Folder" }];
    }
    return [{ value: "act", label: `Act on ${keys.join("+")}` }, { value: "rename", label: "Rename" }];
  };
  const soon = (act: () => void) => () => {
    setTimeout(act, SOON_MS);
  };
  const remove = (key: string) => () => setRows(was => was.filter(row => row.id !== key));
  const tell = () => {
    setTold([...asked].join(","));
    asked.clear();
  };
  const edit = draft === undefined ? undefined : {
    item: "r1", label: "Name", text: "File 1", onChange: setDraft,
    onCommit: (text: string) => {
      setSaved(text);
      setDraft(undefined);
    },
    onCancel: () => setDraft(undefined),
  };

  return (
    <Page>
      <Pane>
        <ContextMenu label="File" entries={entriesFor} shouldFill testID="area" onAction={(value, keys) => setDone(`${value}:${keys.join("+")}`)}>
          {isGrid ? (
            <IconGrid testID="t" label="Files" items={rows} itemKey={keyOf} title={nameOf} icon={iconOf} className="grow"
              isDisabled={row => shut.includes(row.id)} edit={edit} selected={selected} onSelectionChange={setSelected} />
          ) : (
            <List testID="t" label="Files" selectionMode="multiple" edit={edit} selected={selected} onSelectionChange={setSelected}
              items={rows.map(row => ({ id: row.id, title: row.name, isDisabled: shut.includes(row.id) }))} />
          )}
        </ContextMenu>
      </Pane>
      <Line>
        <Button testID="do-tell" onPress={tell}>Tell</Button>
        <Button testID="do-none" onPress={() => setSelected([])}>None</Button>
        <Button testID="do-few" onPress={() => setRows(ROWS.slice(0, 4))}>Few</Button>
        <Button testID="do-all" onPress={() => { setRows(ROWS); setShut(["r2"]); setSelected(["r1"]); }}>All</Button>
        <Button testID="do-empty" onPress={() => setRows([])}>Empty</Button>
        <Button testID="do-edit" onPress={() => { setSaved(""); setDraft("File 1"); }}>Edit</Button>
      </Line>
      <Line>
        <Button testID="do-grid" onPress={() => { setGrid(true); setRows(ROWS); setShut(["r2"]); setSelected(["r1"]); }}>Grid</Button>
        <Button testID="do-forget" onPress={() => setDone("")}>Forget</Button>
        <Button testID="soon-remove-r5" onPress={soon(remove("r5"))}>Remove 5</Button>
        <Button testID="soon-remove-r9" onPress={soon(remove("r9"))}>Remove 9</Button>
        <Button testID="soon-shut-r6" onPress={soon(() => setShut(["r2", "r6"]))}>Shut 6</Button>
        <Button testID="soon-reverse" onPress={soon(() => setRows(was => [...was].reverse()))}>Reverse</Button>
        <Button testID="soon-folder" onPress={soon(() => setRows(OTHER_FOLDER))}>Folder</Button>
      </Line>
      <Out id="out-selected" value={selected.join("+")} />
      <Out id="out-done" value={done} />
      <Out id="out-asked" value={told} />
      <Out id="out-draft" value={draft ?? ""} />
      <Out id="out-saved" value={saved} />
    </Page>
  );
};

render(<App />);
