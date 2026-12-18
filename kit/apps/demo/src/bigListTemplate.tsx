// The 10,000-row list again, with rows the core builds itself from a template (docs/lists.md):
// the same row component as bigList.tsx (itemRow.tsx), given to <TemplateList> instead of <VirtualList>.
import type { FC } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { TemplateList } from "@rouge-kit/react";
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

const Rows = tiwi(TemplateList<Item>)`
  grow
  min-h-0
  w-full
  rounded-xl
  bg-surface
`;

//
// Component.
//

export const BigListTemplate: FC = () => {
  const items = useLiveQuery<Item>("SELECT id, label, value FROM items ORDER BY id", [], ["items"]);
  return (
    <Screen>
      <Caption>{`${items.length} rows from SQLite, built by the core from a template; click a row to bump its value`}</Caption>
      <Rows testID="big-list-template" items={items} keyField="id" rowHeight={28} row={(it) => <ItemRow item={it} />} />
    </Screen>
  );
};
