// Rows that open, for test/table_rows.py (T1661): a tree of two levels inside a menu for its rows,
// with the app holding which rows are open, the same rows flat, and a table where none can open.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Table, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly under?: readonly Item[];
}

const ITEMS: readonly Item[] = [
  { id: "a", name: "Alpha", under: [{ id: "a1", name: "Lantern", under: [{ id: "a11", name: "Zephyr" }] }, { id: "a2", name: "Meadow" }] },
  { id: "b", name: "Beta" },
  { id: "e", name: "Empty", under: [] },
  { id: "d", name: "Dim", under: [{ id: "d1", name: "Harbor" }] },
];
const FLAT: readonly Item[] = [{ id: "a", name: "Alpha" }, { id: "b", name: "Beta" }];
const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: r => r.name },
  { id: "id", title: "Id", value: r => r.id, width: 90 },
];
const rowKey = (r: Item) => r.id;
const childRows = (r: Item) => r.under;
const isDisabled = (r: Item) => r.id === "d";
const entriesFor = (keys: readonly string[]) => [{ value: "act", label: `Act on ${keys.join(" ")}` }];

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

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  h-[300px]
`;

const Small = tiwi.view`
  flex
  flex-col
  h-[90px]
`;

const Status = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Status testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Status>;
};

const App: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [expanded, setExpanded] = useState<readonly string[]>([]);
  const [entered, setEntered] = useState<readonly string[]>([]);

  return (
    <Page>
      <Pane>
        <ContextMenu label="Item" entries={entriesFor} shouldFill testID="area" onAction={() => {}}>
          <Table testID="t" label="Items" rows={ITEMS} rowKey={rowKey} childRows={childRows} columns={COLUMNS} isDisabled={isDisabled}
            expanded={expanded} onExpandedChange={setExpanded} selected={selected} onSelectionChange={setSelected}
            onOpen={keys => setEntered([...entered, ...keys])} className="grow" />
        </ContextMenu>
      </Pane>
      <Small>
        <Table testID="f" label="Flat" rows={FLAT} rowKey={rowKey} columns={COLUMNS} className="grow" />
      </Small>
      <Small>
        <Table testID="n" label="None Open" rows={FLAT} rowKey={rowKey} childRows={childRows} columns={COLUMNS} className="grow" />
      </Small>
      <Button testID="do-reset" onPress={() => { setSelected([]); setExpanded([]); setEntered([]); }}>Reset</Button>
      <Out id="out-selected" value={selected.join(",")} />
      <Out id="out-expanded" value={expanded.join(",")} />
      <Out id="out-entered" value={entered.join(",")} />
    </Page>
  );
};

render(<App />);
