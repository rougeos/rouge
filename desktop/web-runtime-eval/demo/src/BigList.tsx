import { memo, useRef, useState, type UIEvent } from "react";
import { bumpItem, useLive, type Item } from "./data";

const ROW = 28;
const OVERSCAN = 8;

const ItemRow = memo(function ItemRow({ item, top }: { item: Item; top: number }) {
  return (
    <div data-testid={`item-${item.id}`} role="listitem" onClick={() => bumpItem(item.id)}
      style={{ transform: `translateY(${top}px)` }}
      className="absolute left-0 right-0 flex items-center gap-3 h-7 px-3 hover:bg-raised">
      <span className="text-sm text-ink w-28">{item.label}</span>
      <span className="text-sm text-muted">{String(item.value)}</span>
    </div>
  );
});

/** A fixed-height virtual list: only the visible rows (plus a few) are in the DOM. */
export function BigList() {
  const items = useLive<Item[]>("items", "items", [], []);
  const [top, setTop] = useState(0);
  const [height, setHeight] = useState(600);
  const ref = useRef<HTMLDivElement>(null);
  const onScroll = (e: UIEvent<HTMLDivElement>) => {
    setTop(e.currentTarget.scrollTop);
    setHeight(e.currentTarget.clientHeight);
  };
  const first = Math.max(0, Math.floor(top / ROW) - OVERSCAN);
  const last = Math.min(items.length, Math.ceil((top + height) / ROW) + OVERSCAN);
  return (
    <div className="flex flex-col gap-2 grow min-h-0">
      <span className="text-xs text-muted">{`${items.length} rows; click a row to bump its value`}</span>
      <div ref={ref} data-testid="big-list" role="list" aria-rowcount={items.length} onScroll={onScroll}
        className="grow min-h-0 w-full overflow-auto rounded-xl bg-surface">
        <div className="relative" style={{ height: items.length * ROW }}>
          {items.slice(first, last).map((it, i) => <ItemRow key={it.id} item={it} top={(first + i) * ROW} />)}
        </div>
      </div>
    </div>
  );
}
