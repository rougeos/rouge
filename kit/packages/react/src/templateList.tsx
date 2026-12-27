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
import { memo, useCallback, useMemo, useRef, type ReactNode, type Ref } from "react";
import { capture, withRecord, type Captured, type Fields } from "./template.ts";
import { toWire, type HostNode } from "./reconciler.ts";
import type { CompiledStyle, ScrollPlace } from "./elements.ts";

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
  /** The row, written once; `r` stands for any record. */
  readonly row: (r: Fields<T>) => ReactNode;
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
   *  when only the items under them change. */
  readonly onVisibleRange?: (first: number, last: number) => void;
  /** Records' rows drawn by React in the place of the template's, for what a template cannot
   *  express: a text field, state of its own, a heading among the rows. Each names its record by its
   *  key; its row moves with it when the items are sorted, keeps its state, and is not drawn while no
   *  item has the key. Every other row stays the template's. For a few rows: each is mounted whether
   *  it is in view or not. */
  readonly reactRows?: readonly { readonly key: string; readonly content: ReactNode; readonly height?: number }[];
}

//
// Component.
//

function TemplateListBody<T extends object>(props: TemplateListProps<T>) {
  const { items, keyField, countedField, rowHeight, row, className, style, testID, hasScrollBar, listRef, initialScroll, shouldFollowEnd, onVisibleRange, reactRows } = props;
  // Made once, at the first render; an error names what the template cannot express.
  const cap = useRef<Captured | null>(null);
  cap.current ??= capture(row as (r: unknown) => ReactNode, toWire);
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
  const onRowAction = useCallback((key: string, action: number, mods: { shift: boolean; cmd: boolean; alt: boolean; count: number }, at?: { x: number; y: number }) => {
    const rec = byKey(key);
    const h = cap.current?.handlers[action];
    if (rec && h) withRecord(rec as Record<string, unknown>, () => h(at ?? { type: "press", key, ...mods }));
  }, [byKey]);
  // Where each of React's rows stands among the items.
  const reactKeys = reactRows?.map((r) => r.key).join("\n");
  const reactIndexes = useMemo(() => {
    const wanted = new Set(reactRows?.map((r) => r.key));
    const found = new Map<string, number>();
    items.forEach((it, i) => {
      const k = String((it as any)[keyField]);
      if (wanted.has(k)) found.set(k, i);
    });
    return found;
  }, [items, keyField, reactKeys]);
  return (
    <tlist ref={listRef} template={cap.current.root} keyField={keyField} countedField={countedField} items={items} estimate={rowHeight}
      onRowAction={onRowAction} testID={testID} className={className} style={style} scrollBar={hasScrollBar} initialScroll={initialScroll} followEnd={shouldFollowEnd} onRange={onVisibleRange}>
      {reactRows?.map(({ key, content, height }) => {
        const index = reactIndexes.get(key);
        return index === undefined ? undefined : <view key={key} index={index} style={{ h: height ?? rowHeight, w: "full" }}>{content}</view>;
      })}
    </tlist>
  );
}

export const TemplateList = memo(TemplateListBody) as typeof TemplateListBody;
