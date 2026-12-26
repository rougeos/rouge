// The list and the table under test (test/behaviour.py, table_checks): each with a readout of its
// selection and sort, driven with real pointer and keyboard input and read through the inspect
// interface.
import { useEffect, useMemo, useState, type FC } from "react";
import { addKeyListener, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText, folder } from "@rouge-kit/icons";
import { List, Table, type ListItem, type TableColumn, type TableSort } from "../../src/index.ts";

//
// Types.
//

interface Row { id: string; name: string; size: number; locked?: boolean }
interface Doc { id: string; name: string; modified: string; size: number; kind: string }

//
// Constants.
//

const NAMES = ["Apple", "Banana", "Cherry", "Charlie", "Date", "Elder", "Fig", "Grape", "Hazel", "Invoice"];
const rows = (n: number): Row[] => Array.from({ length: n }, (_, i) => ({ id: `r${i}`, name: `${NAMES[i % 10]} ${i}`, size: (i * 37) % 900, locked: n < 100 && i === 4 }));
const COLUMNS: TableColumn<Row>[] = [
  { id: "name", title: "Name", value: (r) => r.name, isSortable: true },
  { id: "size", title: "Size", value: (r) => `${r.size} KB`, width: 90, isNumeric: true, isSortable: true },
];
// Four columns over 10,000 rows (T191): a press on a middle header hides the two separators
// beside it and leaves the third; the first three are resizable, their widths held here and shown
// in `out-widths`; Kind takes what is left.
const DOCS: Doc[] = Array.from({ length: 10000 }, (_, i) => ({ id: `d${i}`, name: `${NAMES[i % 10]} ${i}`, modified: `Dec ${(i % 28) + 1}, 2026`, size: (i * 53) % 900, kind: i % 3 ? "Document" : "Folder" }));
const WIDTHS = { name: 150, modified: 130, size: 80 };
const docColumns = (w: typeof WIDTHS): TableColumn<Doc>[] => [
  { id: "name", title: "Name", value: (d) => d.name, width: w.name, isSortable: true, isResizable: true },
  { id: "modified", title: "Date Modified", value: (d) => d.modified, width: w.modified, isSortable: true, isResizable: true },
  { id: "size", title: "Size", value: (d) => `${d.size} KB`, width: w.size, isNumeric: true, isResizable: true, maxWidth: 120 },
  { id: "kind", title: "Kind", value: (d) => d.kind, isSortable: true },
];

const ITEMS: ListItem[] = [
  { id: "a", title: "Alpha", icon: fileText, accessory: 3 },
  { id: "b", title: "Bravo", icon: folder },
  { id: "c", title: "Charlie", icon: fileText, isDisabled: true },
  { id: "d", title: "Delta", icon: fileText },
];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Readout = tiwi.text`
  text-xs
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-6
  p-6
  bg-surface-1
  w-full
  h-full
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-6
`;

const TablePane = tiwi.view`
  flex
  flex-col
  w-[300px]
  h-[300px]
  bg-surface-2
  rounded-lg
`;

const Side = tiwi.view`
  flex
  flex-col
  gap-4
`;

const ListPane = tiwi.view`
  flex
  flex-col
  w-[200px]
  h-[140px]
  bg-surface-2
  rounded-lg
`;

const WidePane = tiwi.view`
  flex
  flex-col
  w-[560px]
  h-[240px]
  bg-surface-2
  rounded-lg
`;

const RemountButton = tiwi.view`
  px-2
  py-1
  bg-fill-2
  rounded-md
`;

// A switch the test presses through the inspect interface: it takes no room.
const TestSwitch = tiwi.view`
  absolute
  left-0
  top-0
  size-0
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const base = useMemo(() => rows(30), []);
  const long = useMemo(() => rows(10000), []);
  const [sel, setSel] = useState<string[]>([]);
  const [sort, setSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  const [longSel, setLongSel] = useState<string[]>([]);
  const [lsel, setLsel] = useState<string[]>([]);
  // Every Space that reaches the window: what its commands would hear.
  const [spaces, setSpaces] = useState(0);
  useEffect(() => addKeyListener((e) => {
    if (e.key === " ") {
      setSpaces((n) => n + 1);
    }
  }), []);
  const sorted = useMemo(() => {
    if (!sort) return base;
    const k = (r: Row) => (sort.column === "size" ? r.size : Number(r.id.slice(1)));
    const out = [...base].sort((a, b) => k(a) - k(b));
    return sort.direction === "ascending" ? out : out.reverse();
  }, [base, sort]);
  const [docSort, setDocSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  const [widths, setWidths] = useState(WIDTHS);
  const [mount, setMount] = useState(0);
  // With `slow-widths`, the app answers each change of a width 40 ms late, as a busy app would.
  const [isSlow, setSlow] = useState(false);
  const resize = (column: string, width: number) => {
    const end = Date.now() + (isSlow ? 40 : 0);
    while (Date.now() < end) { /* busy */ }
    setWidths((w) => ({ ...w, [column]: width }));
  };
  return (
    <Page>
      <Line>
        <TablePane>
          <Table testID="t" label="Files" rows={sorted} rowKey={(r) => r.id} columns={COLUMNS} isDisabled={(r) => !!r.locked} look="fill"
            onSelectionChange={setSel} sort={sort ?? undefined} onSort={setSort} />
        </TablePane>
        <TablePane>
          <Table testID="tl" label="Many" rows={long} rowKey={(r) => r.id} columns={COLUMNS} onSelectionChange={setLongSel} />
        </TablePane>
        <Side>
          <ListPane>
            <List testID="l" label="Things" items={ITEMS} look="fill" onSelectionChange={setLsel} />
          </ListPane>
          <Out id="out-tsel" v={sel.join(",")} />
          <Out id="out-sort" v={sort ? `${sort.column}:${sort.direction}` : ""} />
          <Out id="out-long" v={longSel.length > 3 ? `${longSel.length} rows` : longSel.join(",")} />
          <Out id="out-lsel" v={lsel.join(",")} />
          <Out id="out-space" v={spaces} />
        </Side>
      </Line>
      <Line>
        <WidePane>
          <Table key={mount} testID="r" label="Documents" rows={DOCS} rowKey={(d) => d.id} columns={docColumns(widths)} sort={docSort ?? undefined} onSort={setDocSort}
            onColumnResize={resize} />
        </WidePane>
        <Side>
          <Out id="out-docsort" v={docSort ? `${docSort.column}:${docSort.direction}` : ""} />
          <Out id="out-widths" v={`${widths.name},${widths.modified},${widths.size}`} />
          <RemountButton testID="remount" role="button" aria-label="Remount" onPress={() => setMount((m) => m + 1)}>
            <Readout>Remount</Readout>
          </RemountButton>
          <TestSwitch testID="slow-widths" role="button" aria-label="Slow Widths" onPress={() => setSlow((v) => !v)} />
        </Side>
      </Line>
    </Page>
  );
};

render(<App />);
