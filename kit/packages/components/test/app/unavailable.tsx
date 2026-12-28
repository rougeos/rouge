// An item that cannot be used, in the icon grid, a list and a table (test/unavailable.py; T2463):
// in each, "Ready" can be used and "Locked" cannot.
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText } from "@rouge-kit/icons";
import { Column, IconGrid, List, Table, type ListItem, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const ITEMS: readonly ListItem[] = [{ id: "ready", title: "Ready" }, { id: "locked", title: "Locked", isDisabled: true }];
const COLUMNS: readonly TableColumn<ListItem>[] = [{ id: "name", title: "Name", value: item => String(item.title) }];

const keyOf = (item: ListItem) => item.id;
const nameOf = (item: ListItem) => String(item.title);
const iconOf = () => fileText;
const isLocked = (item: ListItem) => !!item.isDisabled;

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
  p-4
  w-full
  h-full
  bg-window
`;

const Room = tiwi(Column)`
  h-32
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Room>
      <IconGrid label="Icons" items={ITEMS} itemKey={keyOf} title={nameOf} icon={iconOf} isDisabled={isLocked} testID="grid" />
    </Room>
    <Room>
      <List label="Lines" items={ITEMS} />
    </Room>
    <Room>
      <Table label="Rows" rows={ITEMS} rowKey={keyOf} columns={COLUMNS} isDisabled={isLocked} testID="table" />
    </Room>
  </Page>
);

render(<App />);
