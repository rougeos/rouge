// The 10,000-row list: rows from SQLite in a virtual list; pressing a row bumps its value.
import type { FC } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column";
import { ItemRow, type Item } from "./itemRow";

//
// Style.
//

const Screen = tiwi(Column)`
  gap-2
  grow
  min-h-0
`;

const Caption = tiwi.text`
  text-xs
  text-muted
`;

const Rows = tiwi(VirtualList<Item>)`
  grow
  min-h-0
  w-full
  rounded-xl
  bg-surface
`;

//
// Component.
//

export const BigList: FC = () => {
  const items = useLiveQuery<Item>("SELECT id, label, value FROM items ORDER BY id", [], ["items"]);
  return (
    <Screen>
      <Caption>{`${items.length} rows from SQLite; click a row to bump its value`}</Caption>
      <Rows testID="big-list" items={items} rowHeight={28} getKey={(it) => it.id} renderRow={(it) => <ItemRow item={it} />} />
    </Screen>
  );
};
