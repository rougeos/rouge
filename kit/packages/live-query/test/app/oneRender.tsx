// One click, one consistent next frame (test/one_render.py; T396): a window over a database in
// memory with three controllers, two reading the same ordered list of items and one their count.
//   lr-first-<id>, lr-second-<id>  a row of each list, named by its item's name
//   lr-count                       the count
// Buttons:
//   lr-add       inserts two items in one transaction
//   lr-rollback  inserts two items in one transaction that then fails, and is rolled back
//   lr-other     writes to another table, which no reader names
// Each render of a reader prints `lr-render <reader> <what it drew>` on stderr, and each press,
// after its write, `lr-stats {"publishes":…,"queryRuns":…}` (LiveDb.stats).
import type { FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { LiveDb, getDb, setDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller, render } from "@rouge-kit/react";
import { openSqliteSync } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Item {
  readonly id: number;
  readonly name: string;
}

//
// Constants.
//

const LIST_SQL = "SELECT id, name FROM items ORDER BY id";

//
// Props.
//

interface ItemListProps {
  readonly name: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-6
  bg-white
  w-full
  h-full
`;

const Lists = tiwi(Row)`
  items-start
  gap-8
`;

const Words = tiwi.text`
  text-base
  text-primary
`;

//
// Component.
//

const useItems = controller(function useItems(): readonly Item[] {
  return useLiveQuery<Item>(LIST_SQL, [], ["items"]);
});

const useItemCount = controller(function useItemCount(): number {
  return useLiveQuery<{ n: number }>("SELECT count(*) AS n FROM items", [], ["items"])[0]?.n ?? 0;
});

let next = 0;

const write = (fn: () => void) => {
  try {
    getDb().transaction(fn);
  } catch {
    // The rolled back transaction: nothing to show.
  }
  console.error(`lr-stats ${JSON.stringify(getDb().stats)}`);
};

const add = () => {
  write(() => {
    for (let i = 0; i < 2; i++) {
      getDb().run("INSERT INTO items (name) VALUES (?)", [`item ${++next}`], ["items"]);
    }
  });
};

const addAndFail = () => {
  write(() => {
    getDb().run("INSERT INTO items (name) VALUES (?)", ["never"], ["items"]);
    getDb().run("INSERT INTO items (name) VALUES (?)", ["never"], ["items"]);
    throw new Error("rolled back");
  });
};

const writeOther = () => {
  write(() => {
    getDb().run("INSERT INTO other DEFAULT VALUES", [], ["other"]);
  });
};

const ItemList: FC<ItemListProps> = props => {
  const { name } = props;
  const items = useItems();
  console.error(`lr-render ${name} ${items.map(item => item.name).join(",")}`);
  return (
    <Column>
      {items.map(item => (
        <Words key={item.id} testID={`lr-${name}-${item.id}`}>
          {item.name}
        </Words>
      ))}
    </Column>
  );
};

const ItemCount: FC = () => {
  const count = useItemCount();
  console.error(`lr-render count ${count}`);
  return <Words testID="lr-count">{String(count)}</Words>;
};

const App: FC = () => (
  <Page>
    <Row>
      <Button testID="lr-add" onPress={add}>Add two</Button>
      <Button testID="lr-rollback" onPress={addAndFail}>Add two, then fail</Button>
      <Button testID="lr-other" onPress={writeOther}>Write elsewhere</Button>
    </Row>
    <Lists>
      <ItemList name="first" />
      <ItemList name="second" />
      <ItemCount />
    </Lists>
  </Page>
);

const db = new LiveDb(openSqliteSync(":memory:"));
db.raw.exec("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT NOT NULL); CREATE TABLE other (id INTEGER PRIMARY KEY);");
setDb(db);

render(<App />);
