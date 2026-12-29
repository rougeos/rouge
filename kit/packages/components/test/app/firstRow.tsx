// Where the keyboard stands with no row chosen (test/first_row.py, T2571): a long list, a long table
// and a long sidebar, none with a selection, each after a field for Tab to come from. The first row
// of each cannot be chosen, nor can one near the end, which takes a pointer's press to no effect.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, List, Row, Sidebar, Table, TextInput, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const IDS = Array.from({ length: 60 }, (_, i) => `r${i}`);
const OFF = new Set(["r0", "r58"]);
const ITEMS = IDS.map(id => ({ id, title: id, isDisabled: OFF.has(id) }));
const SECTIONS = [{ id: "all", title: "All", items: IDS.map(id => ({ id, label: id, isDisabled: OFF.has(id) })) }];
const ROWS = IDS.map(id => ({ id }));
const COLUMNS: readonly TableColumn<{ id: string }>[] = [{ id: "name", title: "Name", value: row => row.id }];

const keyOf = (row: { id: string }) => row.id;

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

const Boxes = tiwi(Row)`
  gap-4
`;

const Box = tiwi(Column)`
  w-[200px]
  h-[280px]
  gap-2
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Readout>;
};

const App: FC = () => {
  const [list, setList] = useState<readonly string[]>([]);
  const [table, setTable] = useState<readonly string[]>([]);
  const [side, setSide] = useState<string | null>(null);
  const none = () => {
    setList([]);
    setTable([]);
    setSide(null);
  };

  return (
    <Page>
      <Boxes>
        <Box>
          <TextInput testID="before-list" aria-label="Before the list" />
          <List testID="list" label="List" items={ITEMS} selected={list} onSelectionChange={setList} />
        </Box>
        <Box>
          <TextInput testID="before-table" aria-label="Before the table" />
          <Table testID="table" label="Table" rows={ROWS} rowKey={keyOf} isDisabled={row => OFF.has(row.id)} columns={COLUMNS} selected={table} onSelectionChange={setTable} />
        </Box>
        <Box>
          <TextInput testID="before-side" aria-label="Before the sidebar" />
          <Sidebar testID="side" label="Sidebar" sections={SECTIONS} selected={side} onSelect={setSide} />
        </Box>
      </Boxes>
      <Button testID="do-none" onPress={none}>None</Button>
      <Out id="list" value={list.join("+")} />
      <Out id="table" value={table.join("+")} />
      <Out id="side" value={side ?? ""} />
    </Page>
  );
};

render(<App />);
