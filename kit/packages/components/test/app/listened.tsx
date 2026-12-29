// TEMPORARY (T2644): the controls of one walk with a screen reader, `KIT_CHOICE`, with `KIT_CHOSEN` chosen.
import { useState, type FC } from "react";
import { fileText } from "@rouge-kit/icons";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, IconGrid, List, SegmentedControl, Table, type TableColumn } from "../../src/index.ts";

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

const ENTRIES: readonly Entry[] = ["Alpha", "Bravo", "Cedar", "Delta", "Echo"].map((name) => ({ id: name.toLowerCase(), name }));
const COLUMNS: TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (e) => e.name }];
const VIEWS = [{ value: "day", label: "Day" }, { value: "week", label: "Week" }, { value: "month", label: "Month" }];

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  gap-2
  bg-surface-1
`;

//
// Component.
//

const Walked: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>(process.env.KIT_CHOSEN?.split(",").filter(Boolean) ?? []);
  const shared = { label: "Files", selected, onSelectionChange: setSelected, testID: "choice", className: "grow" };

  return (
    <Layout>
      <Button>Before</Button>
      {process.env.KIT_CHOICE === "segmented" ? (
        <SegmentedControl label="View" options={VIEWS} defaultValue="day" testID="view" />
      ) : process.env.KIT_CHOICE === "list" ? (
        <List {...shared} items={ENTRIES.map((e) => ({ id: e.id, title: e.name, icon: fileText }))} selectionMode="multiple" />
      ) : process.env.KIT_CHOICE === "grid" ? (
        <IconGrid {...shared} items={ENTRIES} itemKey={(e) => e.id} title={(e) => e.name} icon={() => fileText} />
      ) : (
        <Table {...shared} rows={ENTRIES} rowKey={(e) => e.id} columns={COLUMNS} selectionMode="multiple" />
      )}
    </Layout>
  );
};

render(<Walked />);
