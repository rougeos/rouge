// The icon grid: items as large icons or pictures over their names, in lines that hold as many as
// fit and reflow with the width (Files' large icon view; the owner, 2026-12-23: "I'm thinking big
// icons, list, and columns. But unlike macOS, we won't allow free layout in icon mode."). The
// order is the app's; an item has no place of its own.
//
// Its interface is the table's, word for word where the meaning is the same, so that one selection,
// one `reveal` and one `contentKey` can serve both views of a folder.
//
// Built on the template list (docs/lists.md), with an item's width: an item is one record, and the core
// finds how many fit in a line as it lays the frame out. So only the items near the view are built,
// scrolling and resizing ask nothing of the app, and every frame has its items in their places. What
// the person was at stays in view: the keyboard's item if it was, else the first one shown.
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
// Apps (T3248): an item with `app` has that app's icon in the place of its sign and of a picture, as a
// table's row has (appIconPicture.tsx). What an item is beside its name, and that an app is not
// installed, a screen reader hears only through `description`: nothing of it is drawn.
//
// A menu for the items: inside a ContextMenu whose entries are made for the rows, as around the table
// (row-menu.ts); the outline of an item it alone is about goes around the item's own shape, as the
// ring does. The space under an item, up to the next line, is no item's.
//
// A press on the empty ground between and after the items clears the selection, unless Shift or
// Command is held, and gives the grid the focus. Where several items can be chosen, a press that
// travels from there draws a rectangle and selects the items it touches, as the Finder's icon view
// does (useSweep.ts). An item is what a press on it would take: its box, not the room beside it or
// under it.
import { useCallback, useLayoutEffect, useMemo, useRef, type ReactNode } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { Image, native, TemplateList, when, type DecodedImage, type KeyDownEvent, type Offer, type PressEvent } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { tiwi } from "@rouge-kit/style";
import { iconShape } from "./app-icons.ts";
import { AppIconPicture } from "./appIconPicture.tsx";
import { Column } from "./column.tsx";
import { CellField, EDITING_KEYS, type ItemEdit } from "./cellField.tsx";
import { CutTextTooltip } from "./cutTextTooltip.tsx";
import { EmptyContent } from "./emptyContent.tsx";
import { isDrawnIcon, type DrawnIcon } from "./drawn-icons.ts";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import { isSameOffer } from "./offer.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { GRID_KEYS_WITH_MENU, MENU_KEY, MENU_KEYS, noMenu, useRowMenu } from "./row-menu.ts";
import { Row } from "./row.tsx";
import { useMetrics, wrappingLabelStyle } from "./scale.ts";
import { GRID_KEYS, useSelectable } from "./selectable.ts";
import { selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type SelectionLook } from "./selection-look.ts";
import type { SelectionMode } from "./selection.ts";
import { useEditedRow } from "./useEditedRow.ts";
import { useSweep, type SweepBox } from "./useSweep.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";
import { useRowAppIcons } from "./useRowAppIcons.ts";

//
// Types.
//

export type IconGridSize = 48 | 64 | 96;

type Tone = "primary" | "secondary" | "accent";

const SELS = ["rest", "off", "f", "a", "t"] as const;
type Sel = (typeof SELS)[number];

const INKS = ["secondary", "primary", "accent"] as const;
type Ink = (typeof INKS)[number];

// How an item that is not there now (`isAbsent`) is drawn, by what its name lies on.
const PRESENCES = ["there", "absent", "absent-accent"] as const;
type Presence = (typeof PRESENCES)[number];

/** An item's record, as the template reads it. */
interface Cell {
  readonly key: string;
  readonly title: string;
  readonly glyph: IconData | undefined;
  /** The icon's picture, when it is a drawing. */
  readonly drawing: DecodedImage | undefined;
  readonly ink: Ink;
  readonly picture: DecodedImage | null;
  /** The app's icon by how it is drawn, or its plate: left out of an item that names no app. */
  readonly plate?: true;
  readonly square?: DecodedImage;
  readonly cut?: DecodedImage;
  readonly whole?: DecodedImage;
  /** Left out of a grid with no `isAbsent`. */
  readonly presence?: Presence;
  /** What a screen reader hears after the name (`description`). */
  readonly description?: string;
  readonly sel: Sel;
  readonly isSelected: boolean;
  /** A disabled item fades whole, as a list's row does. */
  readonly isFaded: boolean;
  /** The keyboard's item, when it draws the focus ring. */
  readonly isCursor: boolean;
  /** The item an open menu is about, when the selection does not say so. */
  readonly isOutlined: boolean | undefined;
  /** It opens nothing (`isOpenable`). */
  readonly isShut: boolean;
  /** What a drag of the item carries out of the window (`offer`). */
  readonly offer: Offer | null;
}

/** What differs between the template and the item React draws. */
interface CellValues {
  readonly ink: any;
  readonly sel: any;
  readonly hasNoPicture: any;
  readonly presence: any;
  readonly isDimmed: any;
}

//
// Constants.
//

/** An item's width, by its icon's size: room for the name's words, and 16 between two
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
// What assistive technology takes the grid and an item for. On Linux a list of options: a reader is told that
// another option is selected, and says its name. Of another cell it is told nothing, and with the focus on a cell
// Orca read its whole line at each arrow up or down (T2607). VoiceOver keeps the grid.
const ROLES = process.platform === "darwin" ? { items: "grid", item: "gridcell" } as const : { items: "listbox", item: "option" } as const;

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
  /** As the table's `app`: the app an item is, whose icon takes the place of the item's sign, in our
   *  shape and with our shadow. Where an item has both `app` and `picture`, the app wins. Undefined
   *  for an item that names no app, which keeps its own. `{ icon: undefined }` is an app with no icon:
   *  it has the plate. `icon` is what `apps.names` gives. Read for every item when the grid renders,
   *  as `picture` is. Given as the grid appears, or never. */
  readonly app?: (item: T) => { readonly icon: AppIconFile | undefined } | undefined;
  /** As the table's `isAbsent`: items whose thing is not there now, though the item is and answers as
   *  any other (an app that was removed and whose data was kept): it is selected, opened and reached
   *  with the keyboard. Its app icon and name are paler, at rest and selected. A paler item tells a
   *  screen reader nothing: say what it is in `description`. An item that cannot be used is
   *  `isDisabled`. Given as the grid appears, or never. */
  readonly isAbsent?: (item: T) => boolean;
  /** What more there is to say of an item ("Uninstalled, data kept"), as a Sidebar row's `tooltip`
   *  is to a screen reader: the item's description, after its name and never part of it. Nothing of
   *  it is drawn, and the grid has no words of its own for it. Given as the grid appears, or never. */
  readonly description?: (item: T) => Text | undefined;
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
  /** What an item's drag carries out of the window, as the table's `offer`: a selected item takes
   *  what every selected item offers, in their order here; another, its own alone. */
  readonly offer?: (item: T) => Offer | undefined;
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
  /** Previews only: the sweep's rectangle as a pointer would draw it, from the grid's start edge and top. */
  readonly forcedSweep?: SweepBox;
  readonly className?: string;
  readonly testID?: string;
  /** As the table's. `isFinal` is false while a rectangle is being drawn; one more call, with it
   *  true, says that the sweep ended (Escape: with the keys from before it). */
  readonly onSelectionChange?: (keys: string[], isFinal: boolean) => void;
  /** A drag of what its items `offer` began: what it carries, exactly, and its number. Before any
   *  receiver can have it (docs/drags.md, "Which drag it was"). */
  readonly onOfferStart?: (offer: Offer, drag: number) => void;
  /** That drag ended: dropped on a receiver that took it (`true`), or canceled. */
  readonly onOfferEnd?: (isDropped: boolean, drag: number) => void;
  /** An item was pressed twice (once for a run of quick presses, however long), or asked to open by assistive technology, which is offered that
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

const Scroller = tiwi(TemplateList<Cell>)`
  grow
  min-h-0
  w-full
  p-2
  scroll-bar-inset-y-0
`;

// Around the items, whose scroll view fills the room.
const CutNames = tiwi(CutTextTooltip)`
  grow
  min-h-0
  w-full
`;

// An item with the space under it, up to the next line.
const Tile = tiwi(Column)`
  w-full
`;

// The item's own room, without the space under it: where a menu is about this item.
const ItemFrame = tiwi(Column)`
  w-full
`;

const Item = tiwi(Column)`
  items-center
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

// Around the item a menu is about, when it is not selected (row-menu.ts): the ring's look and shape.
const Outline = tiwi.view`
  absolute
  inset-0
  rounded-lg
  corner-continuous
  ring-2
  ring-focus-ring
  ring-inset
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

  ${{
    presence: {
      there: "",
      absent: "text-secondary",
      "absent-accent": `
        text-accent-ink/70
        inactive:text-secondary
      `,
    },
  }}
`;

// The edited name's place: as tall as the name's shape of one line.
const NameEdit = tiwi(Row)`
  w-full
  justify-center
  items-center
`;

// The sweep's rectangle, over the items.
const Marquee = tiwi.view`
  absolute
  top-0
  start-0
  border-hairline
  border-line-2
  bg-fill-2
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
    label, items, itemKey, title, icon, isIconFilled = false, iconTone, picture, app, isAbsent, description, isDisabled, isOpenable, iconSize = 64, selectionMode = "multiple",
    selected, defaultSelected, look: ownLook = "accent", emptyText = t`No Items`, emptyContent, shouldAutoFocus, offer, reveal, contentKey,
    edit, forceState, forcedSweep, className, testID = "grid", onSelectionChange, onOfferStart, onOfferEnd, onOpen, onKeyDown, onItemsInView,
  } = props;
  const forced = useForced(forceState);
  const { direction, language } = useLocale();
  const m = useMetrics();
  // How many items stand in a line, as the last frame drew them: for the keys alone.
  const columns = useRef(1);
  // The shape behind a name of one line is as tall as a row of a list (owner, T775); a second line adds a line.
  const itemHeight = PAD_TOP + iconSize + NAME_GAP + m.height + (NAME_LINES - 1) * m.line + PAD_BOTTOM;
  const lineHeight = itemHeight + LINE_GAP;

  const order = useMemo(() => items.map(itemKey), [items, itemKey]);
  const disabled = useMemo(() => new Set(isDisabled ? items.filter(isDisabled).map(itemKey) : []), [items, itemKey, isDisabled]);
  const shut = useMemo(() => new Set(isOpenable ? items.filter((item) => !isOpenable(item)).map(itemKey) : []), [items, itemKey, isOpenable]);
  const places = useMemo(() => new Map(order.map((k, i) => [k, i])), [order]);
  // An edit of an item that is here. The grid looks as focused from the frame that opens it.
  const editIndex = edit ? places.get(edit.item) ?? -1 : -1;
  const editing = editIndex >= 0 ? edit : undefined;
  const isEditing = useRef(false);
  isEditing.current = !!editing;
  const s = useSelectable({
    order, disabled, rowHeight: lineHeight, inset: INSET, mode: selectionMode, selected, defaultSelected, onSelectionChange,
    grid: { columns, isRtl: direction === "rtl" },
    text: (k) => (places.has(k) ? title(items[places.get(k)!]!) : ""),
  });
  const menu = useRowMenu({
    order, disabled, selected: s.state.selected, cursor: s.state.cursor,
    elementOf: (item) => `${testID}-${item}`,
    isFocused: s.focused,
    holder: s.wrapRef,
    isEditing,
    keep: s.keep,
    blankPlace: () => {
      const r = s.bodyRef.current ? native.rect(s.bodyRef.current) : undefined;
      return r ? [r[0] + INSET, r[1] + INSET] : undefined;
    },
  });
  // A rectangle selects the items whose own boxes it touches: as wide as an item, in the middle of
  // its share of the line.
  const sweep = useSweep({
    rows: { order, disabled },
    state: s.state,
    holder: s.wrapRef,
    listRef: s.listRef,
    contentHeight: () => Math.ceil(order.length / columns.current) * lineHeight + 2 * INSET,
    hit: ([x, y, w, h], width) => {
      const inLine = columns.current, share = (width - 2 * INSET) / inLine, wide = WIDTHS[iconSize];
      const first = Math.max(0, Math.floor((y - INSET - itemHeight) / lineHeight) + 1);
      const last = Math.min(Math.ceil(order.length / inLine), Math.ceil((y + h - INSET) / lineHeight));
      const keys: string[] = [];
      for (let line = first; line < last; line++) {
        for (let i = line * inLine, n = 0; n < inLine && i < order.length; i++, n++) {
          const start = INSET + n * share + Math.max(0, share - wide) / 2;
          if (start < x + w && start + wide > x && !disabled.has(order[i]!)) {
            keys.push(order[i]!);
          }
        }
      }
      return keys;
    },
    isHeld: () => isEditing.current,
    sweep: s.sweep,
    pressEmpty: s.pressEmpty,
  });
  const drawnSweep = sweep.box ?? forcedSweep;
  const isPreview = useFocusPreview();
  const isFocused = (menu ? menu.isFocused : s.focused) || !!editing || !!forced.forceState?.includes("focus") || isPreview;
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
    if (menu && e.key === MENU_KEY) {
      menu.openForSelection();
      return;
    }
    if (onKeyDown?.(e) === true) {
      return;
    }
    s.onKey(e);
  };

  // The items in view.
  const range = useRef<readonly [number, number] | undefined>(undefined);
  const report = useRef(onItemsInView);
  report.current = onItemsInView;
  const reported = useRef<readonly string[] | undefined>(undefined);
  const now = useRef(order);
  now.current = order;
  const reportInView = useCallback(() => {
    const o = now.current, r = range.current;
    if (!report.current || (o.length > 0 && !r)) {
      return;
    }
    // A line earlier than the range, which leaves out the inset above the lines.
    const keys = r ? o.slice(Math.max(0, r[0] - columns.current), r[1]) : [];
    const was = reported.current;
    if (was && was.length === keys.length && was.every((k, i) => k === keys[i])) {
      return;
    }
    reported.current = keys;
    report.current(keys);
  }, []);
  const { isAway: isEditAway, onRange: onEditRange, show: showEdit, leave: leaveEdit, onFocus: onEditFocus } = useEditedRow(s.listRef, editing?.item, editIndex, editing?.item);
  const onVisibleRange = useCallback((first: number, last: number, inLine: number) => {
    range.current = [first, last];
    columns.current = inLine;
    reportInView();
    onEditRange(first, last);
  }, [reportInView]);

  // Where the list goes with a change, in the frame that draws it, as the table's: for the item to
  // reveal and for other content.
  const shown = reveal !== undefined && places.has(reveal) ? reveal : undefined;
  const sent = useRef<{ list: unknown; item: string | undefined; content: unknown }>({ list: undefined, item: shown, content: contentKey });
  useLayoutEffect(() => {
    const list = s.listRef.current;
    const was = sent.current;
    sent.current = { list, item: shown, content: contentKey };
    if (!list || was.list !== list) {
      return;
    }
    const r = range.current;
    if (was.content !== contentKey) {
      // Other content is opened, not scrolled to: at once.
      native.show(list, shown !== undefined ? { row: shown } : "start", false);
      range.current = r && [0, r[1] - r[0]];
    } else if (shown !== undefined && shown !== was.item) {
      native.show(list, { row: shown });
    }
  }, [shown, contentKey, items.length === 0]);
  useLayoutEffect(() => {
    if (order.length === 0) {
      range.current = undefined;
    }
    reportInView();
  }, [order, reportInView, !onItemsInView]);

  // Read at each render, as the table's: an app may look the pictures up in a map it changes. The
  // same ones again are the same list, which prepares no record.
  const read = picture && items.map((item) => picture(item));
  const kept = useRef(read);
  if (read?.length !== kept.current?.length || read?.some((v, i) => v !== kept.current?.[i])) {
    kept.current = read;
  }
  const pictures = kept.current;
  const offers = useMemo(() => offer && items.map(offer), [items, offer]);
  const appIcons = useRowAppIcons(items, app, iconSize);

  // An item keeps its record while it, its picture and its selection are unchanged.
  const cache = useRef(new Map<string, { sources: readonly unknown[]; cell: Cell }>());
  const cells = useMemo<Cell[]>(() => {
    const next = new Map<string, { sources: readonly unknown[]; cell: Cell }>();
    const out = items.map((item, i): Cell => {
      const k = order[i]!;
      const shape = icon(item);
      const appImage = appIcons?.[i];
      const drawing = isDrawnIcon(shape) && appImage === undefined ? drawnOf(shape, false) : undefined;
      const picture = appImage === undefined ? pictures?.[i] ?? null : null;
      const said = description?.(item);
      const isSelected = s.state.selected.has(k);
      const sel = disabled.has(k) ? "off" : isSelected ? family : "rest";
      // A disabled item is drawn as that alone: it fades whole.
      const presence: Presence | undefined = isAbsent && (sel === "off" || !isAbsent(item) ? "there" : sel === "a" ? "absent-accent" : "absent");
      // While a menu is open there is no ring but the one on the item it is about.
      const isCursor = s.state.cursor === k && !(isSelected && selectionShowsFocus(look)) && !menu?.isOpen;
      const isOutlined = menu?.outlined === k || undefined;
      const offered = offers?.[i] ?? null;
      const old = cache.current.get(k);
      const told = old && isSameOffer(old.cell.offer, offered) ? old.cell.offer : offered;
      const sources = [item, picture, appImage, presence, said, drawing, sel, isCursor, isOutlined, shut.has(k), told, language];
      if (old?.sources.every((v, n) => v === sources[n])) {
        next.set(k, old);
        return old.cell;
      }
      const appShape = appImage ? iconShape(appImage) : undefined;
      const cell: Cell = {
        key: k, title: title(item), glyph: isDrawnIcon(shape) || appImage !== undefined ? undefined : shape, drawing, ink: iconTone?.(item) ?? "secondary", picture,
        sel, isSelected, isFaded: sel === "off", isCursor, isOutlined, isShut: shut.has(k), offer: told,
        ...(appImage === null && { plate: true }),
        ...(appImage && { [appShape === "square" ? "square" : appShape === "tile" ? "cut" : "whole"]: appImage }),
        ...(presence && { presence }),
        ...(said !== undefined && { description: String(said) }),
      };
      next.set(k, { sources, cell });
      return cell;
    });
    cache.current = next;
    return out;
  }, [items, order, s.state.selected, s.state.cursor, menu?.isOpen, menu?.outlined, disabled, family, look, title, icon, iconTone, pictures, appIcons, isAbsent, description, offers, drawnOf, shut, language]);

  const text = { size: m.text, lh: m.line };
  // Selected or not, so that a selection moves nothing.
  const namePadding = wrappingLabelStyle(m);
  const box = { w: iconSize, h: iconSize };

  // An item, written once for the template and for the one item React draws (`editing`).
  const drawItem = (r: Cell, v: CellValues, field?: ReactNode) => {
    // Heard by the item's frame as well as by the item, which is passed over when it is disabled.
    const onContextMenu = !menu ? undefined : field ? noMenu : (at: { x: number; y: number }) => menu.onPress(String(r.key), at);
    return (
      <Tile role="none" style={{ h: lineHeight }}>
        <ItemFrame role="none" style={{ h: itemHeight }} onContextMenu={onContextMenu}>
          <Item
            role={ROLES.item}
            aria-label={r.title}
            aria-description={description ? r.description : undefined}
            aria-selected={r.isSelected}
            aria-disabled={r.isFaded}
            testID={`${testID}-${r.key}`}
            focusable={false}
            offer={field ? undefined : r.offer}
            pressSelects
            $faded={r.isFaded}
            style={{ h: itemHeight }}
            onContextMenu={onContextMenu}
            onPress={(e: PressEvent) => {
              // The press that left the field, where the app kept the edit.
              if (isEditing.current) {
                return;
              }
              const key = String(r.key);
              s.live.current(key, { shift: e.shift, cmd: e.cmd, alt: e.alt });
              // The second press of a double press opens what the first selected. A third or a fourth
              // of the same run opens nothing more.
              if (e.count === 2 && !e.shift && !e.cmd) {
                open.current(key);
              }
            }}
            accessibleActions={onOpen ? [{ name: t`Open`, isDisabled: r.isShut, onInvoke: () => {
              // Asked while a name is edited: the draft, the field and the selection stay.
              if (isEditing.current) {
                return;
              }
              const key = String(r.key);
              s.live.current(key, { shift: false, cmd: false, alt: false });
              open.current(key);
            } }] : undefined}
          >
            {field ? undefined : <Cursor role="none" $cur={r.isCursor} />}
            {menu && !field ? when(r.isOutlined, <Outline role="none" />) : undefined}
            <IconBox role="none" $ink={v.ink} style={box}>
              <IconBack role="none" $sel={v.sel} />
              {when(v.hasNoPicture, when(r.glyph, <Glyph glyph={r.glyph!} filled={isIconFilled} stroke={1.25} style={box} />))}
              {when(v.hasNoPicture, when(r.drawing, <DrawnIconPicture picture={r.drawing!} size={iconSize} windows="all" testID={`${testID}-${r.key}-drawing`} />))}
              {when(r.picture, <Picture source={{ pixels: r.picture! }} $size={`${iconSize}`} testID={`${testID}-${r.key}-picture`} isDecorative />)}
              {app ? when(r.plate, <AppIconPicture picture={undefined} size={iconSize} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
              {app ? when(r.square, <AppIconPicture picture={{ image: r.square!, shape: "square" }} size={iconSize} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
              {app ? when(r.cut, <AppIconPicture picture={{ image: r.cut!, shape: "tile" }} size={iconSize} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
              {app ? when(r.whole, <AppIconPicture picture={{ image: r.whole!, shape: "other" }} size={iconSize} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
            </IconBox>
            {field ? (
              <NameEdit role="none" style={{ h: m.height }}>{field}</NameEdit>
            ) : (
              <NameBox role="none" $sel={v.sel} style={namePadding}>
                <Name $presence={v.presence} style={text}>{r.title}</Name>
              </NameBox>
            )}
          </Item>
        </ItemFrame>
      </Tile>
    );
  };
  const edited = editing ? cells[editIndex] : undefined;
  const editedItem = editing && edited ? {
    key: editing.item,
    content: drawItem(edited, { ink: edited.ink, sel: edited.sel, hasNoPicture: edited.picture === null, presence: edited.presence ?? "there", isDimmed: (edited.presence ?? "there") !== "there" }, (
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
    )),
  } : undefined;

  const hasEmptyContent = items.length === 0 && emptyContent != null && emptyContent !== false;

  return (
    <Frame
      ref={s.wrapRef}
      $ring={menu?.isOpen || (s.state.selected.size > 0 && selectionShowsFocus(look)) ? "quiet" : "item"}
      className={className}
      role={ROLES.items}
      aria-label={label}
      aria-multiselectable={selectionMode === "multiple"}
      testID={testID}
      focusable
      autoFocus={shouldAutoFocus}
      forceState={forced.forceState}
      // While a name is edited its field has the keys: a letter typed there selects no item. The controls of an
      // empty grid keep theirs, as a list's.
      keys={editing ? EDITING_KEYS : hasEmptyContent ? (menu ? MENU_KEYS : undefined) : menu ? GRID_KEYS_WITH_MENU : GRID_KEYS}
      onKeyDown={onKey}
      // Its own focus or that of what is in it: the field of an edit gives it back without the
      // selection ever changing its color.
      onFocusWithin={s.setFocused}
      onFocus={(e) => {
        onEditFocus();
        s.arrive(e);
      }}
    >
      <Body ref={s.bodyRef} measure role="none" focusable={false} onTrack={selectionMode === "multiple" ? sweep.onTrack : undefined} onPress={selectionMode === "multiple" ? undefined : (e: PressEvent) => {
        // The press that left the field, where the app kept the edit.
        if (!isEditing.current) {
          s.pressEmpty({ shift: e.shift, cmd: e.cmd, alt: e.alt });
        }
      }}>
        {hasEmptyContent ? (
          <EmptyContent holder={s.wrapRef}>{emptyContent}</EmptyContent>
        ) : items.length === 0 ? (
          <EmptyLayout role="none"><Empty testID={`${testID}-empty`}>{emptyText}</Empty></EmptyLayout>
        ) : (
          <CutNames isEnabled testID={testID}>
            <Scroller
              items={cells}
              keyField="key"
              rowHeight={lineHeight}
              itemWidth={WIDTHS[iconSize]}
              keptKey={s.state.cursor ?? undefined}
              listRef={s.listRef}
              initialScroll={shown !== undefined ? { row: shown } : undefined}
              onVisibleRange={onVisibleRange}
              onOfferStart={onOfferStart}
              onOfferEnd={onOfferEnd}
              testID={`${testID}-list`}
              reactRow={editedItem}
              row={(r) => drawItem(r as unknown as Cell, { ink: r.ink.is(...INKS), sel: r.sel.is(...SELS), hasNoPicture: r.picture.not(), presence: isAbsent ? r.presence.is(...PRESENCES) : "there", isDimmed: isAbsent ? r.presence.eq("there").not() : false })}
            />
          </CutNames>
        )}
        {drawnSweep ? <Marquee role="none" testID={`${testID}-sweep`} style={{ ml: drawnSweep[0], mt: drawnSweep[1], w: drawnSweep[2], h: drawnSweep[3] }} /> : undefined}
      </Body>
    </Frame>
  );
}
