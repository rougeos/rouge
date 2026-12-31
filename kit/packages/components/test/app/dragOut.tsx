// Rows and items that are dragged to another app's window (test/drag_out.py; T1627, T2888): a list
// of one file and one text, and a table, an icon grid and a list that have a selection, whose
// files stand beside DRAG_FILE. The text `state` says what is selected, the table's column width
// and whether a row is renamed. F2 renames the table's selected row.
import { useState, type FC } from "react";
import { render, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { file } from "@rouge-kit/icons";
import { dirname, join } from "node:path";
import { Column, IconGrid, List, Table, type ListItem, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const DRAGGED = process.env.DRAG_FILE ?? "/nowhere/dragged.txt";
const HERE = dirname(DRAGGED);

const ITEMS: readonly ListItem[] = [
  { id: "file", title: "A file", offer: { files: [DRAGGED] } },
  { id: "text", title: "A text", offer: { text: "Dragged text" } },
];

// Enough rows that the table scrolls.
const KEYS = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
const FOUR = KEYS.slice(0, 4);
// The third before the first: what a drag carries goes by the screen's order, not by this one.
const CHOSEN = ["c", "a"];

const FILES: readonly ListItem[] = FOUR.map((key) => ({ id: key, title: `List ${key}`, offer: { files: [join(HERE, `l-${key}`)] } }));

//
// Style.
//

const Page = tiwi(Column)`
  p-2
  gap-2
  w-full
  h-full
  bg-surface-1
`;

const Things = tiwi(Column)`
  h-16
`;

const TableBox = tiwi(Column)`
  h-32
`;

const GridBox = tiwi(Column)`
  h-32
`;

const FilesBox = tiwi(Column)`
  h-28
`;

const State = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const App: FC = () => {
  const [table, setTable] = useState<readonly string[]>(CHOSEN);
  const [grid, setGrid] = useState<readonly string[]>(CHOSEN);
  const [list, setList] = useState<readonly string[]>(CHOSEN);
  const [width, setWidth] = useState(150);
  const [renamed, setRenamed] = useState<string | undefined>(undefined);
  const columns: readonly TableColumn<string>[] = [
    { id: "name", title: "Name", value: (key) => `Row ${key}`, width, isResizable: true },
    { id: "kind", title: "Kind", value: () => "File" },
  ];
  const rename = (e: KeyDownEvent) => {
    if (e.key !== "F2" || table.length !== 1) {
      return false;
    }
    setRenamed(table[0]);
    return true;
  };

  return (
    <Page>
      <State testID="state">{`state ${JSON.stringify({ table, grid, list, width: width > 150, renamed })}`}</State>
      <Things>
        <List label="Things" items={ITEMS} testID="things" />
      </Things>
      <TableBox>
        <Table label="Table" rows={KEYS} rowKey={(key) => key} columns={columns} selected={table} offer={(key) => ({ files: [join(HERE, `t-${key}`)] })}
          edit={renamed === undefined ? undefined : { row: renamed, column: "name", label: "Name", text: "A long name to select in", onCommit: () => setRenamed(undefined), onCancel: () => setRenamed(undefined) }}
          testID="table" onSelectionChange={setTable} onColumnResize={(_, next) => setWidth(next)} onKeyDown={rename} />
      </TableBox>
      <GridBox>
        <IconGrid label="Grid" items={FOUR} itemKey={(key) => key} title={(key) => `Icon ${key}`} icon={() => file} iconSize={48} selected={grid}
          offer={(key) => ({ files: [join(HERE, `g-${key}`)] })} testID="grid" onSelectionChange={setGrid} />
      </GridBox>
      <FilesBox>
        <List label="Files" items={FILES} selected={list} testID="files" onSelectionChange={setList} />
      </FilesBox>
    </Page>
  );
};

render(<App />);
