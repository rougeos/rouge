// Lists whose selection their app gives (test/given_selection.py; T763): a List, a Table and a
// Sidebar opening with the fourth row selected, a List with two rows selected, and one whose app
// gives each selection back 150 ms late, as one kept in a database may be. "Set" has the app
// choose other rows itself. A readout for each selection.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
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

const ROWS: readonly Entry[] = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel"].map((name, i) => ({ id: `r${i}`, name }));
const COLUMNS: readonly TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (r) => r.name }];
const ITEMS: readonly ListItem[] = ROWS.map((r) => ({ id: r.id, title: r.name }));
const SECTIONS: readonly SidebarSection[] = [{ id: "places", title: "Places", items: ROWS.map((r) => ({ id: r.id, label: r.name })) }];
const LATE_MS = 150;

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

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Cases = tiwi(Row)`
  items-start
  gap-4
`;

const Case = tiwi(Column)`
  w-[150px]
  h-[270px]
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Readout>;
};

const App: FC = () => {
  const [list, setList] = useState<readonly string[]>(["r3"]);
  const [table, setTable] = useState<readonly string[]>(["r3"]);
  const [sidebar, setSidebar] = useState("r3");
  const [several, setSeveral] = useState<readonly string[]>(["r2", "r3"]);
  const [late, setLate] = useState<readonly string[]>(["r0"]);

  const set = () => {
    setList(["r6"]);
    setTable(["r6"]);
    setSidebar("r6");
    setSeveral(["r1", "r2"]);
  };

  return (
    <Layout>
      <Row>
        <Button testID="do-set" onPress={set}>Set</Button>
        <Out id="list" value={list.join(",")} />
        <Out id="table" value={table.join(",")} />
        <Out id="sidebar" value={sidebar} />
        <Out id="several" value={several.join(",")} />
        <Out id="late" value={late.join(",")} />
      </Row>
      <Cases>
        <Case><List testID="list" label="List" items={ITEMS} selected={list} onSelectionChange={setList} /></Case>
        <Case><Table testID="table" label="Table" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} selected={table} onSelectionChange={setTable} /></Case>
        <Case><Sidebar testID="sidebar" label="Sidebar" sections={SECTIONS} selected={sidebar} onSelect={setSidebar} /></Case>
        <Case><List testID="several" label="Several" items={ITEMS} selectionMode="multiple" selected={several} onSelectionChange={setSeveral} /></Case>
        <Case><List testID="late" label="Late" items={ITEMS} selected={late} onSelectionChange={(ids) => setTimeout(() => setLate(ids), LATE_MS)} /></Case>
      </Cases>
    </Layout>
  );
};

render(<App />);
