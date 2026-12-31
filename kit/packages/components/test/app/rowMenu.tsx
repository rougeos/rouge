// The menu of a table's rows (test/row_menu.py; T1670): a table of 60 rows inside a ContextMenu whose
// entries are made for the rows, and one inside a ContextMenu with a plain list, as before. The entries
// are asked for by the keys of the rows, which the readouts tell: what the menu that is open is about,
// what was chosen for which rows, and every answer the function was asked for since the last time.
// "Rename" opens a dialog, which takes the keyboard. "Soon" buttons act a moment later, while a menu is open, and "On Choice" in the frame a choice waits for.
import { useState, type FC } from "react";
import { native, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, ContextMenu, Dialog, Row as Line, Table, type MenuEntry, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Row {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const ROWS: readonly Row[] = Array.from({ length: 60 }, (_, i) => ({ id: `r${i}`, name: `File ${i}` }));
const COLUMNS: readonly TableColumn<Row>[] = [{ id: "name", title: "Name", value: row => row.name }];
const PLAIN: MenuEntry[] = [{ value: "cut", label: "Cut" }, { value: "copy", label: "Copy" }];
// Long enough for a press and its menu, on a slow runner.
const SOON_MS = 1500;

const keyOf = (row: Row) => row.id;

/** Every list of rows the entries were asked for. */
const asked = new Set<string>();

/** What happens between the next choice in a menu and what the choice does, a frame later. */
let onNextChoice: (() => void) | undefined;
const afterDrawn = native.afterDrawn;
native.afterDrawn = (node, run) => {
  afterDrawn(node, run);
  onNextChoice?.();
  onNextChoice = undefined;
};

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
  h-[260px]
`;

const PlainPane = tiwi(Column)`
  w-[420px]
  h-[110px]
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
  const [rows, setRows] = useState(ROWS);
  const [shut, setShut] = useState<readonly string[]>(["r2"]);
  const [selected, setSelected] = useState<readonly string[]>(["r1"]);
  const [hasBlank, setHasBlank] = useState(true);
  const [draft, setDraft] = useState<string>();
  const [done, setDone] = useState("");
  const [plain, setPlain] = useState("");
  const [told, setTold] = useState("");
  const [isAsking, setAsking] = useState(false);

  const entriesFor = (keys: readonly string[]): MenuEntry[] => {
    asked.add(keys.join("+") || "none");
    if (keys.length === 0) {
      return hasBlank ? [{ value: "new", label: "New Folder" }] : [];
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

  return (
    <Page>
      <Pane>
        <ContextMenu label="File" entries={entriesFor} shouldFill testID="area" onAction={(value, keys) => { setDone(`${value}:${keys.join("+")}`); setAsking(value === "rename"); }}>
          <Table testID="t" label="Files" rows={rows} rowKey={keyOf} columns={COLUMNS} className="grow"
            isDisabled={row => shut.includes(row.id)}
            edit={draft === undefined ? undefined : {
              row: "r1", column: "name", label: "Name", text: draft, onCommit: () => setDraft(undefined), onCancel: () => setDraft(undefined),
            }}
            selected={selected} onSelectionChange={setSelected} />
        </ContextMenu>
      </Pane>
      <PlainPane>
        <ContextMenu label="Edit" entries={PLAIN} shouldFill testID="plain" onAction={setPlain}>
          <Table testID="p" label="Others" rows={ROWS.slice(0, 2)} rowKey={keyOf} columns={COLUMNS} className="grow" />
        </ContextMenu>
      </PlainPane>
      <Line>
        <Button testID="do-tell" onPress={tell}>Tell</Button>
        <Button testID="do-none" onPress={() => setSelected([])}>None</Button>
        <Button testID="do-few" onPress={() => setRows(ROWS.slice(0, 4))}>Few</Button>
        <Button testID="do-all" onPress={() => setRows(ROWS)}>All</Button>
        <Button testID="do-empty" onPress={() => setRows([])}>Empty</Button>
        <Button testID="do-no-blank" onPress={() => setHasBlank(false)}>No blank</Button>
        <Button testID="do-edit" onPress={() => setDraft("File 1")}>Edit</Button>
      </Line>
      <Line>
        <Button testID="do-forget" onPress={() => setDone("")}>Forget</Button>
        <Button testID="soon-remove-r5" onPress={soon(remove("r5"))}>Remove 5</Button>
        <Button testID="soon-remove-r9" onPress={soon(remove("r9"))}>Remove 9</Button>
        <Button testID="soon-shut-r6" onPress={soon(() => setShut(["r2", "r6"]))}>Shut 6</Button>
        <Button testID="on-choice-remove-r7" onPress={() => { onNextChoice = remove("r7"); }}>On Choice</Button>
        <Button testID="soon-reverse" onPress={soon(() => setRows(was => [...was].reverse()))}>Reverse</Button>
      </Line>
      {isAsking ? <Dialog title="Rename" onConfirm={() => setAsking(false)} onCancel={() => setAsking(false)} /> : undefined}
      <Out id="out-selected" value={selected.join("+")} />
      <Out id="out-done" value={done} />
      <Out id="out-plain" value={plain} />
      <Out id="out-asked" value={told} />
      <Out id="out-draft" value={draft ?? ""} />
    </Page>
  );
};

render(<App />);
