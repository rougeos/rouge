// A table whose rows change under a screen reader, for the count it says (T1226): the same table with
// other rows, as a folder opened in it, with rows added and taken away in place, with rows put in above
// the others, and with two changes within a tenth of a second.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Entry {
  readonly id: string;
  readonly name: string;
}

interface Shown {
  readonly label: string;
  readonly rows: readonly Entry[];
}

//
// Constants.
//

const entries = (names: readonly string[]): Entry[] => names.map((name) => ({ id: name.toLowerCase(), name }));
const COLUMNS: TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (r) => r.name }];
const SHOWN: Record<string, Shown> = {
  home: { label: "Home", rows: entries(["Alpha", "Bravo", "Charlie"]) },
  study: { label: "Study", rows: entries(["Marker"]) },
  shrunk: { label: "Home", rows: entries(["Alpha"]) },
  grown: { label: "Home", rows: entries(["Alpha", "Bravo", "Charlie", "Delta", "Echo"]) },
  put: { label: "Home", rows: entries(["Aardvark", "Abacus", "Alpha", "Bravo", "Charlie"]) },
  empty: { label: "Home", rows: [] },
};
// What a press shows one after the other, 30 ms apart.
const BURSTS: Record<string, readonly [string, string]> = { shrinkGrow: ["study", "grown"], emptyFill: ["empty", "home"] };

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

//
// Component.
//

const App: FC = () => {
  const [name, setName] = useState("home");
  const shown = SHOWN[name]!;

  return (
    <Layout>
      <Buttons>
        {Object.keys(SHOWN).map((to) => <Button key={to} testID={`to-${to}`} onPress={() => setName(to)}>{to}</Button>)}
        {Object.entries(BURSTS).map(([id, [first, then]]) => (
          <Button key={id} testID={id} onPress={() => { setName(first); setTimeout(() => setName(then), 30); }}>{id}</Button>
        ))}
      </Buttons>
      <Table testID="table" label={shown.label} rows={shown.rows} rowKey={(r) => r.id} columns={COLUMNS} onOpen={() => setName("grown")} className="grow" />
    </Layout>
  );
};

render(<App />);
