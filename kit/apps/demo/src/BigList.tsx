import { memo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { bumpItem } from "./db";
import { Column } from "./ui";

type Item = { id: number; label: string; value: number };

const RowBox = tiwi.view`flex items-center gap-3 h-7 px-3 hover:bg-raised`;
const ItemLabel = tiwi.text`text-sm text-ink w-28`;
const ItemValue = tiwi.text`text-sm text-muted`;
const Screen = tiwi(Column)`gap-2 grow min-h-0`;
const Caption = tiwi.text`text-xs text-muted`;

const ItemRow = memo(function ItemRow({ item }: { item: Item }) {
  return (
    <RowBox testID={`item-${item.id}`} role="listitem" onPress={() => bumpItem(item.id)}>
      <ItemLabel>{item.label}</ItemLabel>
      <ItemValue>{String(item.value)}</ItemValue>
    </RowBox>
  );
});

export function BigList() {
  const items = useLiveQuery<Item>("SELECT id, label, value FROM items ORDER BY id", [], ["items"]);
  return (
    <Screen>
      <Caption>{`${items.length} rows from SQLite; click a row to bump its value`}</Caption>
      <VirtualList testID="big-list" items={items} rowHeight={28} getKey={(it) => it.id} renderRow={(it) => <ItemRow item={it} />}
        className="grow min-h-0 w-full rounded-xl bg-surface" />
    </Screen>
  );
}
