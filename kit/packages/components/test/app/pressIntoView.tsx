// A list, a table and an icon grid that each cut their last row in view, for the check that a press
// brings such a row in whole and moves nothing for a row already whole (test/press_into_view.py,
// T1953).
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText } from "@rouge-kit/icons";
import { IconGrid, List, Row, Table, type ListItem, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const ITEMS: ListItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `f${i}`, title: `Invoice ${i}`, icon: fileText }));
const COLUMNS: readonly TableColumn<ListItem>[] = [{ id: "name", title: "Name", value: one => String(one.title) }];
const keyOf = (one: ListItem) => one.id;
const titleOf = (one: ListItem) => String(one.title);
const iconOf = () => fileText;

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[160px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Pane testID="pane-list"><List label="Invoices" items={ITEMS} testID="list" /></Pane>
    <Pane testID="pane-table"><Table label="Invoices" columns={COLUMNS} rows={ITEMS} rowKey={keyOf} testID="table" /></Pane>
    <Pane testID="pane-grid"><IconGrid label="Invoices" items={ITEMS} itemKey={keyOf} title={titleOf} icon={iconOf} testID="grid" /></Pane>
  </Page>
);

render(<App />);
