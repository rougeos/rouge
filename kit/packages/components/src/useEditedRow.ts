// The row of a template list that holds a field being edited (cellField.tsx): shown as the edit
// starts, known to be scrolled out of view, so that the field's reason hides with it, and told when
// the focus left the field without the field hearing it. Shared by the table, the grid of icons and
// the list.
import { native, type HostNode } from "@rouge-kit/react";
import { useCallback, useLayoutEffect, useRef, useState, type RefObject } from "react";

/** `row` is the key of the list's row that holds the field and `index` its place among the rows,
 *  `undefined` and -1 with no edit. `field` names what is edited: a change of it shows the row
 *  again. The list's `onVisibleRange` calls `onRange`, the control's own `onFocus` is `onFocus`, and
 *  `leave` is the field's. */
export function useEditedRow(listRef: RefObject<HostNode | null>, row: string | undefined, index: number, field: string | undefined) {
  const [isAway, setAway] = useState(false);
  const range = useRef<readonly [number, number] | undefined>(undefined);
  const at = useRef(index);
  at.current = index;
  // All of the row but the list's inset above the rows.
  const look = useCallback(() => {
    const i = at.current, r = range.current;
    setAway(i >= 0 && !!r && (i < r[0] || i >= r[1]));
  }, []);
  const onRange = useCallback((first: number, last: number) => {
    range.current = [first, last];
    look();
  }, []);
  useLayoutEffect(look, [index]);
  const latest = useRef(row);
  latest.current = row;
  const show = useCallback(() => {
    if (latest.current !== undefined && listRef.current) {
      native.show(listRef.current, { visible: latest.current });
    }
  }, []);
  // The row being edited is in view as its field opens. Not on a change of `row` alone: the grid's
  // row is another when its width changes, which moves the list by its own rule.
  useLayoutEffect(show, [field]);
  // A press on another item or on the empty ground gives the control the focus. A field that is
  // drawn has heard by then that it lost it; one that is not (its row far out of view) hears
  // nothing, and is left here.
  const leave = useRef<(() => void) | undefined>(undefined);
  const onFocus = useCallback(() => leave.current?.(), []);
  return { isAway, onRange, show, leave, onFocus };
}
