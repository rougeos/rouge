// Lists, tables and sidebars in each selection look, for the focus ring rule (test/focusring.py,
// T164): the accent look draws no ring while a row is selected, the gray look does, and an accent
// list with nothing selected keeps the ring around itself. Each has its second row selected (none
// for `fl-none`).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, List, Row, Sidebar, Table, type ListItem, type SidebarSection, type TableColumn } from "../../src/index.ts";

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

const ROWS: Entry[] = ["Alpha", "Bravo", "Charlie", "Delta"].map((name, i) => ({ id: `r${i}`, name }));
const COLUMNS: TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (r) => r.name, isSortable: true }];
const ITEMS: ListItem[] = ROWS.map((r, i) => ({ id: r.id, title: r.name, icon: i % 2 ? folder : fileText }));
const SECTIONS: SidebarSection[] = [{ id: "places", title: "Places", items: ROWS.map((r) => ({ id: r.id, label: r.name, icon: folder })) }];

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Cases = tiwi(Row)`
  items-center
  gap-3
`;

const Case = tiwi(Column)`
  w-[160px]
  h-[150px]
  bg-surface-2
  rounded-lg
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Layout>
      <Button testID="away">Away</Button>
      <Cases>
        <Case><List testID="fl-fill" label="Gray list" items={ITEMS} look="fill" defaultSelected={["r1"]} /></Case>
        <Case><List testID="fl-accent" label="Accent list" items={ITEMS} look="accent" defaultSelected={["r1"]} /></Case>
        <Case><List testID="fl-none" label="Accent list, nothing selected" items={ITEMS} look="accent" /></Case>
        <Case><List testID="fl-default" label="A list's own look" items={ITEMS} defaultSelected={["r1"]} /></Case>
        <Case><Table testID="ft-default" label="A table's own look" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} defaultSelected={["r1"]} /></Case>
      </Cases>
      <Cases>
        <Case><Table testID="ft-fill" label="Gray table" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} look="fill" defaultSelected={["r1"]} /></Case>
        <Case><Table testID="ft-accent" label="Accent table" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} look="accent" defaultSelected={["r1"]} onSort={() => {}} /></Case>
        <Case><Sidebar testID="fs-fill" label="Gray sidebar" sections={SECTIONS} look="fill" defaultSelected="r1" /></Case>
        <Case><Sidebar testID="fs-accent" label="Accent sidebar" sections={SECTIONS} look="accent" defaultSelected="r1" /></Case>
      </Cases>
    </Layout>
  );
};

render(<App />);
