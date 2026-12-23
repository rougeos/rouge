// The selection of a list or a table, as AppKit's table view keeps it (measured on macOS 27 in
// the test VM, NSTableView with multiple selection): a set of selected rows, an anchor where a
// Shift extension starts, and a cursor, the end that moves.
//
// - A click selects the row alone; it becomes the anchor and the cursor.
// - Cmd-click (Control elsewhere) toggles the row and leaves the rest; it becomes the anchor.
// - Shift-click selects from the anchor to the row, replacing the range the previous Shift
//   extension made and keeping rows toggled in before (AppKit: from [1, 4] with the anchor on 4,
//   Shift-click 7 gives [1, 4-7]; Cmd-click 9, Shift-click 11 gives [1, 4-7, 9-11]; Shift-click 2
//   then gives [1, 2-9]).
// - Up and Down select the row next to the cursor, alone. Shift with them moves the cursor and
//   selects from the anchor to it (so going back past the anchor shrinks, then grows the other
//   way). Option with them goes to the first or last row; Shift and Option extend to it.
// - In a grid, whose lines hold several items, Left and Right go to the item before and after in
//   reading order, across the ends of the lines, and Up and Down a line, in the same place on it
//   (or to the last item, where the last line is shorter). A Shift extension runs in reading
//   order, as a list's.
// - Cmd-A selects every row.
// - Home, End, Page Up and Page Down scroll and leave the selection (the component scrolls).
// - Return and Space do nothing to the selection.
// Disabled rows are never selected: keys pass over them, and a range leaves them out.
//
// Pure functions over the rows' keys in display order, so they are tested without a window.

export type SelectionMode = "single" | "multiple";

export interface SelectionState {
  selected: ReadonlySet<string>;
  /** Where a Shift extension starts. */
  anchor: string | null;
  /** The end that moves: arrows go from here, and the component keeps it in view. */
  cursor: string | null;
}

export interface Rows {
  /** Every row's key, in display order. */
  order: readonly string[];
  /** Keys that cannot be selected. */
  disabled?: ReadonlySet<string>;
}

export interface Mods { shift?: boolean; cmd?: boolean; alt?: boolean }

export const EMPTY: SelectionState = { selected: new Set(), anchor: null, cursor: null };

const enabled = (rows: Rows, k: string) => !rows.disabled?.has(k);

/** The enabled rows from `a` to `b`, both included, in either order. */
export function range(rows: Rows, a: string, b: string): string[] {
  let i = rows.order.indexOf(a);
  let j = rows.order.indexOf(b);
  if (i < 0 || j < 0) return enabled(rows, b) ? [b] : [];
  if (i > j) [i, j] = [j, i];
  return rows.order.slice(i, j + 1).filter((k) => enabled(rows, k));
}

function only(k: string): SelectionState {
  return { selected: new Set([k]), anchor: k, cursor: k };
}

/** Selects from the anchor to `to`, replacing the range from the anchor to the old cursor. */
function extend(st: SelectionState, rows: Rows, to: string): SelectionState {
  const anchor = st.anchor ?? to;
  const next = new Set(st.selected);
  if (st.cursor != null) for (const k of range(rows, anchor, st.cursor)) next.delete(k);
  for (const k of range(rows, anchor, to)) next.add(k);
  return { selected: next, anchor, cursor: to };
}

/** A press on row `k` with the modifiers held. */
export function press(st: SelectionState, rows: Rows, k: string, mods: Mods, mode: SelectionMode): SelectionState {
  if (!enabled(rows, k)) return st;
  if (mode === "single" || (!mods.shift && !mods.cmd)) return only(k);
  if (mods.cmd) {
    // Cmd with or without Shift: the row is toggled (AppKit adds the row alone for Cmd-Shift).
    const next = new Set(st.selected);
    if (next.has(k) && !mods.shift) next.delete(k);
    else next.add(k);
    return { selected: next, anchor: k, cursor: k };
  }
  if (st.anchor == null) return only(k);
  return extend(st, rows, k);
}

/** `ArrowLeft` and `ArrowRight` as they read in a left-to-right line: before, and after. */
export type SelectionKey = "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "SelectAll";

/** A key: the new state, or null when the key does nothing here. `columns`: how many items a line
 *  holds, in a grid. */
export function key(st: SelectionState, rows: Rows, name: SelectionKey, mods: Mods, mode: SelectionMode, columns = 1): SelectionState | null {
  const live = rows.order.filter((k) => enabled(rows, k));
  if (!live.length) return null;
  if (name === "SelectAll") {
    if (mode !== "multiple") return null;
    return { selected: new Set(live), anchor: st.anchor ?? live[0]!, cursor: st.cursor ?? live[0]! };
  }
  const down = name === "ArrowDown" || name === "ArrowRight";
  const step = name === "ArrowUp" || name === "ArrowDown" ? columns : 1;
  let to: string;
  if (mods.alt) to = down ? live[live.length - 1]! : live[0]!;
  else if (st.cursor == null || !rows.order.includes(st.cursor)) to = down ? live[0]! : live[live.length - 1]!;
  else {
    const at = rows.order.indexOf(st.cursor);
    const after = down ? rows.order.slice(at + 1) : rows.order.slice(0, at).reverse();
    const last = rows.order.length - 1;
    // Where the last line is shorter, nothing is under its missing places but its last item.
    const isAboveGap = down && step > 1 && Math.floor(at / columns) < Math.floor(last / columns) && enabled(rows, rows.order[last]!);
    const next = after.find((k, i) => (i + 1) % step === 0 && enabled(rows, k)) ?? (isAboveGap ? rows.order[last] : undefined);
    if (next == null) {
      // At the end already: a plain arrow still collapses a multiple selection to the cursor.
      return mods.shift || (st.selected.size === 1 && st.selected.has(st.cursor)) ? null : only(st.cursor);
    }
    to = next;
  }
  if (mods.shift && mode === "multiple" && st.anchor != null) return extend(st, rows, to);
  return only(to);
}

/** Drops keys that are no longer rows (the data changed); the anchor and cursor follow. */
export function prune(st: SelectionState, rows: Rows): SelectionState {
  const has = new Set(rows.order);
  let changed = false;
  const selected = new Set<string>();
  for (const k of st.selected) {
    if (has.has(k) && enabled(rows, k)) selected.add(k);
    else changed = true;
  }
  const anchor = st.anchor != null && has.has(st.anchor) ? st.anchor : null;
  const cursor = st.cursor != null && has.has(st.cursor) ? st.cursor : null;
  if (!changed && anchor === st.anchor && cursor === st.cursor) return st;
  return { selected, anchor, cursor };
}

/** Type-select: the next row whose text starts with `typed`, from the cursor. A single
 *  character starts after the cursor (so repeating it steps through the matches); a longer
 *  string may stay on the cursor's row while it still matches. */
export function typeSelect(rows: Rows, text: (k: string) => string, cursor: string | null, typed: string): string | null {
  const live = rows.order.filter((k) => enabled(rows, k));
  const at = cursor == null ? -1 : live.indexOf(cursor);
  const from = at + (typed.length === 1 ? 1 : 0);
  const order = [...live.slice(Math.max(0, from)), ...live.slice(0, Math.max(0, from))];
  const t = typed.toLowerCase();
  return order.find((k) => text(k).toLowerCase().startsWith(t)) ?? null;
}
