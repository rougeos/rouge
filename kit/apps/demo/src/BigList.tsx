import { memo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { VirtualList } from "@rouge-kit/react";
import { bumpItem } from "./db";

type Item = { id: number; label: string; value: number };

const ItemRow = memo(function ItemRow({ item }: { item: Item }) {
  return (
    <view testID={`item-${item.id}`} role="listitem" onPress={() => bumpItem(item.id)} className="flex items-center gap-3 h-7 px-3 hover:bg-raised">
      <text className="text-sm text-ink w-28">{item.label}</text>
      <text className="text-sm text-muted">{String(item.value)}</text>
    </view>
  );
});

export function BigList() {
  const items = useLiveQuery<Item>("SELECT id, label, value FROM items ORDER BY id", [], ["items"]);
  return (
    <view className="flex flex-col gap-2 grow min-h-0">
      <text className="text-xs text-muted">{`${items.length} rows from SQLite; click a row to bump its value`}</text>
      <VirtualList testID="big-list" items={items} rowHeight={28} getKey={(it) => it.id} renderRow={(it) => <ItemRow item={it} />}
        className="grow min-h-0 w-full rounded-xl bg-surface" />
    </view>
  );
}
