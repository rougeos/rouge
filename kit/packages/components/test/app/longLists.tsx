// A list, a table and a sidebar far longer than their view, for what a screen reader is told of rows
// that are not drawn (test/assistive.py, T1121). A row's name holds its place: "Row 18" is the 18th.
// The sidebar's rows stand under two headings, which are no rows.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, List, Row, Sidebar, Table, type ListItem, type SidebarItem, type SidebarSection, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Entry {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const LONG = 12_000;
const HALF = 30;
const entries = (count: number, from = 0): Entry[] => Array.from({ length: count }, (_, i) => ({ id: `r${from + i + 1}`, name: `Row ${from + i + 1}` }));
const ROWS = entries(LONG);
const ITEMS: ListItem[] = ROWS.map((r) => ({ id: r.id, title: r.name }));
const COLUMNS: TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (r) => r.name }];
const half = (from: number): SidebarItem[] => entries(HALF, from).map((r) => ({ id: r.id, label: r.name }));
const SECTIONS: SidebarSection[] = [
  { id: "first", title: "First Half", items: half(0) },
  { id: "second", title: "Second Half", items: half(HALF) },
];

//
// Style.
//

const Layout = tiwi(Row)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Case = tiwi(Column)`
  w-[200px]
  h-full
  bg-surface-2
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Layout>
      <Case><List testID="list" label="Long list" items={ITEMS} /></Case>
      <Case><Table testID="table" label="Long table" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} /></Case>
      <Case><Sidebar testID="sidebar" label="Long sidebar" sections={SECTIONS} /></Case>
    </Layout>
  );
};

render(<App />);
