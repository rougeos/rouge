// A list whose rows the core builds itself (docs/lists.md). The row is written once, in TSX, as
// for <VirtualList>; at the first render it becomes a template (template.ts), and the core
// instantiates it for any record while drawing, so scrolling never waits for JavaScript and
// never shows an empty row. The records cross once, then as splices of what changed.
//
//   <TemplateList items={files} keyField="id" rowHeight={28} row={(f) => (
//     <Row testID={`file-${f.id}`} onPress={() => open(f.id)} $selected={f.selected}>
//       <Name>{f.name}</Name>
//       <Size>{f.size.format("bytes")}</Size>
//       {when(f.shared, <SharedIcon />)}
//     </Row>
//   )} />
//
// In handlers the record reads the real record's fields (`f.id` is the pressed row's id), as
// long as they are read before the handler returns.
import { currentLanguage } from "@rouge-kit/intl";
import { memo, useCallback, useMemo, useRef, type ReactNode, type Ref } from "react";
import { capture, withRecord, type Captured, type Fields } from "./template.ts";
import { toWire, type HostNode } from "./reconciler.ts";
import type { Offer, CompiledStyle, ScrollPlace } from "./elements.ts";

//
// Props.
//

export interface TemplateListProps<T extends object> {
  readonly items: readonly T[];
  /** The record field that identifies a record: events report it, and a row keeps its identity by it. */
  readonly keyField: keyof T & string;
  /** The record field that says whether a row is one of those a screen reader counts ("row 3 of 12"):
   *  a heading between the rows is not. Without it every row is. */
  readonly countedField?: keyof T & string;
  readonly rowHeight: number;
  /** The records stand side by side, each this wide, in points: as many to a line as fit between the
   *  list's paddings, the room left over shared evenly between them. `rowHeight` is then a line's,
   *  with the space to the next. The lines are right in the first frame and in each frame of a
   *  resize. */
  readonly itemWidth?: number;
  /** With `itemWidth`: the record, by its key, that keeps its height in the view when a line comes to
   *  hold another number of them. While it is out of view, and without it, the first one shown does. */
  readonly keptKey?: string;
  /** Rows are dragged into another order (docs/drags.md, "Rows in another order"). The rows are of
   *  `rowHeight`, one to a line: not with `itemWidth`. */
  readonly reorder?: TemplateListReorder<T>;
  /** The row, written once; `r` stands for any record. */
  readonly row: (r: Fields<T>) => ReactNode;
  /** A drag of a row's `offer` began, and ended (the element's `onOfferStart`, `onOfferEnd`). */
  readonly onOfferStart?: (offer: Offer, drag: number) => void;
  readonly onOfferEnd?: (isDropped: boolean, drag: number) => void;
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
  /** `false`: no scroll bar. */
  readonly hasScrollBar?: boolean;
  /** The list's node, for `native.scroll`, `native.rect`, `native.scrollTo` and `native.show`. */
  readonly listRef?: Ref<HostNode>;
  /** Where the list shows from when it is built, before its first frame: its start, its end, or
   *  a row by key (`{ top: key }`: that row first in view). Later moves: `native.show` from a
   *  layout effect. */
  readonly initialScroll?: ScrollPlace;
  /** Follows its end, as a conversation does: opens at its end, and while it is there, records
   *  added at the end stay in view in the frame that draws them; scrolled away, it stays put. */
  readonly shouldFollowEnd?: boolean;
  /** The rows in view changed: their indexes in `items`, `last` exclusive, a row partly in view
   *  included. Worked out from `rowHeight` alone, so it is off by what a padding above the rows
   *  or rows of other heights move. Called when the indexes change (opening, scrolling, a change
   *  of the list's height), at most once a frame, never twice in a row with the same ones; not
   *  when only the items under them change. `columns` is how many records stand in a line (1 without
   *  `itemWidth`), also told when only that changes: for what a key does next. What the list draws must
   *  not depend on it, since it would follow a frame late. */
  readonly onVisibleRange?: (first: number, last: number, columns: number) => void;
  /** One record's row drawn by React in the place of the template's, for what a template cannot
   *  express: a text field, state of its own. The record is named by its key; its row moves with it
   *  when the items are sorted, keeps its state, and is not drawn while no item has the key. Every
   *  other row stays the template's. */
  readonly reactRow?: { readonly key: string; readonly content: ReactNode };
}

export interface TemplateListReorder<T extends object> {
  /** The record field with the key of the row that moves a row: its own, or that of the row it is
   *  under, with which it moves. */
  readonly blockField: keyof T & string;
  /** The record field naming a row's group: rows move within theirs. Empty for a heading. */
  readonly groupField: keyof T & string;
  /** The record field that says whether a row can be dragged, and another dropped before it. */
  readonly movableField: keyof T & string;
  /** Drawn behind the dragged row's copy, in a box of one row. */
  readonly lift: ReactNode;
  /** The row keyed `key` was let go before the row keyed `before`, or after the last one of its
   *  group that moves. The list shows the room until the items given in answer. */
  readonly onReorder: (key: string, before: string | null) => void;
}

//
// Component.
//

function TemplateListBody<T extends object>(props: TemplateListProps<T>) {
  const { items, keyField, countedField, rowHeight, itemWidth, keptKey, reorder, row, className, style, testID, hasScrollBar, listRef, initialScroll, shouldFollowEnd, onVisibleRange, reactRow, onOfferStart, onOfferEnd } = props;
  // Made at the first render, and again in another language, for its words; an error names what the
  // template cannot express.
  const language = currentLanguage();
  const cap = useRef<(Captured & { readonly language: string }) | null>(null);
  if (cap.current?.language !== language) cap.current = { ...capture(row as (r: unknown) => ReactNode, toWire), language };
  const byKey = useMemo(() => {
    let m: Map<string, T> | undefined;
    return (k: string) => {
      if (!m) {
        m = new Map();
        for (const it of items) m.set(String((it as any)[keyField]), it);
      }
      return m.get(k);
    };
  }, [items, keyField]);
  const onRowAction = useCallback((key: string, action: number, mods: { shift: boolean; cmd: boolean; alt: boolean; count: number; isActivating: boolean }, at?: { x: number; y: number }) => {
    const rec = byKey(key);
    const h = cap.current?.handlers[action];
    if (rec && h) withRecord(rec as Record<string, unknown>, () => h(at ?? { type: "press", key, ...mods }));
  }, [byKey]);
  const reactKey = reactRow?.key;
  const reactIndex = useMemo(() => (reactKey === undefined ? -1 : items.findIndex((it) => String((it as any)[keyField]) === reactKey)), [items, keyField, reactKey]);
  return (
    <tlist ref={listRef} template={cap.current.root} keyField={keyField} countedField={countedField} items={items} estimate={rowHeight} itemWidth={itemWidth} keptKey={keptKey}
      reorder={reorder && { block: reorder.blockField, group: reorder.groupField, movable: reorder.movableField }} onReorder={reorder?.onReorder}
      onRowAction={onRowAction} onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} testID={testID} className={className} style={style} scrollBar={hasScrollBar} initialScroll={initialScroll} followEnd={shouldFollowEnd} onRange={onVisibleRange}>
      {reactRow && reactIndex >= 0 ? <view key={reactKey} index={reactIndex} style={{ h: rowHeight, w: "full" }}>{reactRow.content}</view> : undefined}
      {reorder ? <view key="reorder-lift" slot="reorder-lift" style={{ h: rowHeight, w: "full" }}>{reorder.lift}</view> : undefined}
    </tlist>
  );
}

export const TemplateList = memo(TemplateListBody) as typeof TemplateListBody;
