// A virtualised list across the boundary (docs/lists.md).
//
// The backend owns scrolling and the row slots: it lays out `count` rows of the estimated height
// and builds the ones it mounts by index, while drawing. React renders a window of rows, and
// two ways keep that window ahead of what is drawn:
//
// - Ahead of time: the host sends a `range` event when the visible rows change. This component
//   keeps a band of rows mounted around them, longer in the direction of travel and longer the
//   faster the list moves, and renders again only when the visible rows come near its edge.
// - On demand: when a frame needs a row the core does not have, it waits for it (D70: a frame
//   never shows an empty slot that should have content) and sends a `rows` event; the renderer
//   answers synchronously, before any other work, and this component widens its window to cover
//   the rows asked for. Rendering ahead is what makes that wait rare.
//
// The backend mounts about two viewports either side of the visible rows, so the band covers that.
import { memo, useCallback, useRef, useState, type ReactNode } from "react";

//
// Types.
//

type Win = readonly [number, number];

//
// Constants.
//

/** Rows mounted behind the visible ones and ahead of them at rest, in viewports. */
const BEHIND_VIEWPORTS = 2.5;
const AHEAD_VIEWPORTS = 3;
/** How far ahead of a moving list to render, in milliseconds of travel at its current speed. */
const LOOKAHEAD_MS = 250;
// At most this many rows mounted (about 0.25 MB each at most, docs/lists.md). KIT_VLIST_MAX
// overrides it for measurements; 0 means no cap.
const MAX_ROWS = ((n) => (n === 0 ? Infinity : n > 0 ? n : 200))(Number(process.env.KIT_VLIST_MAX ?? -1));
/** The window before the first range event: a large viewport's worth plus the band. */
const INITIAL: [number, number] = [0, 120];
/** The proof's fixed overscan, kept for comparison (KIT_VLIST_AHEAD=fixed). */
const FIXED = process.env.KIT_VLIST_AHEAD === "fixed" ? 20 : 0;

/** The window to keep for visible rows `first..last` moving at `v` rows per millisecond. */
function band(first: number, last: number, v: number, count: number): Win {
  const vis = Math.max(1, last - first);
  const travel = Math.abs(v) * LOOKAHEAD_MS;
  const ahead = Math.ceil(vis * AHEAD_VIEWPORTS + travel);
  const behind = Math.ceil(vis * BEHIND_VIEWPORTS);
  let a = v < 0 ? first - ahead : first - behind;
  let b = v < 0 ? last + behind : last + ahead;
  if (b - a > MAX_ROWS) {
    if (v < 0) a = b - MAX_ROWS;
    else b = a + MAX_ROWS;
  }
  return [Math.max(0, a), Math.min(count, Math.max(b, last))];
}

//
// Props.
//

export interface VirtualListProps<T> {
  readonly items: readonly T[];
  readonly rowHeight: number;
  readonly className?: string;
  readonly testID?: string;
  /** `false`: no scroll bar. */
  readonly hasScrollBar?: boolean;
  readonly renderRow: (item: T, index: number) => ReactNode;
  readonly getKey: (item: T, index: number) => string | number;
}

//
// Component.
//

function VirtualListBody<T>(props: VirtualListProps<T>) {
  const { items, rowHeight, renderRow, getKey, className, testID, hasScrollBar } = props;
  const [win, setWin] = useState<Win>(INITIAL);
  const motion = useRef({ t: 0, first: 0, v: 0 });
  const count = items.length;

  const onRange = useCallback((first: number, last: number) => {
    if (FIXED) {
      setWin((w) => (first >= w[0] + (w[0] > 0 ? FIXED / 2 : 0) && last <= w[1] - FIXED / 2 && w[1] > last) ? w
        : [Math.max(0, first - FIXED), last + FIXED]);
      return;
    }
    // Speed in rows per millisecond, smoothed over a few events; a pause resets it.
    const m = motion.current;
    const now = performance.now();
    const dt = now - m.t;
    const v = dt > 0 && dt < 200 ? (first - m.first) / dt : 0;
    m.v = dt < 200 ? m.v * 0.4 + v * 0.6 : v;
    m.t = now;
    m.first = first;
    setWin((w) => {
      // Keep the window while the visible rows are inside it with at least a viewport plus
      // what the list travels in half the look-ahead to spare in the direction of travel.
      const vis = Math.max(1, last - first);
      const spare = vis + Math.abs(m.v) * LOOKAHEAD_MS * 0.5;
      const roomAhead = m.v < 0 ? first - w[0] : w[1] - last;
      const roomBehind = m.v < 0 ? w[1] - last : first - w[0];
      if (first >= w[0] && last <= w[1] && (roomAhead >= spare || (m.v >= 0 ? w[1] >= count : w[0] <= 0)) && roomBehind >= 0) return w;
      return band(first, last, m.v, count);
    });
  }, [count]);

  const onRows = useCallback((first: number, last: number) => {
    setWin((w) => {
      if (first >= w[0] && last <= w[1]) return w;
      // Overlapping or near: grow the window to cover the rows, trimming its far side; far away
      // (a jump): a fresh band around them.
      if (last >= w[0] - MAX_ROWS / 4 && first <= w[1] + MAX_ROWS / 4) {
        let a = Math.min(w[0], first);
        let b = Math.max(w[1], last);
        if (b - a > MAX_ROWS) {
          if (first < w[0]) b = Math.max(last, a + MAX_ROWS);
          else a = Math.min(first, b - MAX_ROWS);
        }
        return [Math.max(0, a), Math.min(count, b)];
      }
      return band(first, last, motion.current.v, count);
    });
  }, [count]);

  const rows: ReactNode[] = [];
  const end = Math.min(count, win[1]);
  for (let i = win[0]; i < end; i++) {
    rows.push(
      <view key={getKey(items[i], i)} index={i} style={{ h: rowHeight }}>
        {renderRow(items[i], i)}
      </view>,
    );
  }
  // `index` is a host prop of rows inside a vlist (docs/protocol.md).
  return (
    <vlist count={count} estimate={rowHeight} onRange={onRange} onRows={onRows} testID={testID} className={className} scrollBar={hasScrollBar}>
      {rows}
    </vlist>
  );
}

export const VirtualList = memo(VirtualListBody) as typeof VirtualListBody;
