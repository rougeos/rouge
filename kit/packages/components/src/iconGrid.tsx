// The icon grid: items as large icons or pictures over their names, in lines that hold as many as
// fit and reflow with the width (Files' large icon view; the owner, 2026-12-23: "I'm thinking big
// icons, list, and columns. But unlike macOS, we won't allow free layout in icon mode."). The
// order is the app's; an item has no place of its own.
//
// Its interface is the table's, word for word where the meaning is the same, so that one selection,
// one `reveal` and one `contentKey` can serve both views of a folder.
//
// Built on the template list (docs/lists.md): a line is one record with a field set for each of its
// places, so only the lines near the view are built, and scrolling asks nothing of the app. The line
// is written once, with MAX_COLUMNS places, and a record fills those that its width has. A change of
// width that changes how many fit makes the lines again (FitCount says when), and what the person
// was at stays in view: the keyboard's item if it was, else the first one shown.
//
// The selection is the list's and the table's (selection.ts), with lines of several items.
// A selected item shows one shape behind its icon and another behind its name (owner, T775), so that
// the icon keeps its ink; the name's is as tall as a row of a list.
//
// A name too long for its two lines is cut in its middle, so that its end stays, and is shown whole
// in a tooltip. A picture has the corner and the hairline of the table's (owner, T642). An icon that is
// a drawing in colors (drawn-icons.ts: a folder) has neither, and is the ordinary one when it is
// selected too, since the shape behind it is gray (T2386).
//
// A press on the empty ground between and after the items clears the selection, unless Shift or
// Command is held, and gives the grid the focus.
import { useCallback, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { Image, native, TemplateList, when, type DecodedImage, type KeyDownEvent, type PressEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { CellField, EDITING_KEYS, type ItemEdit } from "./cellField.tsx";
import { CutTextTooltip } from "./cutTextTooltip.tsx";
import { EmptyContent } from "./emptyContent.tsx";
import { isDrawnIcon, type DrawnIcon } from "./drawn-icons.ts";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import { FitCount } from "./fitCount.tsx";
import { useForced, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { useMetrics, wrappingLabelStyle } from "./scale.ts";
import { GRID_KEYS, useSelectable } from "./selectable.ts";
import { selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type SelectionLook } from "./selection-look.ts";
import type { SelectionMode } from "./selection.ts";
import { useEditedRow } from "./useEditedRow.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";

//
// Types.
//

export type IconGridSize = 48 | 64 | 96;

type Tone = "primary" | "secondary" | "accent";
type Place = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23;

const SELS = ["rest", "off", "f", "a", "t"] as const;
type Sel = (typeof SELS)[number];

const INKS = ["secondary", "primary", "accent"] as const;
type Ink = (typeof INKS)[number];

/** One item in its line. */
interface Cell {
  readonly key: string;
  readonly title: string;
  readonly icon: IconData | DrawnIcon;
  readonly ink: Ink;
  readonly picture: DecodedImage | null;
  /** The icon's, when it is a drawing. */
  readonly drawing: DecodedImage | undefined;
  readonly sel: Sel;
  readonly isSelected: boolean;
  /** The keyboard's item, when it draws the focus ring. */
  readonly isCursor: boolean;
  /** It opens nothing (`isOpenable`). */
  readonly isShut: boolean;
}

// A line's record, as the template's row reads it: `p` is whether its width has the place, and the
// others are the place's item. A place without an item, or that the width does not have, has no
// fields at all, which the core reads as unset.
type Line = { readonly key: string }
  & { readonly [P in `p${Place}`]: boolean }
  & { readonly [P in `k${Place}` | `t${Place}`]: string }
  & { readonly [P in `g${Place}`]: IconData | undefined }
  & { readonly [P in `d${Place}`]: DecodedImage | undefined }
  & { readonly [P in `i${Place}`]: Ink }
  & { readonly [P in `m${Place}`]: DecodedImage | null }
  & { readonly [P in `s${Place}`]: Sel }
  & { readonly [P in `o${Place}` | `c${Place}` | `f${Place}` | `x${Place}`]: boolean };

/** What a line's places draw that differs between the template and the line React draws. */
interface LineValues {
  readonly ink: (place: Place) => any;
  readonly sel: (place: Place) => any;
  readonly hasNoPicture: (place: Place) => any;
  readonly placeKey: (place: Place) => string | number;
}

//
// Constants.
//

const MAX_COLUMNS = 24;
const PLACES = Array.from({ length: MAX_COLUMNS }, (_, i) => i as Place);
/** The narrowest an item may be, by its icon's size: room for the name's words, and 16 between two
 *  names at least. The first is the tile of a folder in the dock (T780). */
const WIDTHS: Record<IconGridSize, number> = { 48: 112, 64: 128, 96: 144 };
// An item's padding above and below, the space between its icon and its name's shape, and the space between two
// lines: the classes below say the same.
const PAD_TOP = 8;
const PAD_BOTTOM = 4;
const NAME_GAP = 6;
const LINE_GAP = 8;
const NAME_LINES = 2;
/** The grid's inset around its lines (the Scroller's `p-2`). */
const INSET = 8;

//
// Props.
//

export interface IconGridProps<T> {
  /** The grid's accessible name. */
  readonly label: Text;
  /** In reading order: the app sorts and filters. */
  readonly items: readonly T[];
  /** An item's key: selection and events name items by it. */
  readonly itemKey: (item: T) => string;
  /** The whole name; the grid cuts it. Type-select goes by it. */
  readonly title: (item: T) => string;
  /** A sign in one ink, or a drawing in colors (`drawnIcons.folder`), which takes no `iconTone` and has
   *  no filled twin. One grid may have both. */
  readonly icon: (item: T) => IconData | DrawnIcon;
  /** The icons are drawn as their filled twins, where they have one. */
  readonly isIconFilled?: boolean;
  /** As the table's `iconTone`. */
  readonly iconTone?: (item: T) => Tone;
  /** A picture in the place of an item's icon, for an item that has one, as the table's `picture`:
   *  fitted whole in the icon's box, so twice `iconSize` pixels a side are enough for any display. */
  readonly picture?: (item: T) => DecodedImage | undefined;
  /** Items that cannot be selected. */
  readonly isDisabled?: (item: T) => boolean;
  /** As the table's: the items `onOpen` can do something with; every item, when left out. A double
   *  press on another only selects it, and assistive technology is not offered Open there. */
  readonly isOpenable?: (item: T) => boolean;
  /** The icon's box, in points. Fixed for the grid's life. */
  readonly iconSize?: IconGridSize;
  readonly selectionMode?: SelectionMode;
  /** The selected items' keys (controlled). */
  readonly selected?: readonly string[];
  readonly defaultSelected?: readonly string[];
  /** As the table's. */
  readonly look?: SelectionLook;
  /** Shown when there are no items. */
  readonly emptyText?: Text;
  /** As the table's and the list's: shown in the place of `emptyText` when there are no items. */
  readonly emptyContent?: ReactNode;
  /** As the table's: the grid takes the keyboard focus as it appears. */
  readonly shouldAutoFocus?: boolean;
  /** Keep this item in view, as the table's. */
  readonly reveal?: string;
  /** What the grid shows (a folder's id), as the table's: when it changes, the grid shows its
   *  start, or the `reveal` item, in the frame that draws the new items. */
  readonly contentKey?: string | number;
  /** One item's name being edited, for as long as the app gives it: a field in the name's place,
   *  centered, one line, with the error under it over what is below; nothing moves. As the table's
   *  `edit`: the field belongs to the item and moves with it, and the app has the last word on when
   *  it ends. */
  readonly edit?: ItemEdit;
  /** Previews only: `focus` draws the grid as keyboard-focused. */
  readonly forceState?: readonly ForcedState[];
  readonly className?: string;
  readonly testID?: string;
  readonly onSelectionChange?: (keys: string[]) => void;
  /** An item was pressed twice, or asked to open by assistive technology, which is offered that
   *  when this is given as the grid appears. Return is the window's, as in the table. */
  readonly onOpen?: (keys: string[]) => void;
  /** A key the grid takes while it has the focus, before the grid acts on it; return true to say
   *  the app used it. */
  readonly onKeyDown?: (e: KeyDownEvent) => boolean | void;
  /** The items in view changed: their keys, in order, for an app that does work only for them (a
   *  thumbnail). Those of every line at least partly in view, and at most two lines more. As the
   *  table's `onRowsInView`. */
  readonly onItemsInView?: (keys: readonly string[]) => void;
}

//
// Style.
//

// `group` for the keyboard's item, whose ring shows while the grid has the focus (as the table's).
const Frame = tiwi(Column)`
  grow
  min-h-0
  rounded-lg
  corner-continuous

  ${{
    ring: {
      item: "group",
      quiet: `
        group
        outline-none
      `,
    },
  }}
`;

const Body = tiwi(Column)`
  grow
  min-h-0
  w-full
`;

// Where the lines are laid out across, for the count of what fits.
const Across = tiwi.view`
  absolute
  top-0
  start-2
  end-2
  h-0
`;

const Scroller = tiwi(TemplateList<Line>)`
  grow
  min-h-0
  w-full
  p-2
  scroll-bar-inset-y-0
`;

// Around the lines, whose scroll view fills the room.
const CutNames = tiwi(CutTextTooltip)`
  grow
  min-h-0
  w-full
`;

const Items = tiwi(Row)`
  w-full
  items-start
`;

// The places of a line share its width evenly, a last line's missing items keeping theirs.
const PlaceBox = tiwi(Column)`
  grow
  w-0
  items-center
`;

const Item = tiwi(Column)`
  items-center
  h-full
  px-0.5
  pt-2
  pb-1
  gap-1.5
  rounded-lg
  corner-continuous
  text-primary

  ${{
    faded: "opacity-disabled",
  }}
`;

const Cursor = tiwi.view`
  absolute
  inset-0
  rounded-lg
  corner-continuous

  ${{
    cur: `
      group-focus-visible:ring-2
      ring-focus-ring
      ring-inset
    `,
  }}
`;

const IconBox = tiwi(Column)`
  shrink-0
  items-center
  justify-center

  ${{
    ink: {
      secondary: "text-secondary",
      primary: "text-primary",
      accent: "text-accent",
    },
  }}
`;

// The shape behind the icon alone, a little larger than its box.
const IconBack = tiwi.view`
  absolute
  -inset-1
  rounded-lg
  corner-continuous

  ${{
    sel: {
      rest: "",
      off: "",
      f: `
        bg-fill-3
        inactive:bg-fill-2
      `,
      a: "bg-fill-2",
      t: "bg-fill-2",
    },
  }}
`;

const Glyph = tiwi.icon`
  shrink-0
`;

// The box is the largest it may be: the core gives it each picture's own shape (docs/lists.md),
// which the corner and the hairline follow. That needs the size in classes, not in a style.
const Picture = tiwi(Image)`
  shrink-0
  rounded-[4px]
  border-hairline
  border-line-2

  ${{
    size: {
      "48": `
        w-12
        h-12
      `,
      "64": `
        w-16
        h-16
      `,
      "96": `
        w-24
        h-24
      `,
    },
  }}
`;

const NameBox = tiwi(Column)`
  max-w-full
  rounded-md
  corner-continuous
  px-1.5

  ${{
    sel: {
      rest: "",
      off: "",
      f: `
        bg-fill-3
        inactive:bg-fill-2
      `,
      a: `
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      t: `
        bg-accent-tint
        inactive:bg-fill-2
      `,
    },
  }}
`;

const Name = tiwi.text`
  text-center
  whitespace-normal
  line-clamp-2
  truncate-middle
`;

// The edited name's place: as tall as the name's shape of one line.
const NameEdit = tiwi(Row)`
  w-full
  justify-center
  items-center
`;

const EmptyLayout = tiwi(Column)`
  grow
  items-center
  justify-center
`;

const Empty = tiwi.text`
  text-secondary
`;

//
// Component.
//

export function IconGrid<T>(props: IconGridProps<T>) {
  const {
    label, items, itemKey, title, icon, isIconFilled = false, iconTone, picture, isDisabled, isOpenable, iconSize = 64, selectionMode = "multiple",
    selected, defaultSelected, look: ownLook = "accent", emptyText = t`No Items`, emptyContent, shouldAutoFocus, reveal, contentKey,
    edit, forceState, className, testID = "grid", onSelectionChange, onOpen, onKeyDown, onItemsInView,
  } = props;
  const forced = useForced(forceState);
  const { direction } = useLocale();
  const m = useMetrics();
  // Nothing is drawn until the width is known: a guess would move every item a frame later.
  const [fitting, setFitting] = useState<number | undefined>(undefined);
  const columns = Math.min(MAX_COLUMNS, fitting ?? 1);
  // The shape behind a name of one line is as tall as a row of a list (owner, T775); a second line adds a line.
  const itemHeight = PAD_TOP + iconSize + NAME_GAP + m.height + (NAME_LINES - 1) * m.line + PAD_BOTTOM;
  const lineHeight = itemHeight + LINE_GAP;

  const order = useMemo(() => items.map(itemKey), [items, itemKey]);
  const disabled = useMemo(() => new Set(isDisabled ? items.filter(isDisabled).map(itemKey) : []), [items, itemKey, isDisabled]);
  const shut = useMemo(() => new Set(isOpenable ? items.filter((item) => !isOpenable(item)).map(itemKey) : []), [items, itemKey, isOpenable]);
  const places = useMemo(() => new Map(order.map((k, i) => [k, i])), [order]);
  // An edit of an item that is here. Its line keeps one key wherever the item goes, so that the
  // line React draws for the field, and the field, stay the same ones.
  const editAt = edit ? places.get(edit.item) : undefined;
  const editing = editAt !== undefined && fitting !== undefined ? edit : undefined;
  const editLine = editing ? Math.floor(editAt! / columns) : -1;
  const keyOfLine = (l: number) => (l === editLine ? `e:${editing!.item}` : `l${l}`);
  const lineOf = (key: string) => keyOfLine(Math.floor((places.get(key) ?? 0) / columns));
  const isEditing = useRef(false);
  isEditing.current = !!editing;
  const s = useSelectable({
    order, disabled, rowHeight: lineHeight, inset: INSET, mode: selectionMode, selected, defaultSelected, onSelectionChange,
    grid: { columns, rowOf: lineOf, isRtl: direction === "rtl" },
    text: (k) => (places.has(k) ? title(items[places.get(k)!]!) : ""),
  });
  const isPreview = useFocusPreview();
  const isFocused = s.focused || !!editing || !!forced.forceState?.includes("focus") || isPreview;
  const look = useSelectionLook(ownLook, "list");
  const family = selectionFamily(look, isFocused);
  const drawnOf = useDrawnIcons(iconSize);

  // The template's handlers are captured once: they reach the current props through this.
  const open = useRef((_key: string) => {});
  open.current = (key) => {
    if (!shut.has(key)) {
      onOpen?.([key]);
    }
  };
  const onKey = (e: KeyDownEvent) => {
    if (onKeyDown?.(e) === true) {
      return;
    }
    s.onKey(e);
  };

  // The items in view, from the lines the list shows.
  const range = useRef<readonly [number, number] | undefined>(undefined);
  const report = useRef(onItemsInView);
  report.current = onItemsInView;
  const reported = useRef<readonly string[] | undefined>(undefined);
  const now = useRef({ order, columns });
  now.current = { order, columns };
  const reportInView = useCallback(() => {
    const { order: o, columns: n } = now.current, r = range.current;
    if (!report.current || (o.length > 0 && !r)) {
      return;
    }
    // A line earlier than the range, which leaves out the inset above the lines.
    const keys = r ? o.slice(Math.max(0, r[0] - 1) * n, r[1] * n) : [];
    const was = reported.current;
    if (was && was.length === keys.length && was.every((k, i) => k === keys[i])) {
      return;
    }
    reported.current = keys;
    report.current(keys);
  }, []);
  const { isAway: isEditAway, onRange: onEditRange, show: showEdit, leave: leaveEdit, onFocus: onEditFocus } = useEditedRow(s.listRef, editing && keyOfLine(editLine), editLine, editing?.item);
  const onVisibleRange = useCallback((first: number, last: number) => {
    range.current = [first, last];
    reportInView();
    onEditRange(first, last);
  }, [reportInView]);

  // Where the list goes with a change, in the frame that draws it: as the table's for the item to
  // reveal and for other content, and for other lines, to what the person was at.
  const shown = reveal !== undefined && places.has(reveal) ? reveal : undefined;
  const sent = useRef<{ list: unknown; item: string | undefined; content: unknown; columns: number }>({ list: undefined, item: shown, content: contentKey, columns });
  useLayoutEffect(() => {
    const list = s.listRef.current;
    const was = sent.current;
    sent.current = { list, item: shown, content: contentKey, columns };
    if (!list || was.list !== list) {
      return;
    }
    const r = range.current;
    if (was.content !== contentKey) {
      native.show(list, shown !== undefined ? { row: lineOf(shown) } : "start");
      range.current = r && [0, r[1] - r[0]];
    } else if (shown !== undefined && shown !== was.item) {
      native.show(list, { row: lineOf(shown) });
    } else if (was.columns !== columns && r) {
      const [from, to] = [r[0] * was.columns, r[1] * was.columns];
      const at = s.state.cursor !== null ? places.get(s.state.cursor) : undefined;
      const kept = at !== undefined && at >= from && at < to ? at : from;
      native.show(list, from === 0 ? "start" : { visible: keyOfLine(Math.floor(kept / columns)) });
    }
  }, [shown, contentKey, columns, items.length === 0]);
  useLayoutEffect(() => {
    if (order.length === 0) {
      range.current = undefined;
    }
    reportInView();
  }, [order, columns, reportInView, !onItemsInView]);

  // Read at each render, as the table's: an app may look the pictures up in a map it changes. The
  // same ones again are the same list, which prepares no line.
  const read = picture && items.map((item) => picture(item));
  const kept = useRef(read);
  if (read?.length !== kept.current?.length || read?.some((v, i) => v !== kept.current?.[i])) {
    kept.current = read;
  }
  const pictures = kept.current;

  // A line keeps its record while its items, their pictures and their selection are unchanged.
  const cache = useRef(new Map<string, { sources: readonly unknown[]; line: Line }>());
  const lines = useMemo<Line[]>(() => {
    const next = new Map<string, { sources: readonly unknown[]; line: Line }>();
    const out = Array.from({ length: Math.ceil(items.length / columns) }, (_, l) => {
      const key = keyOfLine(l);
      const cells = items.slice(l * columns, (l + 1) * columns).map((item, i): Cell & { item: T } => {
        const k = order[l * columns + i]!;
        const isSelected = s.state.selected.has(k);
        const shown = icon(item);
        return {
          item, key: k, title: title(item), icon: shown, drawing: isDrawnIcon(shown) ? drawnOf(shown, false) : undefined, picture: pictures?.[l * columns + i] ?? null, isSelected,
          sel: disabled.has(k) ? "off" : isSelected ? family : "rest",
          ink: iconTone?.(item) ?? "secondary",
          isCursor: s.state.cursor === k && !(isSelected && selectionShowsFocus(look)),
          isShut: shut.has(k),
        };
      });
      const sources = [columns, ...cells.flatMap((c) => [c.item, c.picture, c.drawing, c.sel, c.isCursor, c.isShut])];
      const old = cache.current.get(key);
      if (old && old.sources.length === sources.length && old.sources.every((v, i) => v === sources[i])) {
        next.set(key, old);
        return old.line;
      }
      const fields: Record<string, unknown> = { key };
      for (let i = 0; i < columns; i++) {
        const c = cells[i];
        fields[`p${i}`] = true;
        if (c) {
          Object.assign(fields, {
            [`k${i}`]: c.key, [`t${i}`]: c.title, [`g${i}`]: isDrawnIcon(c.icon) ? undefined : c.icon, [`d${i}`]: c.drawing, [`i${i}`]: c.ink, [`m${i}`]: c.picture,
            [`s${i}`]: c.sel, [`o${i}`]: c.isSelected, [`c${i}`]: c.isCursor, [`x${i}`]: c.isShut,
            // A disabled item fades whole, as a list's row does.
            [`f${i}`]: c.sel === "off",
          });
        }
      }
      const line = fields as unknown as Line;
      next.set(key, { sources, line });
      return line;
    });
    cache.current = next;
    return out;
  }, [items, order, columns, s.state.selected, s.state.cursor, disabled, family, look, title, icon, iconTone, pictures, drawnOf, shut, editLine, editing?.item]);

  const text = { size: m.text, lh: m.line };
  // Selected or not, so that a selection moves nothing.
  const namePadding = wrappingLabelStyle(m);
  const box = { w: iconSize, h: iconSize };

  const hasEmptyContent = items.length === 0 && emptyContent != null && emptyContent !== false;
  // A line, written once for the template and for the one line React draws (`editing`).
  const drawLine = (r: Line, v: LineValues, field?: { readonly place: number; readonly content: ReactNode }) => (
    <Items role="row" style={{ h: lineHeight }}>
      {PLACES.map((i) => when(r[`p${i}`], (
        <PlaceBox key={v.placeKey(i)} role="none" style={{ h: itemHeight }}>
          {when(r[`k${i}`], (
            <Item
              role="gridcell"
              aria-label={r[`t${i}`]}
              aria-selected={r[`o${i}`]}
              aria-disabled={r[`f${i}`]}
              testID={`${testID}-${r[`k${i}`]}`}
              focusable={false}
              pressSelects
              $faded={r[`f${i}`]}
              style={{ w: WIDTHS[iconSize] }}
              onPress={(e: PressEvent) => {
                // The press that left the field, where the app kept the edit.
                if (isEditing.current) {
                  return;
                }
                const key = String(r[`k${i}`]);
                s.live.current(key, { shift: e.shift, cmd: e.cmd, alt: e.alt });
                // The second press of a double press opens what the first selected.
                if (e.count >= 2 && !e.shift && !e.cmd) {
                  open.current(key);
                }
              }}
              accessibleActions={onOpen ? [{ name: t`Open`, isDisabled: r[`x${i}`], onInvoke: () => {
                // Asked while a name is edited: the draft, the field and the selection stay.
                if (isEditing.current) {
                  return;
                }
                const key = String(r[`k${i}`]);
                s.live.current(key, { shift: false, cmd: false, alt: false });
                open.current(key);
              } }] : undefined}
            >
              {field?.place === i ? undefined : <Cursor role="none" $cur={r[`c${i}`]} />}
              <IconBox role="none" $ink={v.ink(i)} style={box}>
                <IconBack role="none" $sel={v.sel(i)} />
                {when(v.hasNoPicture(i), when(r[`g${i}`], <Glyph glyph={r[`g${i}`]!} filled={isIconFilled} stroke={1.25} style={box} />))}
                {when(v.hasNoPicture(i), when(r[`d${i}`], <DrawnIconPicture picture={r[`d${i}`]!} size={iconSize} windows="all" testID={`${testID}-${r[`k${i}`]}-drawing`} />))}
                {when(r[`m${i}`], <Picture source={{ pixels: r[`m${i}`]! }} $size={`${iconSize}`} testID={`${testID}-${r[`k${i}`]}-picture`} isDecorative />)}
              </IconBox>
              {field?.place === i ? (
                <NameEdit role="none" style={{ h: m.height }}>{field.content}</NameEdit>
              ) : (
                <NameBox role="none" $sel={v.sel(i)} style={namePadding}>
                  <Name style={text}>{r[`t${i}`]}</Name>
                </NameBox>
              )}
            </Item>
          ))}
        </PlaceBox>
      )))}
    </Items>
  );
  // The places of the edited line are known by their items: the field stays the same element when
  // its item takes another place.
  const edited = editing ? lines[editLine] : undefined;
  const editedPlace = editing ? editAt! % columns : -1;
  const editedRow = editing && edited ? {
    key: edited.key,
    content: drawLine(edited, {
      ink: (i) => edited[`i${i}`], sel: (i) => edited[`s${i}`], hasNoPicture: (i) => edited[`m${i}`] === null, placeKey: (i) => edited[`k${i}`] ?? i,
    }, {
      place: editedPlace,
      content: (
        <CellField
          key={editing.item}
          label={editing.label}
          text={editing.text}
          initialSelection={editing.initialSelection}
          error={editing.error}
          reasonAlign="center"
          isAway={isEditAway}
          isPreview={!!forced.forceState?.includes("focus")}
          metrics={m}
          height={m.height - 4}
          testID={`${testID}-edit`}
          onChange={editing.onChange}
          onCommit={editing.onCommit}
          onCancel={editing.onCancel}
          onShow={showEdit}
          leaveRef={leaveEdit}
        />
      ),
    }),
  } : undefined;

  return (
    <Frame
      ref={s.wrapRef}
      $ring={s.state.selected.size > 0 && selectionShowsFocus(look) ? "quiet" : "item"}
      className={className}
      role="grid"
      aria-label={label}
      aria-multiselectable={selectionMode === "multiple"}
      testID={testID}
      focusable
      autoFocus={shouldAutoFocus}
      forceState={forced.forceState}
      // While a name is edited its field has the keys: a letter typed there selects no item. The controls of an
      // empty grid keep theirs, as a list's.
      keys={editing ? EDITING_KEYS : hasEmptyContent ? undefined : GRID_KEYS}
      onKeyDown={onKey}
      // Its own focus or that of what is in it: the field of an edit gives it back without the
      // selection ever changing its color.
      onFocusWithin={s.setFocused}
      onFocus={onEditFocus}
    >
      <Across role="none"><FitCount width={WIDTHS[iconSize]} onChange={setFitting} /></Across>
      <Body ref={s.bodyRef} measure role="none" focusable={false} onPress={(e: PressEvent) => {
        // The press that left the field, where the app kept the edit.
        if (!isEditing.current) {
          s.pressEmpty({ shift: e.shift, cmd: e.cmd, alt: e.alt });
        }
      }}>
        {hasEmptyContent ? (
          <EmptyContent holder={s.wrapRef}>{emptyContent}</EmptyContent>
        ) : items.length === 0 ? (
          <EmptyLayout role="none"><Empty testID={`${testID}-empty`}>{emptyText}</Empty></EmptyLayout>
        ) : fitting === undefined ? undefined : (
          <CutNames isEnabled testID={testID}>
            <Scroller
              items={lines}
              keyField="key"
              rowHeight={lineHeight}
              listRef={s.listRef}
              initialScroll={shown !== undefined ? { row: lineOf(shown) } : undefined}
              onVisibleRange={onVisibleRange}
              testID={`${testID}-list`}
              reactRow={editedRow}
              row={(r) => drawLine(r as unknown as Line, {
                ink: (i) => r[`i${i}`].is(...INKS), sel: (i) => r[`s${i}`].is(...SELS), hasNoPicture: (i) => r[`m${i}`].not(), placeKey: (i) => i,
              })}
            />
          </CutNames>
        )}
      </Body>
    </Frame>
  );
}
