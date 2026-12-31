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
// The renderer builds the visible rows and 0.75 of a viewport either side (in a fast scroll, one
// viewport ahead and a quarter behind). The band must always hold those: what it drops of them
// is asked for again at once, and two answers that each drop the other's rows never end (T1576).
import { memo, useCallback, useContext, useRef, useState, type ReactNode } from "react";
import { EndRoomContext } from "./endRoom.ts";

//
// Types.
//

type Win = readonly [number, number];

//
// Constants.
//

/** The most rows mounted behind the visible ones, and ahead of them at rest, in viewports. */
const BEHIND_VIEWPORTS = 2.5;
const AHEAD_VIEWPORTS = 3;
/**
 * The band is renewed once fewer viewports than this are left ahead. So each renewal brings in about
 * half a viewport of new rows, where waiting for the last viewport brought in two in one commit.
 */
const RENEW_VIEWPORTS = 2.5;
/** How far ahead of a moving list to render, in milliseconds of travel at its current speed. */
const LOOKAHEAD_MS = 250;
/** Rows kept either side of the visible ones beyond a viewport: the rows cut by its edges. */
const SLACK = 2;
// At most this many rows mounted, or five viewports of them where that is more: a mounted row
// costs about 8 KB (docs/lists.md). KIT_VLIST_MAX sets a fixed cap for measurements; 0 means none.
const MAX_ROWS = 200;
const MAX_VIEWPORTS = 5;
const FIXED_CAP = Number(process.env.KIT_VLIST_MAX ?? -1);
/** The window before the first range event: a large viewport's worth plus the band. */
const INITIAL: [number, number] = [0, 120];

function capFor(vis: number): number {
  if (FIXED_CAP >= 0) return FIXED_CAP === 0 ? Infinity : FIXED_CAP;
  return Math.max(MAX_ROWS, MAX_VIEWPORTS * vis);
}

/**
 * The window to keep for visible rows `first..last` moving at `v` rows per millisecond. In order:
 * the visible rows with a viewport either side, then more rows ahead, then more rows behind.
 */
export function band(first: number, last: number, v: number, count: number): Win {
  const vis = Math.max(1, last - first);
  const near = vis + SLACK;
  let room = Math.max(0, capFor(vis) - vis - 2 * near);
  const more = Math.min(room, Math.ceil(vis * (AHEAD_VIEWPORTS - 1) + Math.abs(v) * LOOKAHEAD_MS));
  room -= more;
  const back = near + Math.min(room, Math.max(0, Math.ceil(vis * BEHIND_VIEWPORTS) - near));
  const ahead = near + more;
  const a = v < 0 ? first - ahead : first - back;
  const b = v < 0 ? last + back : last + ahead;
  return [Math.max(0, a), Math.min(count, Math.max(b, last))];
}

const same = (a: Win, b: Win) => a[0] === b[0] && a[1] === b[1];

/** The window after the visible rows changed: `w` itself while it has enough to spare. */
export function onVisible(w: Win, first: number, last: number, v: number, count: number): Win {
  // Keep the window while the visible rows are inside it with enough to spare in the direction
  // of travel: some viewports, plus what the list travels in half the look-ahead.
  const vis = Math.max(1, last - first);
  const spare = Math.ceil(vis * RENEW_VIEWPORTS) + Math.abs(v) * LOOKAHEAD_MS * 0.5;
  const roomAhead = v < 0 ? first - w[0] : w[1] - last;
  const roomBehind = v < 0 ? w[1] - last : first - w[0];
  const isAtEnd = v >= 0 ? w[1] >= count : w[0] <= 0;
  if (first >= w[0] && last <= w[1] && (roomAhead >= spare || isAtEnd) && roomBehind >= 0) return w;
  const next = band(first, last, v, count);
  return same(next, w) ? w : next;
}

/**
 * The window after a frame asked for rows `first..last`, where `seen` is the last range of visible
 * rows, if any. It only grows toward what is asked: the rows asked for and the rows the renderer
 * builds around the view are never trimmed away.
 */
export function onAsked(w: Win, first: number, last: number, seen: Win | null, count: number): Win {
  if (first >= w[0] && last <= w[1]) return w;
  // Before the first range event, and after a jump, what is asked is about two viewports.
  const asked = Math.ceil((last - first) / 2);
  const vis = seen ? Math.max(1, seen[1] - seen[0]) : asked;
  const isNear = seen !== null && first <= seen[1] + vis * BEHIND_VIEWPORTS && last >= seen[0] - vis * BEHIND_VIEWPORTS;
  const around = isNear ? vis + SLACK : Math.ceil(vis / 2);
  const needFirst = Math.max(0, Math.min(first, (isNear ? seen[0] : first) - around));
  const needLast = Math.min(count, Math.max(last, (isNear ? seen[1] : last) + around));
  if (needFirst > w[1] || needLast < w[0]) return [needFirst, needLast];
  const cap = capFor(vis);
  let a = Math.min(w[0], needFirst);
  let b = Math.max(w[1], needLast);
  if (b - a > cap) a = Math.min(needFirst, b - cap);
  if (b - a > cap) b = Math.max(needLast, a + cap);
  return [a, b];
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

interface VirtualRowProps<T> {
  readonly item: T;
  readonly index: number;
  readonly rowHeight: number;
  readonly renderRow: (item: T, index: number) => ReactNode;
}

//
// Component.
//

// A row renders again only when its own item, place, height or `renderRow` changes: moving the
// window renders the rows that come in, not the ones that stay.
function VirtualRowBody<T>(props: VirtualRowProps<T>) {
  const { item, index, rowHeight, renderRow } = props;
  // `index` is a host prop of rows inside a vlist (docs/protocol.md).
  return (
    <view index={index} style={{ h: rowHeight }}>
      {renderRow(item, index)}
    </view>
  );
}

const VirtualRow = memo(VirtualRowBody) as typeof VirtualRowBody;

function VirtualListBody<T>(props: VirtualListProps<T>) {
  const { items, rowHeight, renderRow, getKey, className, testID, hasScrollBar } = props;
  const [win, setWin] = useState<Win>(INITIAL);
  const endRoom = useContext(EndRoomContext);
  // No event yet: the first one tells no speed, however soon after the app's start it comes.
  const motion = useRef({ t: -Infinity, first: 0, v: 0 });
  const seen = useRef<Win | null>(null);
  const count = items.length;

  const onRange = useCallback((first: number, last: number) => {
    // Speed in rows per millisecond, smoothed over a few events; a pause resets it.
    const m = motion.current;
    const now = performance.now();
    const dt = now - m.t;
    const v = dt > 0 && dt < 200 ? (first - m.first) / dt : 0;
    m.v = dt < 200 ? m.v * 0.4 + v * 0.6 : v;
    m.t = now;
    m.first = first;
    seen.current = [first, last];
    setWin((w) => onVisible(w, first, last, m.v, count));
  }, [count]);

  const onRows = useCallback((first: number, last: number) => {
    setWin((w) => onAsked(w, first, last, seen.current, count));
  }, [count]);

  const rows: ReactNode[] = [];
  const end = Math.min(count, win[1]);
  for (let i = win[0]; i < end; i++) {
    rows.push(<VirtualRow key={getKey(items[i], i)} item={items[i]} index={i} rowHeight={rowHeight} renderRow={renderRow} />);
  }
  return (
    <vlist count={count} estimate={rowHeight} onRange={onRange} onRows={onRows} testID={testID} className={className} scrollBar={hasScrollBar} endRoom={endRoom?.room} endRoomNext={endRoom?.next}>
      {/* What scrolls inside a row does not lie under it. */}
      <EndRoomContext.Provider value={undefined}>{rows}</EndRoomContext.Provider>
    </vlist>
  );
}

export const VirtualList = memo(VirtualListBody) as typeof VirtualListBody;
