// A table and a list whose rows are put in another order, for the places and the order that a screen
// reader is told afterwards (test/row_order.py, T3075).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, List, Row, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Entry {
  readonly id: string;
  readonly name: string;
  readonly load: number;
}

//
// Constants.
//

const NAMES = ["Alpha", "Bravo", "Charlie"];
const COLUMNS: TableColumn<Entry>[] = [
  { id: "name", title: "Name", value: (r) => r.name },
  { id: "load", title: "Load", value: (r) => `${r.load}`, isNumeric: true },
];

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

const Buttons = tiwi(Row)`
  gap-3
`;

const Both = tiwi(Row)`
  gap-3
  grow
`;

const Half = tiwi(Column)`
  w-[320px]
`;

//
// Component.
//

const App: FC = () => {
  const [order, setOrder] = useState(NAMES);
  const [ticks, setTicks] = useState(0);
  const rows = order.map((name, i) => ({ id: name.toLowerCase(), name, load: ticks * 10 + i }));
  const turn = () => setOrder(([first, ...rest]) => [...rest, first!]);
  const tick = () => setTicks((n) => n + 1);

  return (
    <Layout>
      <Buttons>
        <Button testID="turn" onPress={turn}>turn</Button>
        <Button testID="tick" onPress={tick}>tick</Button>
        <Button testID="both" onPress={() => { turn(); tick(); }}>both</Button>
      </Buttons>
      <Both>
        <Half><Table testID="table" label="Turned table" rows={rows} rowKey={(r) => r.id} columns={COLUMNS} className="grow" /></Half>
        <Half><List testID="list" label="Turned list" items={rows.map((r) => ({ id: r.id, title: r.name, subtitle: `${r.load}` }))} /></Half>
      </Both>
    </Layout>
  );
};

render(<App />);
