// A virtualised list across the boundary.
//
// Rust owns scrolling and the row slots: Rune's `virtual_rows` lays out `count` rows of the
// estimated height and asks for the visible ones by index. React renders only a window of rows.
// How rows are requested: on every scroll frame the host computes the visible index range from
// the scroll offset and sends a `range` event only when it changes. This component keeps a
// rendered window with overscan around it and re-renders only when the visible range leaves the
// window's inner margin, so a slow scroll causes a React render every OVERSCAN/2 rows, not per
// frame. Rows not yet supplied are drawn as empty slots of the estimated height, so scrolling
// never waits for JavaScript (a fast fling shows blank rows for a frame or two).
import { memo, useCallback, useState, type ReactNode } from "react";

const OVERSCAN = 20;

export interface VirtualListProps<T> {
  items: readonly T[];
  rowHeight: number;
  renderRow: (item: T, index: number) => ReactNode;
  getKey: (item: T, index: number) => string | number;
  className?: string;
  testID?: string;
}

function VirtualListImpl<T>({ items, rowHeight, renderRow, getKey, className, testID }: VirtualListProps<T>) {
  const [win, setWin] = useState<[number, number]>([0, 40]);
  const onRange = useCallback((first: number, last: number) => {
    setWin((w) => (first >= w[0] + (w[0] > 0 ? OVERSCAN / 2 : 0) && last <= w[1] - OVERSCAN / 2 && w[1] > last) ? w
      : [Math.max(0, first - OVERSCAN), last + OVERSCAN]);
  }, []);
  const rows: ReactNode[] = [];
  const end = Math.min(items.length, win[1]);
  for (let i = win[0]; i < end; i++) {
    rows.push(
      <view key={getKey(items[i], i)} index={i} style={{ h: rowHeight }}>
        {renderRow(items[i], i)}
      </view>,
    );
  }
  // `index` is a host prop of rows inside a vlist (see PROTOCOL.md).
  return (
    <vlist count={items.length} estimate={rowHeight} onRange={onRange} testID={testID} className={className}>
      {rows}
    </vlist>
  );
}

export const VirtualList = memo(VirtualListImpl) as typeof VirtualListImpl;
