// A table, a list and a run of buttons whose items are put in another order, for what a screen reader
// that remembers them is told of that (test/row_order.py, T3087).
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

const Many = tiwi(Row)`
  flex-wrap
  gap-1
`;

//
// Component.
//

const App: FC = () => {
  const [order, setOrder] = useState(NAMES);
  const [ticks, setTicks] = useState(0);
  const [count, setCount] = useState(0);
  const [isFlipped, setIsFlipped] = useState(false);
  // A row's record, and so its name, changes only with `tick`.
  const rows = order.map((name) => ({ id: name.toLowerCase(), name, load: ticks * 10 + NAMES.indexOf(name) }));
  const turn = () => setOrder(([first, ...rest]) => [...rest, first!]);
  const tick = () => setTicks((n) => n + 1);
  const swap = () => setOrder(([first, second, third]) => [first!, third!, second!]);
  const items = Array.from({ length: count }, (_, i) => `Item ${String(i).padStart(3, "0")}`);

  return (
    <Layout>
      <Buttons>
        <Button testID="turn" onPress={turn}>turn</Button>
        <Button testID="tick" onPress={tick}>tick</Button>
        <Button testID="swap" onPress={swap}>swap</Button>
        <Button testID="forty" onPress={() => { setCount(40); setIsFlipped(false); }}>forty</Button>
        <Button testID="seventy" onPress={() => { setCount(70); setIsFlipped(false); }}>seventy</Button>
        <Button testID="flip" onPress={() => setIsFlipped((flipped) => !flipped)}>flip</Button>
      </Buttons>
      <Both>
        <Half><Table testID="table" label="Turned table" rows={rows} rowKey={(r) => r.id} columns={COLUMNS} className="grow" /></Half>
        <Half><List testID="list" label="Turned list" items={rows.map((r) => ({ id: r.id, title: r.name, subtitle: `${r.load}` }))} /></Half>
      </Both>
      <Many role="group" aria-label="Items">
        {(isFlipped ? [...items].reverse() : items).map((item) => <Button key={item}>{item}</Button>)}
      </Many>
    </Layout>
  );
};

render(<App />);
