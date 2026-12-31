// The table: a header of column titles over rows of cells, with single or multiple selection kept
// as AppKit's table view keeps it (selection.ts), and sorting reported to the app.
//
// Measured on macOS 27 in the test VM (NSTableView, inset style, and Finder's list view):
// rows of 24 pt at every row size in the inset style (17 in the plain style, 20 in Finder's list
// view); the header 28 pt, its titles 11 pt regular and in line with the cells' text, a 1 pt
// separator at each column's end 16 pt tall and centred, a hairline under it; the selection
// inset 10 pt from both sides of the table, as tall as the row, adjacent selected rows merged
// into one shape with its corners at the ends; the selection the accent while the table has the
// focus and a gray otherwise (white 17% in dark, black 11% in light; the same in an inactive
// window); no lines between rows; alternating rows off by default (a band of white 5% in dark,
// black 3.5% in light when on). A click on a header sorts by it ascending, a second click
// descending; the indicator is a chevron at the column's end, up for ascending.
// Ours: rows 20, 24 and 28 pt by control size with 12, 13 and 13 pt text (the control scale);
// cell text 8 pt inside the selection, as AppKit's; header titles 12 pt (the smallest of our
// ladder); the selection's look `accent` by default, as macOS draws it (owner, 2026-12-23), where a
// sidebar's is `fill`; alternating rows and the row height were put to the owner in compare entries.
//
// With no row chosen the keyboard stands on the first that can be: that row draws the ring, and Down,
// Return or Space choose it (selectable.ts, T2571).
//
// Its edges (owner, 2026-12-18, T126: "the table should go all the way to the top and not have
// margin"): a table fills its area with no outer margin. Its header runs edge to edge, the 10 pt
// that line the titles up with the cells' text being the first and last header cells' own
// padding, so a press on a corner header fills the corner; the rows keep the selection's 10 pt
// inset (measured, above). In a rounded area (the unified window's card) the area's clip rounds
// the header's corners; `framed` gives a table set in a page its own edge: a hairline, the
// surface, and the 10 pt corner clipping what it holds.
//
// Built on the template list: the row is written once and the core builds it for every record,
// so 10,000 rows scroll with no JavaScript work. A record changes only when its row's selection
// does; the columns are fixed for the table's life (the row is captured at the first render),
// except a resizable column's width.
//
// Resizable columns (owner, T191: "Columns should have an option to be resizable (parent app is
// responsible for storing values)"): a column with `isResizable` is dragged by the separator at
// its end, as AppKit's: a grab zone 7 pt wide centred on the separator, the column-resize cursor
// over it and through the drag, the columns after it moving with it and the others keeping their
// widths. The width is the app's: every change goes to `onColumnResize` and the table draws
// what `width` says, so it keeps nothing between runs. A flexible column takes what is left, as
// before, and a drag stops where every flexible column keeps its minimum: our table does not
// scroll sideways, so the columns never run past its edge. The rows follow without being
// rendered again: every cell of a resizable column binds its width to a shared value of the
// table's (`bind`), and the core lays the built rows out again in the frame that value changes,
// header and rows together.
//
// What drives that value is a Draggable that draws nothing (WidthMark; docs/drags.md): its place
// along the header is the column's width, and its handle is the separator's grab zone. So the
// columns are at the pointer in the frame of each move, before the app has answered. It is not the
// separator itself that is dragged: the separator stands where the layout puts it, after columns
// whose widths the table may not know (a flexible one), and the column that grows already moves it.
//
// Filled icons (owner, 2026-12-22, T484: "Let's try with filled icons in the full content list
// maybe?"; T521): a column with `isIconFilled` draws its icons as their filled twins, in the 16 pt
// box and the ink the outline takes, as `Icon` draws a filled glyph; a glyph with no twin keeps
// its outline. One choice for the column, a constant of the row's template. Its tone is chosen
// by row (`iconTone`; owner, the same round: "The folders should be a different colors than the
// files."): primary, secondary (the default) or the accent, from a fixed set, never a free color.
// On a selected row: on the accent (with the focus) the icon takes the selection's ink, as the
// text; on the tint the primary ink, as the text; on a gray fill (the fill look, the accent
// without the focus, any look in an inactive window) it keeps its own tone, as a gray selection
// changes no ink (test/row-icon-ink.mjs holds the three). The icon of a disabled row, and of an absent
// one, is dimmed with its text, whatever its tone (T1150, T772); a picture there fades. An absent row
// stays the paler one when it is selected (owner, 2026-12-28, T772: "We need to keep the lighter rows
// lighter even when focused.").
//
// Drawn icons (T2386): `icon` may be a drawing in colors (drawn-icons.ts: a folder) for some rows and a
// sign for others. A drawing takes no ink; on a selection in the accent it is its pale one, and the
// ordinary one everywhere else (drawnIconPicture.tsx). Its pixels are drawn once for all rows
// (useDrawnIcons.ts), and a record names them as it names a picture's.
//
// Every cell's text is in the primary ink (owner, 2026-12-22, T484, T523: "Let's have the table
// content text be white, not grey (change base component)."), which ends the lighter columns the
// owner asked for on 2026-12-18 (T191). The rows have an inset above the first and below the last
// (owner, the same round: "The table should have a little bit of y padding (change base
// component).", then "More y padding."): 8 pt, inside the scrolling content, so the rows still
// scroll under the header; it is the rows' padding, unbanded, and the scroll bar's track keeps its
// ends (written, as the inset would move them otherwise). The keyboard's move to the first or the
// last row shows the list's start or end, the inset with it, and End scrolls to the end with it.
//
// The rows in view (T642): `onRowsInView` gives the keys of the rows the list shows, for an app
// that does work only for those (Files asks for the thumbnails of the image files in view). The
// list's range of indexes comes from the core, which sends it only when it changes, at most once a
// frame; the table reads it through its rows' order, so a sort or other rows under the same range
// are reported too, and never reports the same keys twice in a row. The core works the range out
// from the rows' height alone, without the inset above them (ROW_INSET): a row of which the last
// 8 pt or less show at the top is before the range, so the table starts one row earlier.
//
// Pictures (T642): a column with `picture` shows a row's picture where its icon is, for the rows
// that have one (Files: an image file's thumbnail). The picture is fitted whole in the icon's 16 pt
// box at its own shape, centered where the icon was, so neither the row's height nor the text moves;
// it takes no ink, and keeps its colors on a selected row. It comes as decoded pixels
// (`decodedImage`), drawn by the frame that is given them: the icon stays until then, and there is
// no frame with neither. Both are parts of the row's template, one shown by the record's `p0`, so a
// picture that arrives sends its own row's record and no other. It has a small corner and a hairline,
// at its own shape (owner, 2026-12-23: "yes for the outlined look for images"): the core gives both to
// the fitted picture where the box is set by classes alone, so `Picture` takes no size of its own.
//
// Apps (T2337): a column with `app` draws, for the rows that name an app, that app's icon in the
// place of the row's sign, as `<AppIcon>` draws it (appIconPicture.tsx): the same tile, shadow and
// plate, so a full square is no square here either. A row's app may have no icon, or none read yet:
// it has the plate, as anywhere. A row that names no app keeps its own sign (a launch's clock). The
// files are read through the one store of app icons (useAppIcons.ts), and a record names its picture
// by its shape, so one that arrives sends its own rows' records and no other.
//
// Editing (T754; owner, 2026-12-23, on renaming in Files: "Could we do inline rename rather than a
// dialog?"): a column's cell becomes a text field while the app gives `edit`, one at a time
// (cellField.tsx). A template row cannot hold a field, so React draws that one row
// (`TemplateList`'s `reactRows`) with the function the template is made from, so the two cannot
// drift apart. The edit is a row's key and a column's id, never an index: a sort or a new row
// moves the field, and no other row takes it. The app has the last word on when it ends, so a
// refused name costs nothing: the field keeps its draft, its caret and the focus.
//
// Rows that open (T1661; owner, 2026-12-27: "take inspiration from the finder list view where an
// item can both be selected, and also expanded collapsed when clicking specifically on the
// chevron"): a table given `childRows` shows under an open row the rows it holds. Only the chevron
// opens or closes with the pointer; a press beside it selects, and a double press is the app's
// `onOpen`. The table lays the tree out flat, so selection, the arrows and type-select go over the
// rows shown. The app sorts each row's children as it sorts `rows`, so they stay under their
// parent. Keys as a Mac's outline: the arrow toward the end opens, toward the start closes, or
// goes to the parent. The indent and the chevron are in the first column only; while no row can
// open, neither takes any room.
//
// A menu for the rows (T1670): inside a ContextMenu whose entries are made for the rows, a secondary
// press on a row says which one, and the table which rows the menu is about (row-menu.ts). A press on
// an unselected row leaves the selection and outlines that row alone, in the ring's look, while the
// menu is open; no other ring is drawn meanwhile, and the selection keeps the ink it had. The press is
// heard by the row's frame as well as by the row: a disabled row is passed over by the renderer, and
// without it the press would be taken for one beside the rows. While a cell is edited a press on
// another row ends the edit, as the other button's does, and opens nothing.
//
// Groups (T1960; owner, 2026-12-27, on Files: "group by" like finder): a table given `group` draws a
// heading over each run of rows with the same group key. The rows come in group order, so the order
// of the groups is the app's and no sort inside them moves it. A heading is a line of the list, a
// row's height, and no row: the selection, the keys and type-select pass it, a press on it does
// nothing, and it scrolls with its rows.
import type { Icon as IconData } from "@rouge-kit/icons";
import { chevronDown, chevronLeft, chevronRight, chevronUp } from "@rouge-kit/icons";
import {
  axis, Image, native, step, TemplateList, when, within, type AdjustEvent, type DecodedImage, type DragEvent, type HostNode, type KeyDownEvent,
} from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { createRef, useCallback, useContext, useLayoutEffect, useMemo, useRef, useState, type ReactElement, type ReactNode, type RefObject } from "react";
import { iconShape } from "./app-icons.ts";
import { AppIconPicture } from "./appIconPicture.tsx";
import { CellField, EDITING_KEYS, type FieldEdit } from "./cellField.tsx";
import { CutTextTooltip } from "./cutTextTooltip.tsx";
import { EmptyContent } from "./emptyContent.tsx";
import { Draggable } from "./draggable.tsx";
import { isDrawnIcon, type DrawnIcon } from "./drawn-icons.ts";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import type { FocusRingPlacement } from "./focus.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { type ControlSize, DEFAULT_SIZE, labelStyle, useMetrics } from "./scale.ts";
import { KEYS_WITH_MENU, MENU_KEY, MENU_KEYS, noMenu, useRowMenu } from "./row-menu.ts";
import { Row } from "./row.tsx";
import { SectionHeadingContext } from "./section-heading.ts";
import { SectionHeading } from "./sectionHeading.tsx";
import { runPosition, SELECTABLE_KEYS, useSelectable } from "./selectable.ts";
import { rowInk, selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "./selection-look.ts";
import type { SelectionMode } from "./selection.ts";
import { useControlled } from "./useControlled.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";
import { useRowAppIcons } from "./useRowAppIcons.ts";
import { plural, t, useLocale, type Text } from "@rouge-kit/intl";
import { useEditedRow } from "./useEditedRow.ts";

//
// Types.
//

export interface TableColumn<T> {
  readonly id: string;
  readonly title: Text;
  /** The cell's text for a row. */
  readonly value: (row: T) => string;
  /** A fixed width in points. Without it the column shares the width left with the other
   *  flexible columns, in proportion to `flex` (1 by default). */
  readonly width?: number;
  readonly flex?: number;
  /** Numbers: aligned to the end, with digits of equal width. */
  readonly isNumeric?: boolean;
  /** Where a text too long for the column is cut: at its `end` (default), or in its `middle`, for
   *  a file's name, whose end tells two revisions apart. Not for numbers. */
  readonly cut?: "end" | "middle";
  /** A click on the header asks to sort by this column (`onSort`). */
  readonly isSortable?: boolean;
  /** An icon before the cell's text (the first column only: a file's or a folder's icon): a sign in one
   *  ink, or a drawing in colors (`drawnIcons.folder`), which takes no `iconTone` and has no filled
   *  twin. One column may have both. */
  readonly icon?: (row: T) => IconData | DrawnIcon;
  /** The column's icons are drawn as their filled twins, in the same place, size and ink as the
   *  outline; a glyph that has no filled twin keeps its outline. Default: the outline. */
  readonly isIconFilled?: boolean;
  /** The ink of a row's icon at rest: `secondary` (the default), `primary`, or `accent` (a
   *  folder beside documents). Selected: on the accent the selection's ink, on the tint the
   *  primary ink, on a gray fill (no focus, or the fill look) its own tone. Disabled: dimmed with
   *  the row's text. */
  readonly iconTone?: (row: T) => "primary" | "secondary" | "accent";
  /** A picture in the place of a row's icon, for a row that has one (the first column only, and
   *  beside `icon`, which every other row keeps). It is fitted whole in the icon's 16 pt box, so 32
   *  pixels a side are enough for any display. Read for every row when the table renders: look the
   *  picture up, make none here. To show one that has arrived, render the table again; the same
   *  object for the same picture keeps the row as it is, and another object replaces it. */
  readonly picture?: (row: T) => DecodedImage | undefined;
  /** The app a row belongs to, whose icon takes the place of the row's sign or picture (the first
   *  column only; `icon` is not needed beside it). Undefined for a row that names no app, which keeps
   *  its own. `{ icon: undefined }` is an app with no icon. `icon` is what `apps.names` gives. Read
   *  for every row when the table renders, as `picture` is. An app's icon is named here and never
   *  given as a `picture`: it has our shape, shadow and plate only this way. */
  readonly app?: (row: T) => { readonly icon: AppIconFile | undefined } | undefined;
  /** The separator at the column's end can be dragged to change its width (`onColumnResize`).
   *  Needs `width`, which the app then keeps: the table stores nothing. Not the last column,
   *  which has no separator at its end. */
  readonly isResizable?: boolean;
  /** The narrowest a drag makes the column. Default: its title and its sort mark fit. */
  readonly minWidth?: number;
  /** The widest a drag makes it. Default: as wide as the table leaves room for. */
  readonly maxWidth?: number;
}

export type SortDirection = "ascending" | "descending";

export interface TableSort {
  readonly column: string;
  readonly direction: SortDirection;
}

/** One cell being edited in its row, for as long as the app gives it (`TableProps.edit`). */
export interface TableEdit extends FieldEdit {
  /** The row's key and the column's id. The edit belongs to that row: it moves with it when the rows
   *  are sorted, and no other row ever takes it. A row that is not among `rows` has no field. */
  readonly row: string;
  readonly column: string;
}

const CELLS = ["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7"] as const;
// An icon's ink: its tone at rest and on the neutral selection, the accent's ink over its tone on
// a selection in the accent, primary over it on the tint (its tone again in an inactive window). A
// dimmed row's is its text's (`row`): a disabled one, and an absent one.
const GLYPH_INKS = [
  "row",
  "secondary", "primary", "accent",
  "contrast-secondary", "contrast-primary", "contrast-accent",
  "tint-secondary", "tint-primary", "tint-accent",
  "faded",
] as const;
type GlyphInk = (typeof GLYPH_INKS)[number];
// The ink of a row's cells: the row's own, or an absent row's, by what it lies on.
const CELL_INKS = ["row", "absent", "absent-accent"] as const;
type CellInk = (typeof CELL_INKS)[number];
const SELS = ["rest", "off", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab", "t1", "tt", "tm", "tb"] as const;
type Sel = (typeof SELS)[number];
// How far a row lies under others. Deeper than the last is drawn as the last.
const DEPTHS = ["d0", "d1", "d2", "d3", "d4"] as const;
type Depth = (typeof DEPTHS)[number];

/** The group a row is in. */
export interface TableGroup {
  /** What tells the groups apart, the same in every language. */
  readonly key: string;
  /** What the heading says. */
  readonly title: Text;
}

// A heading among the rows.
interface Heading {
  readonly key: string;
  readonly title: string;
  /** The group's key, for the heading's `testID`. */
  readonly group: string;
  /** How many rows are in the group, without those under them. */
  count: number;
}

// A heading's record key: no row's key holds this character.
const HEADING = "\u001f";

// The rows shown, in order: the app's, each open one followed by the rows it holds.
interface Tree<T> {
  readonly rows: readonly T[];
  readonly depths: readonly number[];
  readonly parentOf: ReadonlyMap<string, string>;
  /** The rows with a chevron. */
  readonly parents: ReadonlySet<string>;
}

// A row's record, as the template's row reads it. Its icon is `null` when it has none: a record's
// fields all go to the core, which reads a missing one as unset.
interface Rec {
  key: string;
  isSelected: boolean;
  sel: Sel;
  /** The cursor's row, when it draws the table's focus ring (not on a selection in the accent). */
  isCursor: boolean;
  band: "even" | "odd";
  /** The first column's icon, when it is a sign, and its ink: its tone, or the selection's. */
  g0: IconData | null;
  gi: GlyphInk;
  ink: CellInk;
  /** Its picture, which takes the icon's place. */
  p0: DecodedImage | null;
  /** The app's icon by how it is drawn, or its plate, for a row that names an app: left out of every
   *  other row. */
  square: DecodedImage | undefined;
  cut: DecodedImage | undefined;
  whole: DecodedImage | undefined;
  plate: true | undefined;
  /** The icon, when it is a drawing; and its pale one, on a selection in the accent. Left out of every
   *  other row. */
  d0: DecodedImage | undefined;
  a0: DecodedImage | undefined;
  /** The row opens nothing (`isOpenable`). Left out of a row that opens, which is most of them. */
  cannotOpen: true | undefined;
  // The next are only in the records of a table that was given `childRows`.
  /** Some row can open: every row keeps the chevron's place. */
  hasSlot?: boolean;
  isParent?: boolean;
  /** `null` for a row with nothing under it. */
  isExpanded?: boolean | null;
  depth?: Depth;
  /** The chevron, its name and its ink. */
  dg?: IconData;
  disclose?: string;
  di?: GlyphInk;
  /** The one row that the open menu is about, which is not selected. Left out of every other. */
  isOutlined: true | undefined;
  /** Only in a table given `group`: a row, not a heading, which is what a screen reader counts. A
   *  heading's record has this and its key, and React draws it. */
  isRow?: boolean;
  c0: string; c1: string; c2: string; c3: string; c4: string; c5: string; c6: string; c7: string;
}

// A row's record as it was last made, with what it was made of.
interface Cached<T> {
  readonly row: T;
  /** Its selection and its place among the others. */
  readonly sig: string;
  readonly drawn: DrawnIcon | undefined;
  /** Its app's picture: null for the plate, undefined for a row that names no app. */
  readonly app: DecodedImage | null | undefined;
  readonly rec: Rec;
}

// What a row draws: a record's own values (the row being edited, which React draws), or the
// template's placeholders for them (every other row).
interface RowValues {
  readonly record: Rec;
  readonly sel: Sel;
  readonly band: Rec["band"];
  readonly gi: GlyphInk;
  readonly ink: CellInk;
  readonly hasNoPicture: boolean;
  readonly isDimmed: boolean;
  /** Where the ordinary drawing shows: beside a pale one, in an inactive window only. */
  readonly drawnIn: "all" | "inactive";
  readonly isDisabled: boolean;
  readonly depth: Depth | undefined;
  readonly di: GlyphInk | undefined;
}

//
// Constants.
//

const MAX_COLUMNS = 8;
/** The box of a row's icon, in points: the Glyph's, the Picture's and the CellIcon's classes say the same. */
const ICON_SIZE = 16;
const ROW_HEIGHTS: Record<ControlSize, number> = { small: 20, regular: 24, large: 28 };
// The table's edge inset beside the first and last header cells (the rows' Outer padding).
const EDGE = 10;
// Around a title, what a column cannot do without: its start padding, the sort mark with its
// margin, the space at its end and the separator (8 + 4 + 16 + 3 + 1; a number's 8 + 16 + 4 + 7 + 1).
const TITLE_CHROME = { text: 32, numeric: 36 } as const;
// The rows' inset above the first and below the last, in points: the Scroller's `py-2`, which
// must say the same.
const ROW_INSET = 8;
// The room above a group's heading beyond a row's height, so that it belongs to the rows under it.
// The first heading has the rows' inset above it, and none of this.
const HEADING_ROOM = 8;
// The table's keys while a row can open.
const TREE_KEYS = [...SELECTABLE_KEYS, "ArrowLeft", "ArrowRight"];
// The same inside a menu for its rows.
const TREE_KEYS_WITH_MENU = [...TREE_KEYS, MENU_KEY];
function widthStyle(c: TableColumn<unknown>, extra = 0) {
  return c.width != null ? { w: c.width + extra, shrink: 0 } : { w: 0, grow: c.flex ?? 1, min_w: 0 };
}

function glyphInk(tone: "primary" | "secondary" | "accent", ink: RowInk): GlyphInk {
  return ink === "none" ? tone : `${ink === "contrast" ? "contrast" : "tint"}-${tone}`;
}

let tableCount = 0;

//
// Props.
//

export interface TableProps<T> {
  /** The table's accessible name. */
  readonly label: Text;
  readonly rows: readonly T[];
  /** A row's key: selection and events name rows by it. */
  readonly rowKey: (row: T) => string;
  /** Fixed for the table's life. */
  readonly columns: readonly TableColumn<T>[];
  /** The rows under a row, in the order to show them. `undefined`: the row cannot open and has no
   *  chevron. `[]`: it has one, and nothing to show yet (rows the app reads once it is open). Every
   *  row, at any depth, is asked, and has its own key among them all. Given at the first render or
   *  never. A disabled row's chevron is disabled with it: the row stays open or shut as the app
   *  has it. */
  readonly childRows?: (row: T) => readonly T[] | undefined;
  /** The group each row is in, asked of the rows in `rows` and not of those under them, which stay
   *  with their parent. `rows` come in group order: a heading goes where the key changes. Without
   *  it the table is one list, and an app may give it and take it away (a Group By choice). */
  readonly group?: (row: T) => TableGroup;
  /** The keys of the open rows (controlled). */
  readonly expanded?: readonly string[];
  readonly defaultExpanded?: readonly string[];
  /** Rows that cannot be selected. */
  readonly isDisabled?: (row: T) => boolean;
  /** Rows whose item is not there now, though the row is and answers as any other (an app that was
   *  removed and whose data was kept, a disk that is not plugged in): it is selected, opened and
   *  reached with the keyboard. Its text and icon are paler and its picture faded, at rest and
   *  selected. Say what it is in words too, in one of its cells: a paler
   *  row tells a screen reader nothing. A row that cannot be used is `isDisabled`, and paler still. */
  readonly isAbsent?: (row: T) => boolean;
  readonly selectionMode?: SelectionMode;
  /** The selected rows' keys (controlled). The arrows go on from the row last clicked or moved to
   *  while it is selected, else from the last one here. */
  readonly selected?: readonly string[];
  readonly defaultSelected?: readonly string[];
  /** The column and direction the rows are sorted by; the header shows it. The app sorts. */
  readonly sort?: TableSort;
  readonly size?: ControlSize;
  /** Overrides the size's row height (the canvas's comparison). */
  readonly rowHeight?: number;
  /** A faint band on every other row. */
  readonly isAlternating?: boolean;
  /** `accent` (default, every list's): the accent while the table has the focus, as macOS draws it,
   *  under the accent's ink (`accent-ink`, chosen by contrast), and a neutral fill without it.
   *  `fill`: the neutral fill, focused or not (the sidebar's default); `tint` (selection-look.ts).
   *  A SelectionLookContext above sets it for every table inside. */
  readonly look?: SelectionLook;
  /** Shown when there are no rows. */
  readonly emptyText?: Text;
  /** Shown in the place of `emptyText` when there are no rows, for a table that can say more than a
   *  text: what went wrong and a button that tries again, or that clears a search. It is centered
   *  under the header, which stays with its columns' widths. Tab goes from the table to its
   *  controls, and their keys are theirs: while it is shown the table claims none, so `onKeyDown`
   *  hears none. When a button in it has the focus and goes or is disabled (a second try begins,
   *  rows arrive), the table takes the focus, so that the arrows work at once. */
  readonly emptyContent?: ReactNode;
  /** Its own edge, for a table set in a page rather than filling its area: the surface inside a
   *  0.5 pt line-1 hairline with 10 pt corners, which clip the header's press. Off by default: the
   *  table fills its area edge to edge (a window's content card), the area's edge its own. */
  readonly isFramed?: boolean;
  /** When its rows fit, or it has none, a drag still stretches the table and springs it back
   *  (`bounce-always-y` on its rows, or on the empty state's area). Off by default: a table with nothing to scroll does not move, and a bouncing one
   *  takes a trackpad scroll its page could use (T523, measured: a short table set in a 500 pt
   *  page, two fingers over it toward the end; with this on the table stretched 21 pt and the page
   *  did not move, without it the page scrolled 120 pt; a mouse wheel scrolls the page either
   *  way). */
  readonly shouldBounce?: boolean;
  /** The table takes the keyboard focus as it appears, as a field's `shouldAutoFocus` does: in
   *  the window's first frame or mounted later, the first element that asks, only when nothing in
   *  the window has the focus, never inside an `ignoresAutoFocus` container (a canvas entry). The
   *  panel a window starts in (docs/commands.md, "Focus scopes"). */
  readonly shouldAutoFocus?: boolean;

  /** One cell edited in its row (a file's name), for as long as this is given. Until it is given no
   *  more, the table takes no key and a press on a row selects nothing; then the table has the focus
   *  again, if the field had it. */
  readonly edit?: TableEdit;
  /** Keep this row in view: the table is built showing it (its first frame is already there),
   *  and is moved to it, in the same frame, whenever the value changes (a row the app just added
   *  or came back to). Centred unless it is already in view. */
  readonly reveal?: string;
  /** What the table shows, by a value the app chooses (a folder's id): when it changes, the
   *  table shows its start, or the `reveal` row, in the frame that draws the new rows, as a new
   *  table would, without being built again. */
  readonly contentKey?: string | number;
  /** Where the keyboard's focus ring goes: on the cursor's row (default) or around the table. */
  readonly focusRing?: FocusRingPlacement;
  /** Previews only: `focus` draws the table as keyboard-focused. */
  readonly forceState?: readonly ForcedState[];
  readonly className?: string;
  readonly testID?: string;
  readonly onSelectionChange?: (keys: string[]) => void;
  /** A chevron or an arrow key opened or closed rows. Where that hides a selected row, the row
   *  that closed takes its place in the selection (`onSelectionChange`, first). */
  readonly onExpandedChange?: (keys: string[]) => void;
  /** A header was clicked: sort by `column` in `direction` (ascending first, then toggling). */
  readonly onSort?: (sort: TableSort) => void;
  /** A resizable column's width changed, by a drag on its separator or by assistive technology:
   *  on every move, in whole points. The app stores it and gives it back as the column's
   *  `width`; a width it does not give back is not drawn. */
  readonly onColumnResize?: (column: string, width: number) => void;
  /** Rows that `onOpen` can do something with; every row, when left out. A double press on another row
   *  only selects it, and assistive technology is not offered the action Open there. */
  readonly isOpenable?: (row: T) => boolean;
  /** The selected rows were opened: a double press on a row (AppKit's double action), or a row's
   *  action Open, which assistive technology is offered when this is given as the table appears.
   *  Neither opens while a cell is edited, and `isOpenable` says which rows have it. Return is the
   *  window's (its default button, or a command), as is a key with the shortcut modifier. */
  readonly onOpen?: (keys: string[]) => void;
  /** A key the table takes while it has the focus, before the table acts on it; return true to
   *  say the app used it. A key with the shortcut modifier does not come here, but for Select All:
   *  it goes to the window's commands. */
  readonly onKeyDown?: (e: KeyDownEvent) => boolean | void;
  /** The rows in view changed: their keys, in the order shown, for an app that does work only
   *  for them (a thumbnail). Every row at least partly in view is there, and at most two more
   *  just outside it; `[]` when the table has no rows. Called when the keys change (the table opens,
   *  scrolls, changes height, is sorted, is given other rows), as often as every frame while it
   *  scrolls, and never twice in a row with the same keys: keep only the last call's keys
   *  waiting, and drop the work for the others. */
  readonly onRowsInView?: (keys: readonly string[]) => void;
}

//
// Style.
//

// The focus ring (keyboard only): on the cursor's row by default (focus.ts, ROW_FOCUS_RING), the
// list marked `group` for it; or inside the list's edge (`focusRing="list"`).
const Rows = tiwi.view`
  flex
  flex-col
  min-h-0
  grow
  rounded-lg
  corner-continuous

  ${{
    ring: {
      row: "group",
      list: `
        focus-visible:ring-2
        ring-focus-ring
        ring-inset
      `,
      quiet: `
        group
        outline-none
      `,
    },
    framed: `
      bg-surface-1
      border-hairline
      border-line-1
      overflow-hidden
    `,
  }}
`;

// Edge to edge: no padding of its own. The titles keep in line with the cells' text (the rows'
// 10 pt inset and the cell's 8): the first cell starts its title 18 in, the last ends 10 further
// in, so a press on either fills its corner of the table.
const Header = tiwi.view`
  flex
  flex-row
  shrink-0
  w-full
  h-7
  border-b
  border-line-1
`;

// A sortable header is pressable and fills while pressed; one that does not sort takes no press
// and shows none. Marked `group` so the separators beside it follow its press (below).
const HeaderCell = tiwi.view`
  group
  flex
  flex-row
  items-center
  h-full
  min-w-0
  text-secondary
  active:bg-fill-2

  ${{
    start: {
      first: "ps-[18px]",
      other: "ps-2",
    },
    end: "pe-2.5",
  }}
`;

// Header titles: 12 pt on a 15 pt line, centred in the 27 pt above the hairline and lowered
// as the small controls' 12 pt labels are, half a point (Inter sits 0.37 pt high there; the small
// size's `labelStyle`, which also keeps it on its pixel under macOS's line heights). The title
// takes its own width (measured for a column's minimum), the gap the rest.
const HeaderTitle = tiwi.text`
  shrink
  min-w-0
  truncate-fade
  text-[12px]
  leading-[15px]
`;

const HeaderGap = tiwi.view`
  grow
`;

// The grab zone of a resizable column's separator: 7 pt centred on its 1 pt line (it sits just
// before the next header cell; drawn above it, as that cell's child, so the cell does not take
// its half).
const ResizeHandle = tiwi.view`
  absolute
  top-0
  bottom-0
  -start-1
  w-[7px]
  cursor-col-resize
`;

// What a drag of a resizable column's separator moves: its place is the column's width. A point in
// size, since what has none is not drawn, and has no place.
const WidthMark = tiwi(Draggable)`
  size-px
`;

// The sort indicator's place: a chevron, up for ascending (measured), kept when unsorted so the
// title does not move; on the title's side away from the gap.
const Indicator = tiwi.view`
  w-4
  h-4
  shrink-0
  items-center
  justify-center

  ${{
    side: {
      before: "me-1",
      after: "ms-1",
    },
  }}
`;

const Glyph = tiwi.icon`
  w-4
  h-4
  shrink-0
`;

// A number's title ends where the numbers do, 8 pt before the column's end; a text column's
// indicator ink about 6 pt before it (measured).
const HeaderEnd = tiwi.view`
  shrink-0

  ${{
    kind: {
      text: "w-[3px]",
      numeric: "w-[7px]",
    },
  }}
`;

// A row's picture in the icon's place. The box is the largest it may be: the core gives it each
// picture's own shape (docs/lists.md), which the corner and the hairline follow.
const Picture = tiwi(Image)`
  w-4
  h-4
  shrink-0
  rounded-[3px]
  border-hairline
  border-line-2

  ${{
    dimmed: "opacity-50",
  }}
`;

// The last header cell's 1 pt, where the others give theirs to the separator after them.
const HeaderEdge = tiwi.view`
  w-px
  shrink-0
`;

// The column's end: 1 pt, 16 pt tall, centred (measured). Between two header cells, not inside
// either, so that it hides while the header on either side of it is pressed (`adjacent-active:`,
// as the separators of joined buttons do, group_press.rs): AppKit draws a pressed header's fill
// with no line at its edges (owner, T191: "Pressed header should hide separators"). Hidden by
// ink, its column kept, so nothing moves; it shows the header's ground meanwhile.
const Separator = tiwi.view`
  w-px
  h-4
  shrink-0
  self-center
  bg-line-1
  adjacent-active:bg-transparent
`;

const Body = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  w-full
`;

const Empty = tiwi.text`
  text-secondary
`;

// Around the rows, whose scroll view fills the room.
const CutNames = tiwi(CutTextTooltip)`
  grow
  min-h-0
  w-full
`;

// The rows' inset (ROW_INSET), a content inset: the rows scroll through it, under the header.
const Scroller = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
  py-2

  ${{
    bounce: "bounce-always-y",
  }}
`;

const RowFrame = tiwi.view`
  w-full
`;

// A group's heading: the sidebar's, across the columns, its text low in a row's height and in line
// with the cells' text (the rows' 10 pt inset and the cell's 8).
const GroupHeading = tiwi.view`
  flex
  flex-row
  items-end
  w-full
  h-full
  px-2.5
  pb-1

  ${{
    // For the comparison only (T2555).
    look: {
      today: "",
      small: "",
      mac: "",
      caps: "",
      room: "pb-0",
    },
  }}
`;

const GroupWords = tiwi(Row)`
  grow
  px-2
`;

// The selection is inset 10 pt from each edge (measured).
const Outer = tiwi.view`
  flex
  flex-row
  px-2.5
  w-full
  h-full
`;

const Band = tiwi.view`
  flex
  flex-row
  grow
  h-full
  rounded-md
  corner-continuous

  ${{
    band: {
      even: "",
      odd: "bg-fill-1",
    },
  }}
`;

// The selection: one shape over a run of selected rows, its corners at the run's ends.
const Line = tiwi.view`
  flex
  flex-row
  items-center
  grow
  min-w-0
  h-full
  corner-continuous
  text-primary

  ${{
    sel: {
      rest: "",
      off: "opacity-disabled",
      f1: `
        rounded-md
        bg-fill-3
        inactive:bg-fill-2
      `,
      ft: `
        rounded-t-md
        bg-fill-3
        inactive:bg-fill-2
      `,
      fm: `
        bg-fill-3
        inactive:bg-fill-2
      `,
      fb: `
        rounded-b-md
        bg-fill-3
        inactive:bg-fill-2
      `,
      a1: `
        rounded-md
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      at: `
        rounded-t-md
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      am: `
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      ab: `
        rounded-b-md
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      t1: `
        rounded-md
        bg-accent-tint
        inactive:bg-fill-2
      `,
      tt: `
        rounded-t-md
        bg-accent-tint
        inactive:bg-fill-2
      `,
      tm: `
        bg-accent-tint
        inactive:bg-fill-2
      `,
      tb: `
        rounded-b-md
        bg-accent-tint
        inactive:bg-fill-2
      `,
    },
  }}
`;

// The cursor's ring, over the row in the row's shape (a template row's style depends on one field
// only, so it is its own element): drawn while the list has focus from the keyboard.
const Cursor = tiwi.view`
  absolute
  inset-0
  rounded-md
  corner-continuous

  ${{
    cur: `
      group-focus-visible:ring-2
      ring-focus-ring
      ring-inset
    `,
  }}
`;

// The same ring, on the row that the open menu is about, however it was opened (focus.ts, ROW_MENU_RING).
const Outline = tiwi.view`
  absolute
  inset-0
  rounded-md
  corner-continuous
  ring-2
  ring-focus-ring
  ring-inset
`;

const Cell = tiwi.view`
  flex
  flex-row
  items-center
  h-full
  min-w-0
  px-2

  ${{
    ink: {
      row: "",
      absent: "text-secondary",
      "absent-accent": `
        text-accent-ink/70
        inactive:text-secondary
      `,
    },
  }}
`;

// The icon's 16 pt box before the first cell's text. It begins where a cell's text does, and so
// under the start of its heading, and not centered in 22 pt as the list's and the sidebar's, which
// have no heading (owner, T1133: "in the Name column, it doesn't really look aligned with the
// icons"; T1671). A picture is fitted in the same box.
const CellIcon = tiwi.view`
  w-4
  h-full
  shrink-0
  items-center
  justify-center
  me-2

  ${{
    ink: {
      row: "",
      secondary: "text-secondary",
      primary: "text-primary",
      accent: "text-accent",
      "contrast-secondary": `
        text-accent-ink
        inactive:text-secondary
      `,
      "contrast-primary": `
        text-accent-ink
        inactive:text-primary
      `,
      "contrast-accent": `
        text-accent-ink
        inactive:text-accent
      `,
      "tint-secondary": `
        text-primary
        inactive:text-secondary
      `,
      "tint-primary": "text-primary",
      "tint-accent": `
        text-primary
        inactive:text-accent
      `,
      // A drawn icon (its own colors, no ink) of a row that stands back, on the accent too.
      faded: "opacity-50",
    },
  }}
`;

// Under how many rows this one lies, a step each.
const Indent = tiwi.view`
  h-full
  shrink-0

  ${{
    depth: {
      d0: "w-0",
      d1: "w-4",
      d2: "w-8",
      d3: "w-12",
      d4: "w-16",
    },
  }}
`;

// The chevron's place, before the icon, 20 pt wide and the row's height, all of it the button. It
// starts 4 pt into the cell's padding, and a row with nothing under it keeps it empty.
const ChevronSlot = tiwi(CellIcon)`
  w-5
  -ms-1
  me-0
`;

const Disclosure = tiwi.view`
  w-full
  h-full
  items-center
  justify-center
`;

// The sidebar's chevron.
const Chevron = tiwi.icon`
  w-3
  h-3
  shrink-0
`;

const CellText = tiwi.text`
  grow
  min-w-0
  truncate-fade
`;

const CellTextWithEnds = tiwi(CellText)`
  truncate-middle
`;

const CellNumber = tiwi.text`
  grow
  min-w-0
  truncate
  text-end
  tabular-nums
`;

//
// Component.
//

export function Table<T>(props: TableProps<T>) {
  const {
    label, rows: topRows, rowKey, columns, childRows, group, expanded, defaultExpanded, onExpandedChange, isDisabled, isAbsent, isOpenable, selectionMode = "multiple", selected, defaultSelected, sort,
    size = DEFAULT_SIZE, rowHeight: rowHeightGiven, isAlternating = false, look: ownLook = "accent", emptyText = t`No Items`, emptyContent,
    isFramed = false, shouldBounce = false, shouldAutoFocus, edit, reveal, contentKey, focusRing = "row", forceState, className, testID = "table",
    onSelectionChange, onSort, onColumnResize, onOpen, onKeyDown, onRowsInView,
  } = props;
  const forced = useForced(forceState);
  const m = useMetrics(size);
  const headerLower = labelStyle(useMetrics("small"));
  const rowHeight = rowHeightGiven ?? ROW_HEIGHTS[size];
  const cols = useMemo(() => columns.slice(0, MAX_COLUMNS) as readonly TableColumn<unknown>[], [columns]);
  const [openKeys, setOpenKeys] = useControlled<readonly string[]>(expanded, defaultExpanded ?? [], (keys) => onExpandedChange?.([...keys]));
  const open = useMemo(() => new Set(openKeys), [openKeys]);
  const tree = useMemo<Tree<T> | undefined>(() => {
    if (!childRows) {
      return undefined;
    }
    const shown: T[] = [], depths: number[] = [];
    const parentOf = new Map<string, string>(), parents = new Set<string>();
    const walk = (list: readonly T[], depth: number, parent: string | undefined) => {
      for (const row of list) {
        const key = rowKey(row), under = childRows(row);
        shown.push(row);
        depths.push(depth);
        if (parent !== undefined) {
          parentOf.set(key, parent);
        }
        if (under) {
          parents.add(key);
          if (open.has(key)) {
            walk(under, depth + 1, key);
          }
        }
      }
    };
    walk(topRows, 0, undefined);
    return { rows: shown, depths, parentOf, parents };
  }, [topRows, rowKey, childRows, open]);
  const rows = tree?.rows ?? topRows;
  const canAnyOpen = !!tree && tree.parents.size > 0;
  const headingLook = useContext(SectionHeadingContext);
  const { direction } = useLocale();
  const chevronShut = direction === "rtl" ? chevronLeft : chevronRight;
  const order = useMemo(() => rows.map(rowKey), [rows, rowKey]);
  const headingHeight = rowHeight + HEADING_ROOM;
  // The list's lines when the rows are grouped: a row's index, or the heading that stands there.
  const grouping = useMemo(() => {
    if (!group) {
      return undefined;
    }
    const lines: (number | Heading)[] = [], apart = new Set<number>();
    const seen = new Map<string, number>();
    let heading: Heading | undefined, last: string | undefined;
    rows.forEach((row, i) => {
      if (!tree?.depths[i]) {
        const { key, title } = group(row);
        if (key !== last) {
          const times = seen.get(key) ?? 0;
          seen.set(key, times + 1);
          heading = { key: `${HEADING}${key}${HEADING}${times}`, title: String(title), group: key, count: 0 };
          lines.push(heading);
          apart.add(i);
          last = key;
        }
        heading!.count++;
      }
      lines.push(i);
    });
    const twice = [...seen].find(([, times]) => times > 1)?.[0];
    return { lines, apart, twice };
  }, [rows, tree, group]);
  const saidTwice = useRef(false);
  useLayoutEffect(() => {
    if (process.env.NODE_ENV !== "production" && grouping?.twice !== undefined && !saidTwice.current) {
      saidTwice.current = true;
      console.warn(`Table: the rows of group "${grouping.twice}" are not together, so it has more than one heading. Give \`rows\` in group order.`);
    }
  }, [grouping?.twice]);
  // Each line's row key, `undefined` for a heading: what the list's indexes count.
  const lineKeys = useMemo(() => (grouping ? grouping.lines.map((l) => (typeof l === "number" ? order[l] : undefined)) : order), [grouping, order]);
  const disabled = useMemo(() => new Set(isDisabled ? rows.filter(isDisabled).map(rowKey) : []), [rows, rowKey, isDisabled]);
  const absent = useMemo(() => new Set(isAbsent ? rows.filter(isAbsent).map(rowKey) : []), [rows, rowKey, isAbsent]);
  const shut = useMemo(() => new Set(isOpenable ? rows.filter((r) => !isOpenable(r)).map(rowKey) : []), [rows, rowKey, isOpenable]);
  const byKey = useMemo(() => new Map(rows.map((r) => [rowKey(r), r])), [rows, rowKey]);
  const first = cols[0];
  const s = useSelectable({
    order, disabled, rowHeight, height: lineKeys.length * rowHeight + Math.max(0, lineKeys.length - order.length - 1) * (headingHeight - rowHeight), inset: ROW_INSET, mode: selectionMode, selected, defaultSelected, onSelectionChange, hasFirstSpot: focusRing === "row",
    text: (k) => (first && byKey.has(k) ? first.value(byKey.get(k)) : ""),
  });
  const isPreview = useFocusPreview();
  // An edit of a row and a column that are here. The table looks as focused from the frame that opens
  // it, before the field has the focus.
  const editIndex = useMemo(() => (edit ? order.indexOf(edit.row) : -1), [order, edit?.row]);
  const editLine = editIndex >= 0 ? lineKeys.indexOf(edit!.row) : -1;
  const editing = editIndex >= 0 && cols.some((c) => c.id === edit!.column) ? edit : undefined;
  const isEditing = useRef(false);
  isEditing.current = !!editing;
  const menu = useRowMenu({
    order, disabled, selected: s.state.selected, cursor: s.state.cursor,
    elementOf: (row) => `${testID}-${row}`,
    isFocused: s.focused,
    holder: s.wrapRef,
    isEditing,
    keep: s.keep,
    blankPlace: () => {
      const r = s.bodyRef.current ? native.rect(s.bodyRef.current) : undefined;
      return r ? [r[0] + EDGE, r[1] + ROW_INSET] : undefined;
    },
  });
  const isFocused = (menu ? menu.isFocused : s.focused) || !!editing || !!forced.forceState?.includes("focus") || isPreview;
  const look = useSelectionLook(ownLook, "list");
  const family = selectionFamily(look, isFocused);
  const iconOf = cols[0]?.icon;
  const toneOf = cols[0]?.iconTone;
  // The same for every row: a constant of the template's icon, not a field of the records.
  const isIconFilled = !!cols[0]?.isIconFilled;
  const pictureOf = cols[0]?.picture;
  const drawnOf = useDrawnIcons(ICON_SIZE);
  // Read at each render, as `picture` promises: an app may keep its columns and look the pictures up
  // in a map it changes. The same ones again are the same list, which prepares no row.
  const read = pictureOf && rows.map((row) => pictureOf(row as never));
  const kept = useRef(read);
  if (read?.length !== kept.current?.length || read?.some((p, i) => p !== kept.current?.[i])) {
    kept.current = read;
  }
  const pictures = kept.current;
  const appIconsShown = useRowAppIcons(rows, cols[0]?.app);

  // The template's handlers are captured once: they reach the current props through this.
  const activate = useRef((_: string) => {});
  activate.current = (key) => {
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
    if (canAnyOpen && (e.key === "ArrowLeft" || e.key === "ArrowRight") && !(e.shift || e.cmd || e.alt || e.ctrl)) {
      arrow(e.key === (direction === "rtl" ? "ArrowLeft" : "ArrowRight"));
      return;
    }
    s.onKey(e);
  };
  // The outermost of `closing` that `key` lies under.
  const closedOver = (key: string, closing: ReadonlySet<string>) => {
    let found: string | undefined;
    for (let up = tree?.parentOf.get(key); up !== undefined; up = tree?.parentOf.get(up)) {
      if (closing.has(up)) {
        found = up;
      }
    }
    return found;
  };
  const setOpen = (keys: readonly string[], isOpening: boolean) => {
    const changed = new Set(keys);
    if (!isOpening) {
      // A row about to be hidden hands its selection and the cursor to the row that closes over it.
      const { selected: was, anchor, cursor } = s.state;
      const heir = (k: string) => closedOver(k, changed);
      const moved = (k: string | null) => (k === null ? null : heir(k) ?? k);
      if ([...was, cursor].some((k) => k !== null && heir(k) !== undefined)) {
        const next = new Set([...was].map((k) => heir(k) ?? k).filter((k) => !disabled.has(k)));
        s.commit({ selected: next, anchor: moved(anchor), cursor: moved(cursor) });
        s.keep(moved(cursor));
      }
    }
    setOpenKeys(isOpening ? [...openKeys, ...keys.filter((k) => !open.has(k))] : openKeys.filter((k) => !changed.has(k)));
  };
  // The arrow toward the end opens the selected rows, toward the start closes them; with none to
  // close, it goes to the parent of the cursor's row.
  const arrow = (isOpening: boolean) => {
    const { selected: chosen, cursor } = s.state;
    const at = cursor ?? [...chosen].pop();
    const from = chosen.size > 0 ? [...chosen] : at !== undefined ? [at] : [];
    const changing = from.filter((k) => tree!.parents.has(k) && open.has(k) !== isOpening);
    if (changing.length > 0) {
      setOpen(changing, isOpening);
      return;
    }
    const parent = isOpening || at === undefined ? undefined : tree!.parentOf.get(at);
    if (parent !== undefined && !disabled.has(parent)) {
      s.commit({ selected: new Set([parent]), anchor: parent, cursor: parent });
      s.keep(parent);
    }
  };
  // The template's chevrons reach the current rows through this.
  const disclose = useRef((_: string) => {});
  disclose.current = (key) => {
    // The press that left the field, where the app kept the edit.
    if (!isEditing.current) {
      setOpen([key], !open.has(key));
    }
  };
  const hasEmptyContent = rows.length === 0 && emptyContent != null && emptyContent !== false;

  // The row to show: given to the list when it is built (`initialScroll`, before its first frame),
  // and sent with the commit that changes it afterwards (a layout effect's op travels in the same
  // batch), so no frame shows the list elsewhere first.
  const shown = reveal !== undefined && order.includes(reveal) ? reveal : undefined;
  const sent = useRef<{ list: unknown; row: string | undefined; content: unknown }>({ list: undefined, row: shown, content: contentKey });
  // The rows in view (`onRowsInView`): the list's range of indexes, read through the rows' order
  // as it is now, so that a sort or other rows under the same range are reported too.
  const inView = useRef(onRowsInView);
  inView.current = onRowsInView;
  const range = useRef<readonly [number, number] | undefined>(undefined);
  const reported = useRef<readonly string[] | undefined>(undefined);
  const linesNow = useRef(lineKeys);
  linesNow.current = lineKeys;
  const reportInView = useCallback(() => {
    const o = linesNow.current, r = range.current;
    // Rows whose range the list has not given yet are reported when it does.
    if (!inView.current || (o.length > 0 && !r)) {
      return;
    }
    // One row earlier than the range, which leaves out the inset above the rows.
    const keys = r ? o.slice(Math.max(0, r[0] - 1), r[1]).filter((k) => k !== undefined) : [];
    const was = reported.current;
    if (was && was.length === keys.length && was.every((k, i) => k === keys[i])) {
      return;
    }
    reported.current = keys;
    inView.current(keys);
  }, []);
  const { isAway: isEditAway, onRange: onEditRange, show: showEdit, leave: leaveEdit, onFocus: onEditFocus } = useEditedRow(s.listRef, editing?.row, editLine, editing && `${editing.row} ${editing.column}`);
  const onVisibleRange = useCallback((first: number, last: number) => {
    range.current = [first, last];
    reportInView();
    onEditRange(first, last);
  }, [reportInView]);
  useLayoutEffect(() => {
    const list = s.listRef.current;
    const was = sent.current;
    sent.current = { list, row: shown, content: contentKey };
    if (!list || was.list !== list) {
      return;
    }
    if (was.content !== contentKey) {
      native.show(list, shown !== undefined ? { row: shown } : "start");
      // Where the list goes, as far as is known before it is laid out there: as many rows as it
      // showed, from its start or around the row. The list's own range follows and corrects it
      // (it sends none when its indexes do not change, at the start again).
      const r = range.current;
      if (r) {
        const n = r[1] - r[0];
        const at = shown !== undefined ? Math.max(0, lineKeys.indexOf(shown) - Math.floor(n / 2)) : 0;
        range.current = [at, at + n];
      }
    } else if (shown !== undefined && shown !== was.row) {
      native.show(list, { row: shown });
    }
  }, [shown, contentKey, rows.length === 0]);
  // A table with no rows has no list: the next one's range is its own.
  useLayoutEffect(() => {
    if (order.length === 0) {
      range.current = undefined;
    }
    reportInView();
  }, [lineKeys, reportInView, !onRowsInView]);

  // A record keeps its identity while what it holds is unchanged, so a change of selection, a picture
  // that arrives, or rows made anew by the app at each render send only the records that changed. It
  // is not even made again while its row, its picture, its drawing and its selection are the same.
  const cache = useRef(new Map<string, Cached<T>>());
  const headings = useRef(new Map<string, Rec>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, Cached<T>>();
    const out = rows.map((row, i) => {
      const key = order[i]!;
      const isOn = s.state.selected.has(key);
      const sel: Sel = disabled.has(key) ? "off" : !isOn ? "rest" : (`${family}${{ one: "1", top: "t", mid: "m", bot: "b" }[runPosition(order, s.state.selected, i, grouping?.apart)]}` as Sel);
      const band = isAlternating && i % 2 === 1 ? "odd" : "even";
      // The cursor's row draws the ring, unless its selection already shows the focus. While a menu is
      // open there is no ring but the one on the row it is about.
      const isCursor = s.spot === key && !(isOn && selectionShowsFocus(look)) && !menu?.isOpen;
      const isOutlined = menu?.outlined === key || undefined;
      const cannotOpen = shut.has(key) || undefined;
      const depth = tree?.depths[i] ?? 0, isParent = !!tree?.parents.has(key), isExpanded = isParent ? open.has(key) : null;
      const cellInk: CellInk = sel === "off" || !absent.has(key) ? "row" : isOn && family === "a" ? "absent-accent" : "absent";
      const sig = `${grouping ? "g" : ""}${sel}${band}${isCursor ? "c" : ""}${cannotOpen ? "n" : ""}${isOutlined ? "o" : ""}${cellInk}${tree ? `${canAnyOpen}${depth}${isExpanded}` : ""}`;
      const app = appIconsShown?.[i];
      const picture = app === undefined ? pictures?.[i] ?? null : null;
      const drawings = (icon: DrawnIcon | undefined) => [icon && drawnOf(icon, false), icon && isOn && family === "a" ? drawnOf(icon, true) : undefined] as const;
      const old = cache.current.get(key);
      if (old && old.row === row && old.sig === sig && old.app === app && old.rec.p0 === picture) {
        const [d0, a0] = drawings(old.drawn);
        if (old.rec.d0 === d0 && old.rec.a0 === a0) {
          next.set(key, old);
          return old.rec;
        }
      }
      const icon = app === undefined ? iconOf?.(row as never) : undefined;
      const shape = app ? iconShape(app) : undefined;
      const drawn = icon && isDrawnIcon(icon) ? icon : undefined;
      const [d0, a0] = drawings(drawn);
      const c = cols.map((col) => col.value(row));
      const ink = isOn ? rowInk(family) : "none";
      const name = c[0] ?? "";
      const made: Rec = {
        key, isSelected: isOn, sel, isCursor, band, g0: icon && !isDrawnIcon(icon) ? icon : null, ink: cellInk, gi: sel === "off" || cellInk !== "row" ? (drawn ? "faded" : "row") : glyphInk(toneOf ? toneOf(row as never) : "secondary", ink),
        p0: picture, d0, a0, cannotOpen, isOutlined,
        square: shape === "square" ? app! : undefined, cut: shape === "tile" ? app! : undefined,
        whole: shape === "other" ? app! : undefined, plate: app === null ? true : undefined,
        ...(grouping && { isRow: true }),
        ...(tree && {
          hasSlot: canAnyOpen, isParent, isExpanded, depth: DEPTHS[Math.min(depth, DEPTHS.length - 1)]!,
          dg: isExpanded ? chevronDown : chevronShut, di: sel === "off" || cellInk !== "row" ? "row" : glyphInk("secondary", ink),
          disclose: isExpanded ? t.string`Collapse ${name}` : t.string`Expand ${name}`,
        }),
        c0: c[0] ?? "", c1: c[1] ?? "", c2: c[2] ?? "", c3: c[3] ?? "", c4: c[4] ?? "", c5: c[5] ?? "", c6: c[6] ?? "", c7: c[7] ?? "",
      };
      const rec = old && (Object.keys(made) as (keyof Rec)[]).every((k) => Object.is(old.rec[k], made[k])) ? old.rec : made;
      next.set(key, { row, sig, drawn, app, rec });
      return rec;
    });
    cache.current = next;
    if (!grouping) {
      return out;
    }
    return grouping.lines.map((line) => {
      if (typeof line === "number") {
        return out[line]!;
      }
      const rec = headings.current.get(line.key) ?? ({ key: line.key, isRow: false } as Rec);
      headings.current.set(line.key, rec);
      return rec;
    });
  }, [rows, order, grouping, s.state.selected, s.spot, menu?.isOpen, menu?.outlined, disabled, absent, shut, family, look, isAlternating, cols, pictures, appIconsShown, drawnOf, tree, open, chevronShut]);

  // Resizable columns: the widths the template and the header cells were built with, and the
  // shared values (one per column, named for this table) that move them from there.
  const resizeName = useRef(`table-${++tableCount}`).current;
  const built = useRef<Map<string, number> | undefined>(undefined);
  built.current ??= new Map(cols.filter((c) => c.isResizable && c.width != null).map((c) => [c.id, c.width!]));
  const widthBind = (c: TableColumn<unknown>, extra: number) => {
    const b = built.current!.get(c.id);
    return b == null ? undefined : [{ p: "w" as const, src: `${resizeName}:${c.id}`, i: [0, 1] as [number, number], o: [b + extra, b + extra + 1] as [number, number], extend: true }];
  };
  const grips = useRef(new Map<string, RefObject<HostNode | null>>());
  // The grab zone of a column's separator, which only a column with another after it has.
  const gripOf = (c: TableColumn<unknown>) => {
    const grip = grips.current.get(c.id) ?? createRef<HostNode>();
    grips.current.set(c.id, grip);
    return grip;
  };
  const titles = useRef(new Map<string, HostNode>());
  // A column's narrowest: its own, or its title (as drawn, untruncated) with its chrome.
  const minWidthOf = (c: TableColumn<unknown>) => {
    if (c.minWidth != null) {
      return c.minWidth;
    }
    const title = titles.current.get(c.id);
    const r = title ? native.rect(title) : undefined;
    return Math.ceil((r?.[2] ?? 0) + (c.isNumeric ? TITLE_CHROME.numeric : TITLE_CHROME.text));
  };
  // A column's widest: its own, and what the table leaves once every other column has its width
  // and every flexible one its minimum.
  const maxWidthOf = (c: TableColumn<unknown>) => {
    const body = s.bodyRef.current ? native.rect(s.bodyRef.current) : undefined;
    const others = cols.filter((o) => o !== c).reduce((sum, o) => sum + (o.width ?? minWidthOf(o)), 0);
    const room = body ? body[2] - 2 * EDGE - others : Infinity;
    return Math.min(c.maxWidth ?? Infinity, room);
  };
  // The column being dragged, its width at the press and its limits, measured then.
  const [resizing, setResizing] = useState<{ column: string; start: number; min: number; max: number } | undefined>(undefined);
  // Between what a column's width may go, as known from the last frame drawn (the table's own
  // width, the titles'). A width already past a limit (the app gave it) does not jump.
  const limitsOf = (c: TableColumn<unknown>) => {
    if (resizing?.column === c.id) {
      return resizing;
    }
    const w = c.width ?? 0;
    return { min: Math.min(minWidthOf(c), w), max: Math.max(maxWidthOf(c), w) };
  };
  // The separator's value for assistive technology.
  const rangeOf = (c: TableColumn<unknown>) => {
    const w = c.width ?? 0, { min, max } = limitsOf(c);
    return { v: w, min, max: Number.isFinite(max) ? max : w };
  };
  const resize = (c: TableColumn<unknown>, width: number) => {
    const { min, max } = limitsOf(c), next = Math.min(max, Math.max(min, Math.round(width)));
    if (next !== c.width) {
      onColumnResize?.(c.id, next);
    }
  };
  // The limits the mark declares are those of the last render, which may be older than the last
  // layout: they are measured at the press, and hold here until the mark has them.
  const dragResize = (c: TableColumn<unknown>, e: DragEvent) => {
    if (e.phase === "down") {
      setResizing({ column: c.id, start: c.width ?? 0, ...limitsOf(c) });
    } else if (e.phase === "up") {
      setResizing(undefined);
    }
    if (e.isCanceled && resizing) {
      onColumnResize?.(c.id, resizing.start);
    } else {
      resize(c, e.placed[0]);
    }
  };
  // Assistive technology's increment and decrement (1 pt), page steps (10) and limits.
  const adjustResize = (c: TableColumn<unknown>, e: AdjustEvent) => {
    const { min, max } = limitsOf(c);
    resize(c, e.limit === "min" ? min : e.limit === "max" ? max : e.value != null ? e.value : (c.width ?? 0) + (e.step ?? 0));
  };

  const pressHeader = (c: TableColumn<unknown>) => {
    if (!c.isSortable || !onSort) {
      return;
    }
    const direction: SortDirection = sort?.column === c.id && sort.direction === "ascending" ? "descending" : "ascending";
    onSort({ column: c.id, direction });
  };
  const indicator = (c: TableColumn<unknown>): IconData | undefined =>
    sort?.column === c.id ? (sort.direction === "ascending" ? chevronUp : chevronDown) : undefined;

  const text = { size: m.text, lh: m.line };
  // 12 pt text sits high in its line: lowered as the small controls' labels are (scale.ts `lower`).
  const lower = labelStyle(m);

  // A row, written once for the template and for the one row React draws (`editing`).
  const drawRow = (v: RowValues, field?: { readonly column: string; readonly content: ReactNode }) => {
    const r = v.record;
    const onContextMenu = !menu ? undefined : field ? noMenu : (at: { x: number; y: number }) => menu.onPress(String(r.key), at);
    return (
      <RowFrame role="none" style={{ h: rowHeight }} onContextMenu={onContextMenu}>
        <Outer role="none">
          <Band role="none" $band={v.band}>
            <Line
              $sel={v.sel}
              role="row"
              testID={`${testID}-${r.key}`}
              aria-selected={r.isSelected}
              aria-expanded={childRows ? r.isExpanded ?? undefined : undefined}
              aria-disabled={v.isDisabled}
              // A row is named by the texts in it; the one with a field keeps the name it had, and one
              // of a table with rows that open leaves the chevron's name out.
              aria-label={field || childRows ? cols.map((_, i) => r[CELLS[i]!]).filter(Boolean).join(" ") : undefined}
              focusable={false}
              style={text}
              pressSelects
              onContextMenu={onContextMenu}
              onPress={(e: { shift?: boolean; cmd?: boolean; alt?: boolean; count?: number }) => {
                // The press that left the field, where the app kept the edit.
                if (isEditing.current) {
                  return;
                }
                s.live.current(String(r.key), { shift: !!e?.shift, cmd: !!e?.cmd, alt: !!e?.alt });
                // The second press of a double press opens what the first selected.
                if ((e?.count ?? 1) >= 2 && !e?.shift && !e?.cmd) {
                  activate.current(String(r.key));
                }
              }}
              accessibleActions={onOpen ? [{ name: t`Open`, isDisabled: r.cannotOpen, onInvoke: () => {
                // Asked while a cell is edited: the draft, the field and the selection stay.
                if (isEditing.current) {
                  return;
                }
                s.live.current(String(r.key), { shift: false, cmd: false, alt: false });
                activate.current(String(r.key));
              } }] : undefined}
            >
              {field ? undefined : <Cursor role="none" $cur={r.isCursor} />}
              {menu && !field ? when(r.isOutlined, <Outline role="none" />) : undefined}
              {cols.map((c, i) => {
                const T = c.isNumeric ? CellNumber : c.cut === "middle" ? CellTextWithEnds : CellText;
                const orPicture = (icon: ReactElement | null) => pictureOf ? when(v.hasNoPicture, icon) : icon;
                return (
                  <Cell key={c.id} role="gridcell" testID={built.current!.has(c.id) ? `${testID}-${r.key}-${c.id}` : undefined} $ink={isAbsent && v.ink} style={widthStyle(c)} bind={widthBind(c, 0)}>
                    {i === 0 && childRows ? when(r.hasSlot, <Indent role="none" $depth={v.depth!} />) : undefined}
                    {i === 0 && childRows ? when(r.hasSlot, (
                      <ChevronSlot role="none" $ink={v.di!}>
                        {when(r.isParent, (
                          <Disclosure role="button" aria-label={r.disclose} focusable={false} testID={`${testID}-${r.key}-disclosure`}
                            onPress={() => disclose.current(String(r.key))}>
                            <Chevron glyph={r.dg!} stroke={2} />
                          </Disclosure>
                        ))}
                      </ChevronSlot>
                    )) : undefined}
                    {i === 0 && (iconOf || c.app) ? (
                      <CellIcon role="none" $ink={v.gi}>
                        {orPicture(when(r.g0, <Glyph glyph={r.g0!} filled={isIconFilled} stroke={1.75} />))}
                        {orPicture(when(r.d0, <DrawnIconPicture picture={r.d0!} size={ICON_SIZE} windows={v.drawnIn} testID={`${testID}-${r.key}-drawing`} />))}
                        {orPicture(when(r.a0, <DrawnIconPicture picture={r.a0!} size={ICON_SIZE} windows="active" testID={`${testID}-${r.key}-drawing-on-accent`} />))}
                        {pictureOf ? when(r.p0, <Picture source={{ pixels: r.p0! }} $dimmed={v.isDimmed} testID={`${testID}-${r.key}-picture`} isDecorative />) : undefined}
                        {c.app ? when(r.plate, <AppIconPicture picture={undefined} size={ICON_SIZE} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
                        {c.app ? when(r.square, <AppIconPicture picture={{ image: r.square!, shape: "square" }} size={ICON_SIZE} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
                        {c.app ? when(r.cut, <AppIconPicture picture={{ image: r.cut!, shape: "tile" }} size={ICON_SIZE} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
                        {c.app ? when(r.whole, <AppIconPicture picture={{ image: r.whole!, shape: "other" }} size={ICON_SIZE} isDimmed={v.isDimmed} testID={`${testID}-${r.key}-app`} />) : undefined}
                      </CellIcon>
                    ) : undefined}
                    {field?.column === c.id ? field.content : <T style={lower}>{r[CELLS[i]!]}</T>}
                  </Cell>
                );
              })}
            </Line>
          </Band>
        </Outer>
      </RowFrame>
    );
  };
  const edited = editing ? records[editLine] : undefined;
  const editedRow = editing && edited ? {
    key: editing.row,
    content: drawRow({ record: edited, sel: edited.sel, band: edited.band, gi: edited.gi, ink: edited.ink, hasNoPicture: edited.p0 === null, isDimmed: edited.gi === "row", drawnIn: edited.a0 ? "inactive" : "all", isDisabled: edited.sel === "off", depth: edited.depth, di: edited.di }, {
      column: editing.column,
      content: (
        <CellField
          key={editing.column}
          label={editing.label}
          text={editing.text}
          initialSelection={editing.initialSelection}
          error={editing.error}
          reasonAlign="start"
          isAway={isEditAway}
          isPreview={!!forced.forceState?.includes("focus")}
          metrics={m}
          height={rowHeight - 4}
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

  const headingRows = grouping?.lines.filter((line) => typeof line !== "number").map(({ key, title, count, group: id }, i) => ({
    key,
    height: i === 0 ? rowHeight : headingHeight,
    content: (
      // The secondary press stops here: a menu around the table is about rows.
      <GroupHeading $look={headingLook} role="heading" aria-label={t`${title}, ${plural(count, { one: "# item", other: "# items" })}`}
        testID={`${testID}-group-${id}`} onContextMenu={noMenu}>
        <GroupWords role="none">
          <SectionHeading look={headingLook} isOnMaterial={false} role="none">{headingLook === "caps" ? title.toLocaleUpperCase() : title}</SectionHeading>
        </GroupWords>
      </GroupHeading>
    ),
  }));

  return (
    <Rows
      ref={s.wrapRef}
      // With a row selected in a look that shows the focus, no ring of the list's own, not even
      // the renderer's default (focus.ts, NO_FOCUS_RING); a cursor row off the selection keeps its.
      $ring={menu?.isOpen || s.first !== null || (s.state.selected.size > 0 && selectionShowsFocus(look)) ? "quiet" : focusRing}
      $framed={isFramed}
      className={className}
      role="grid"
      aria-label={label}
      aria-multiselectable={selectionMode === "multiple"}
      aria-activedescendant={s.first === null ? undefined : `${testID}-${s.first}`}
      testID={testID}
      focusable
      autoFocus={shouldAutoFocus}
      forceState={forced.forceState}
      // While a cell is edited its field has the keys: a letter typed there selects no row. The same
      // for the controls of an empty table: it would take their Space.
      // Return is the window's, but while there is a row here for it to choose.
      keys={editing ? EDITING_KEYS : hasEmptyContent ? (menu ? MENU_KEYS : undefined)
        : [...(menu ? (canAnyOpen ? TREE_KEYS_WITH_MENU : KEYS_WITH_MENU) : canAnyOpen ? TREE_KEYS : SELECTABLE_KEYS), ...(s.first !== null ? ["Enter"] : [])]}
      onKeyDown={onKey}
      // Its own focus or that of what is in it: when the field of an edit gives the focus back, or a
      // press takes it to another row, the table never was without it, and the selection keeps its
      // color in every frame.
      onFocusWithin={s.setFocused}
      onFocus={(e) => {
        onEditFocus();
        s.arrive(e);
      }}
    >
      <Header role="row" testID={`${testID}-header`} onContextMenu={menu ? noMenu : undefined}>
        {cols.map((c, i) => {
          const sorted = sort?.column === c.id ? sort.direction : undefined;
          const ind = indicator(c);
          const isFirst = i === 0, isLast = i === cols.length - 1;
          // The column this cell's leading separator ends, when it can be resized from there.
          const before = isFirst ? undefined : cols[i - 1];
          const isResizing = !!before?.isResizable && before.width != null && built.current!.has(before.id) && !!onColumnResize;
          // The separator before this cell ends the column before it: the 1 pt that column's
          // header cell gives up, so the cells and their separators cover the columns exactly.
          return [
            isFirst ? undefined : <Separator key={`${c.id}-sep`} role="none" testID={`${testID}-sep-${i}`} />,
            <HeaderCell
              key={c.id}
              role="columnheader"
              aria-label={c.title}
              aria-sort={sorted ?? "none"}
              testID={`${testID}-h-${c.id}`}
              focusable={false}
              onPress={c.isSortable && onSort ? () => pressHeader(c) : undefined}
              $start={isFirst ? "first" : "other"}
              $end={isLast}
              style={widthStyle(c, (isFirst ? EDGE : 0) + (isLast ? EDGE : -1))}
              bind={widthBind(c, (isFirst ? EDGE : 0) + (isLast ? EDGE : -1))}
            >
              {isResizing && before ? (
                <ResizeHandle
                  ref={gripOf(before)}
                  role="separator"
                  aria-label={t`${before.title} Width`}
                  testID={`${testID}-resize-${before.id}`}
                  focusable={false}
                  range={rangeOf(before)}
                  onAdjust={(e: AdjustEvent) => adjustResize(before, e)}
                />
              ) : undefined}
              {c.isNumeric ? <Indicator role="none" $side="before">{ind ? <Glyph glyph={ind} stroke={2} /> : undefined}</Indicator> : undefined}
              {c.isNumeric ? <HeaderGap role="none" /> : undefined}
              <HeaderTitle
                style={headerLower}
                ref={(n: HostNode | null) => {
                  if (n) {
                    titles.current.set(c.id, n);
                  } else {
                    titles.current.delete(c.id);
                  }
                }}
                measure={!!onColumnResize}
              >
                {c.title}
              </HeaderTitle>
              {c.isNumeric ? undefined : <HeaderGap role="none" />}
              {c.isNumeric ? undefined : <Indicator role="none" $side="after">{ind ? <Glyph glyph={ind} stroke={2} /> : undefined}</Indicator>}
              <HeaderEnd role="none" $kind={c.isNumeric ? "numeric" : "text"} />
              {isLast ? <HeaderEdge role="none" /> : undefined}
            </HeaderCell>,
          ];
        })}
        {cols.map((c) => {
          const b = built.current!.get(c.id);
          if (b == null || c.width == null) {
            return undefined;
          }
          const { min, max } = onColumnResize ? limitsOf(c) : { min: c.width, max: c.width };
          return (
            <WidthMark key={`${c.id}-width`} role="none" place={[c.width, 0]} handle={gripOf(c)}
              constraints={[axis("x"), step(1), within({ x: [min, Number.isFinite(max) ? max : undefined] })]}
              drives={{ name: `${resizeName}:${c.id}`, at: c.width - b }} onDrag={(e) => dragResize(c, e)} />
          );
        })}
      </Header>
      <Body ref={s.bodyRef} measure role="none">
        {hasEmptyContent ? (
          <EmptyContent holder={s.wrapRef} shouldBounce={shouldBounce}>{emptyContent}</EmptyContent>
        ) : rows.length === 0 ? (
          <EmptyContent holder={s.wrapRef} shouldBounce={shouldBounce}><Empty testID={`${testID}-empty`}>{emptyText}</Empty></EmptyContent>
        ) : (
          <CutNames isEnabled={cols.some(c => c.cut === "middle")} testID={testID}>
            <Scroller
              items={records}
              keyField="key"
              rowHeight={rowHeight}
              listRef={s.listRef}
              initialScroll={shown !== undefined ? { row: shown } : undefined}
              onVisibleRange={onVisibleRange}
              $bounce={shouldBounce}
              testID={`${testID}-list`}
              reactRows={headingRows || editedRow ? [...(headingRows ?? []), ...(editedRow ? [editedRow] : [])] : undefined}
              countedField={group ? "isRow" : undefined}
              row={(r) => drawRow({
                record: r as unknown as Rec, sel: r.sel.is(...SELS), band: r.band.is("even", "odd"), gi: r.gi.is(...GLYPH_INKS), ink: r.ink.is(...CELL_INKS), hasNoPicture: r.p0.not(), isDimmed: r.gi.eq("row"), drawnIn: r.a0!.not().map({ true: "all", false: "inactive" }), isDisabled: r.sel.eq("off"), depth: r.depth!.is(...DEPTHS), di: r.di!.is(...GLYPH_INKS),
              })}
            />
          </CutNames>
        )}
      </Body>
    </Rows>
  );
}
