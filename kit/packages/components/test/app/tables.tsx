// The list and the table under test (test/behaviour.py, table_checks): each with a readout of its
// selection and sort, driven with real pointer and keyboard input and read through the inspect
// interface.
import { useMemo, useState } from "react";
import { render } from "@rouge-kit/react";
import { fileText, folder } from "@rouge-kit/icons";
import { List, Table, type ListItem, type TableColumn, type TableSort } from "../../src/index.ts";

interface Row { id: string; name: string; size: number; locked?: boolean }
const NAMES = ["Apple", "Banana", "Cherry", "Charlie", "Date", "Elder", "Fig", "Grape", "Hazel", "Invoice"];
const rows = (n: number): Row[] => Array.from({ length: n }, (_, i) => ({ id: `r${i}`, name: `${NAMES[i % 10]} ${i}`, size: (i * 37) % 900, locked: n < 100 && i === 4 }));
const COLUMNS: TableColumn<Row>[] = [
  { id: "name", title: "Name", value: (r) => r.name, sortable: true },
  { id: "size", title: "Size", value: (r) => `${r.size} KB`, width: 90, numeric: true, sortable: true },
];
// Four columns, for the header's separators (T191): a press on a middle header hides the two
// beside it and leaves the third.
interface Doc { id: string; name: string; modified: string; size: number; kind: string }
const DOCS: Doc[] = Array.from({ length: 12 }, (_, i) => ({ id: `d${i}`, name: `${NAMES[i % 10]} ${i}`, modified: `Dec ${i + 1}, 2026`, size: (i * 53) % 900, kind: i % 3 ? "Document" : "Folder" }));
const DOC_COLUMNS: TableColumn<Doc>[] = [
  { id: "name", title: "Name", value: (d) => d.name, width: 150, sortable: true },
  { id: "modified", title: "Date Modified", value: (d) => d.modified, width: 130, sortable: true },
  { id: "size", title: "Size", value: (d) => `${d.size} KB`, width: 80, numeric: true },
  { id: "kind", title: "Kind", value: (d) => d.kind, sortable: true },
];

const ITEMS: ListItem[] = [
  { id: "a", title: "Alpha", icon: fileText, accessory: 3 },
  { id: "b", title: "Bravo", icon: folder },
  { id: "c", title: "Charlie", icon: fileText, disabled: true },
  { id: "d", title: "Delta", icon: fileText },
];

function Out({ id, v }: { id: string; v: unknown }) {
  return <text testID={id} role="status" aria-label={`${id}=${String(v)}`} className="text-xs">{`${id}=${String(v)}`}</text>;
}

function App() {
  const base = useMemo(() => rows(30), []);
  const long = useMemo(() => rows(10000), []);
  const [sel, setSel] = useState<string[]>([]);
  const [sort, setSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  const [longSel, setLongSel] = useState<string[]>([]);
  const [lsel, setLsel] = useState<string[]>([]);
  const sorted = useMemo(() => {
    if (!sort) return base;
    const k = (r: Row) => (sort.column === "size" ? r.size : Number(r.id.slice(1)));
    const out = [...base].sort((a, b) => k(a) - k(b));
    return sort.direction === "ascending" ? out : out.reverse();
  }, [base, sort]);
  const [docSort, setDocSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  return (
    <view className="flex flex-col gap-6 p-6 bg-surface-1 w-full h-full">
      <view className="flex flex-row gap-6">
        <view className="flex flex-col w-[300px] h-[300px] bg-surface-2 rounded-lg">
          <Table testID="t" label="Files" rows={sorted} rowKey={(r) => r.id} columns={COLUMNS} isDisabled={(r) => !!r.locked}
            onSelectionChange={setSel} sort={sort} onSort={setSort} />
        </view>
        <view className="flex flex-col w-[300px] h-[300px] bg-surface-2 rounded-lg">
          <Table testID="tl" label="Many" rows={long} rowKey={(r) => r.id} columns={COLUMNS} onSelectionChange={setLongSel} />
        </view>
        <view className="flex flex-col gap-4">
          <view className="flex flex-col w-[200px] h-[140px] bg-surface-2 rounded-lg">
            <List testID="l" label="Things" items={ITEMS} onSelectionChange={setLsel} />
          </view>
          <Out id="out-tsel" v={sel.join(",")} />
          <Out id="out-sort" v={sort ? `${sort.column}:${sort.direction}` : ""} />
          <Out id="out-long" v={longSel.length > 3 ? `${longSel.length} rows` : longSel.join(",")} />
          <Out id="out-lsel" v={lsel.join(",")} />
        </view>
      </view>
      <view className="flex flex-row gap-6">
        <view className="flex flex-col w-[560px] h-[240px] bg-surface-2 rounded-lg">
          <Table testID="r" label="Documents" rows={DOCS} rowKey={(d) => d.id} columns={DOC_COLUMNS} sort={docSort} onSort={setDocSort} />
        </view>
        <view className="flex flex-col gap-4">
          <Out id="out-docsort" v={docSort ? `${docSort.column}:${docSort.direction}` : ""} />
        </view>
      </view>
    </view>
  );
}

render(<App />);
