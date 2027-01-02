// The list: one column of rows, each with an optional icon, a title, an optional subtitle under
// it and an optional accessory at the end (a count, a size, a date), with single or multiple
// selection kept as AppKit's table view keeps it (selection.ts). The table's single-column
// sibling: the same selection, keys, insets and looks (table.tsx has what was measured).
//
// With no row chosen the keyboard stands on the first that can be: that row draws the ring, and Down,
// Return or Space choose it (selectable.ts, T2571).
//
// A double press on a row, and assistive technology's Open, are the app's `onOpen`, as a Table's are
// (table.tsx); `isOpenable` says which rows have it. Return stays the window's.
//
// Ours: rows 20, 24 and 28 pt by control size (the table's), 40 pt when any row has a subtitle
// (a 13 pt title over a 12 pt subtitle); a 16 pt icon in a 22 pt column, as the sidebar's.
// A person's row (a conversation, a contact): a 32 pt disc with their initials before the texts,
// 52 pt rows, and a count (unread messages) in an accent capsule at the end of the subtitle's
// line; with `accessoryPlacement="title"` the accessory (a time) sits at the end of the title's
// line, as in Mail and Messages. All ours.
//
// In a sidebar (`isInSidebar`), a list in which any item has a line under its title has one row of
// its own, the same in every app (T1593): 52 pt, the title in medium with the accessory at the end of
// its line, the subtitle with the count under it; 67 pt for every row when any item has a `detail`,
// a second such line. It takes no size: `size`, `rowHeight` and `accessoryPlacement` say nothing
// there. With no picture or icon in the whole list, the texts stand 12 pt inside the highlight on
// both sides; else 6. An item without a subtitle keeps its line, so that rows do not differ.
//
// A row's icon may be its filled twin (`isIconFilled`) and have a tone of its own (`iconTone`), by the
// rule of a table's icons (table.tsx), but that a row that asks for neither keeps the outline in its
// text's ink. Selected: on the accent (with the focus) and on the tint the icon takes the row's ink,
// as the text; on a gray fill (the fill look, the accent without the focus, any look in an inactive
// window) it keeps its own tone (test/row-icon-ink.mjs holds them). A disabled row's icon is dimmed
// with its text, whatever its tone.
//
// The framed form (`variant="framed"`, T2834) is a box of its own, to choose one from: a hairline
// frame as high as its rows up to 268 pt, else cut through the middle of a row; rows of 36 pt with an
// app's picture of 24 pt or an icon, the title and a note at the end; headings of 28 pt over
// sections; 4 pt above the first row and below the last. The chosen row has a gray fill. A Table's
// `isFramed` is the same idea, a list with an edge of its own in a page or a dialog. It has this
// list's selection, keys, typing, menus and spoken roles. Return is left alone, as here and in a
// Table and an IconGrid with a row chosen: it is the dialog's default button's, so that `onOpen` is
// two presses (and assistive technology's Open), and a question that Return must not answer is not
// answered by it. It claims no first spot either, which would claim Return.
//
// Or its icon is a drawing in colors (drawn-icons.ts: a folder), as in a table (T2386): it takes no ink,
// and on a selection in the accent it is its pale one (drawnIconPicture.tsx).
import type { Icon as IconData } from "@rouge-kit/icons";
import type { AppIconFile } from "@rouge-kit/system";
import { native, TemplateList, when, type DecodedImage, type KeyDownEvent, type Offer } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useContext, useLayoutEffect, useMemo, useRef, type FC, type ReactNode } from "react";
import { CellField, EDITING_KEYS, type ItemEdit } from "./cellField.tsx";
import { CutTextTooltip } from "./cutTextTooltip.tsx";
import { EmptyContent } from "./emptyContent.tsx";
import { framedHeight, framedTops, FRAMED_ENDS, FRAMED_ROW, sectionItems } from "./list-framed.ts";
import { ListFramedRows } from "./listFramedRows.tsx";
import { isDrawnIcon, type DrawnIcon } from "./drawn-icons.ts";
import { isSameOffer } from "./offer.ts";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import type { FocusRingPlacement } from "./focus.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { type ControlSize, DEFAULT_SIZE, labelStyle, useMetrics } from "./scale.ts";
import { runPosition, SELECTABLE_KEYS, useSelectable } from "./selectable.ts";
import { useOnMaterial } from "./material-context.ts";
import { KEYS_WITH_MENU, MENU_KEY, MENU_KEYS, noMenu, useRowMenu } from "./row-menu.ts";
import { ROW_INKS, rowInk, selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "./selection-look.ts";
import type { SelectionMode } from "./selection.ts";
import { useSidebarEnds } from "./sidebar-ends.ts";
import { useEditedRow } from "./useEditedRow.ts";
import { PaneMarginContext } from "./window-context.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";
import { t, useLocale, type Text } from "@rouge-kit/intl";

//
// Types.
//

export interface ListItem {
  readonly id: string;
  readonly title: Text;
  readonly subtitle?: Text;
  /** A line of its own under the subtitle, in a sidebar (a mail's first words under its subject).
   *  The subtitle is then in the title's ink, and every row of the list is the taller one. */
  readonly detail?: Text;
  /** A sign in one ink, or a drawing in colors (`drawnIcons.folder`), which takes no `iconTone` and has
   *  no filled twin. */
  readonly icon?: IconData | DrawnIcon;
  /** The icon is drawn as its filled twin, in the same place, size and ink as the outline; a glyph
   *  that has no filled twin keeps its outline. Default: the outline. */
  readonly isIconFilled?: boolean;
  /** The icon's ink at rest: `primary` (the default: the title's), `secondary`, or `accent` (a
   *  folder beside documents). Selected: the title's ink on the accent and on the tint, its own tone
   *  on a gray fill (no focus, or the fill look). Disabled: dimmed with the title. */
  readonly iconTone?: "primary" | "secondary" | "accent";
  /** Short text at the row's end, in secondary ink with digits of equal width. */
  readonly accessory?: string | number;
  /** A person's initials, drawn in a disc before the texts (instead of an icon). */
  readonly avatar?: string;
  /** A count in an accent capsule at the row's end (unread messages); none when 0. */
  readonly badge?: number;
  /** What the badge counts, announced after the title ("2 unread"); without it the count is
   *  only drawn. */
  readonly badgeLabel?: Text;
  readonly isDisabled?: boolean;
  /** What a drag of the row carries to another app's window. */
  readonly offer?: Offer;
  /** In a framed list: the app whose picture the row has, as a Table's `app`. `{ icon: undefined }`
   *  is an app with no icon, drawn as the plate. */
  readonly app?: { readonly icon: AppIconFile | undefined };
  /** In a framed list: where a title or an accessory too long for its place is cut, at its `end`
   *  (default) or in its `middle` (an app's id). */
  readonly titleCut?: "end" | "middle";
  readonly accessoryCut?: "end" | "middle";
  /** In a framed list: what assistive technology calls the row, where that is more than the title
   *  and the accessory, which it is without this. All that is drawn is in it. */
  readonly spoken?: Text;
}

/** A framed list's rows under one heading. A section with no items draws nothing; one with an empty
 *  `title` has no heading. Items' ids are the list's: no two sections have one id. */
export interface ListSection {
  readonly id: string;
  readonly title: Text;
  /** At the heading's end. */
  readonly note?: Text;
  readonly items: readonly ListItem[];
}

const SELS = ["rest", "off", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab", "t1", "tt", "tm", "tb"] as const;
type Sel = (typeof SELS)[number];
// An icon's ink: the row's (its text's), its own tone, or the row's on a selection that has an ink,
// where its tone comes back in an inactive window.
const ICON_INKS = ["row", "secondary", "accent", "row-secondary", "row-accent"] as const;
type IconInk = (typeof ICON_INKS)[number];

// A row's record, as the template's row reads it. Its icon is `null` when it has none: a record's
// fields all go to the core, which reads a missing one as unset.
export interface ListRecord {
  key: string;
  title: string;
  /** The accessible name: the title, and what the badge counts. */
  name: string;
  subtitle: string;
  hasSubtitle: boolean;
  detail: string;
  glyph: IconData | null;
  /** The icon, when it is a drawing; and its pale one, on a selection in the accent. */
  drawing: DecodedImage | undefined;
  drawingOnAccent: DecodedImage | undefined;
  hasIcon: boolean;
  isIconFilled: boolean;
  iconInk: IconInk;
  accessory: string;
  hasAccessory: boolean;
  avatar: string;
  hasAvatar: boolean;
  badge: string;
  hasBadge: boolean;
  isSelected: boolean;
  offer: Offer | null;
  /** The cursor's row, when it draws the list's focus ring (not on a selection in the accent). */
  isCursor: boolean;
  /** The row an open menu is about, when the selection does not say so. */
  isOutlined: boolean | undefined;
  /** The row opens nothing (`isOpenable`). */
  cannotOpen: true | undefined;
  sel: Sel;
  band: "even" | "odd";
  /** The ink of the secondary text, the disc and the badge on a selection drawn in the accent. */
  ink: RowInk;
}

/** What a row draws that differs between the template and the row React draws. */
interface RowValues {
  readonly sel: any;
  readonly band: any;
  readonly iconInk: any;
  readonly ink: any;
  readonly isDisabled: any;
  readonly drawingWindows: any;
}

//
// Constants.
//

const ROW_HEIGHTS: Record<ControlSize, number> = { small: 20, regular: 24, large: 28 };
const TWO_LINE_HEIGHT = 40;
const AVATAR_ROW_HEIGHT = 52;
/** The box of a row's icon, in points: the Glyph's classes say the same. */
const ICON_SIZE = 16;
// A sidebar's row (T1593): 10.5 pt above the title and under the last line, with one line under the
// title or with two.
const SIDEBAR_ROW_HEIGHT = 52;
const SIDEBAR_DETAIL_ROW_HEIGHT = 67;
/** The list's padding above its first row and below its last (the Scroller's `py-[3px]`, to be
 *  changed with it), which is also the room a row brought into view keeps from the edge: the lean of
 *  T1953, settled by the owner. */
const ENDS = 3;
// How far in from the list's start a menu about no row opens from the keyboard: where the rows begin.
const BLANK_INSET = 10;

function iconInk({ iconTone = "primary", isDisabled }: ListItem, ink: RowInk): IconInk {
  if (isDisabled || iconTone === "primary") {
    return "row";
  }
  return ink === "none" ? iconTone : `row-${iconTone}`;
}

/** The one section of a framed list given `items`: the same one for the same items. */
const sectionsOf = new WeakMap<readonly ListItem[], readonly ListSection[]>();

function framedSection(items: readonly ListItem[]): readonly ListSection[] {
  let sections = sectionsOf.get(items);
  if (!sections) {
    sections = [{ id: "", title: "", items }];
    sectionsOf.set(items, sections);
  }
  return sections;
}

//
// Props.
//

/** What both forms of a list take. */
interface ListCommonProps {
  /** The list's accessible name. */
  readonly label: Text;
  /** The selected items' ids (controlled). The arrows go on from the row last clicked or moved to
   *  while it is selected, else from the last one here. */
  readonly selected?: readonly string[];
  readonly defaultSelected?: readonly string[];
  /** The row to show: the list is built showing it, and moved to it in the frame that draws a
   *  change of it (centred unless already in view). */
  readonly reveal?: string;
  /** As the table's: what the list shows; when it changes, the list shows its start (or
   *  `reveal`) with the new items in the same frame. */
  readonly contentKey?: string | number;
  readonly emptyText?: Text;
  /** Shown in the place of `emptyText` when there are no items, as the table's: centered inside the
   *  list, an EmptyState as a pane has it. Tab goes from the list to its controls, and their keys are
   *  theirs: while it is shown the list claims none. When a button in it has the focus and goes or is
   *  disabled, the list takes the focus, so that the arrows work at once. */
  readonly emptyContent?: ReactNode;
  /** When its rows fit, or it has none, a drag still stretches the list and springs it back
   *  (`bounce-always-y` on its rows, or on the empty state's area). Off by default: a list with nothing to scroll does not move. */
  readonly shouldBounce?: boolean;
  /** The list takes the keyboard focus as it appears, as a field's `shouldAutoFocus` does: in
   *  the window's first frame or mounted later, the first element that asks, only when nothing in
   *  the window has the focus, never inside an `ignoresAutoFocus` container (a canvas entry). The
   *  panel a window starts in (docs/commands.md, "Focus scopes"). */
  readonly shouldAutoFocus?: boolean;
  /** Previews only: `focus` draws the list as keyboard-focused. */
  readonly forceState?: readonly ForcedState[];
  readonly className?: string;
  readonly testID?: string;
  readonly onSelectionChange?: (ids: string[]) => void;
  /** A drag of what its items `offer` began: what it carries, exactly, and its number. Before any
   *  receiver can have it (docs/drags.md, "Which drag it was"). */
  readonly onOfferStart?: (offer: Offer, drag: number) => void;
  /** That drag ended: dropped on a receiver that took it (`true`), or canceled. */
  readonly onOfferEnd?: (isDropped: boolean, drag: number) => void;
}

export interface PlainListProps extends ListCommonProps {
  readonly variant?: never;
  readonly items: readonly ListItem[];
  readonly rowTestID?: never;
  readonly sections?: never;
  readonly selectionMode?: SelectionMode;
  readonly size?: ControlSize;
  /** Overrides the row height (the canvas's comparison). Not a sidebar's row with a subtitle. */
  readonly rowHeight?: number;
  readonly isAlternating?: boolean;
  /** Where a two-line row's accessory sits: centred at the row's end (default), or at the end of
   *  the title's line (a time over a count, as in Mail and Messages). */
  readonly accessoryPlacement?: "center" | "title";
  /** Where a title too long for its row is cut: at its `end` (default), or in its `middle`, for a
   *  file's name, whose end tells two revisions apart. */
  readonly titleCut?: "end" | "middle";
  /** As the table's: `accent` while focused (default; under the accent's ink, `accent-ink`),
   *  `fill`, or `tint` (selection-look.ts). A SelectionLookContext above sets it for every list inside. */
  readonly look?: SelectionLook;
  /** The list is a window's sidebar (conversations, mailboxes), beside the content: its rows fade
   *  out at its ends, and the room under the last row and the scroll bar's ends are the Sidebar's
   *  (sidebar-ends.ts). With a subtitle on any item, its rows are the sidebar's standard row. */
  readonly isInSidebar?: boolean;
  /** As the table's: the rows `onOpen` can do something with; every row, when left out. A double
   *  press on another row only selects it, and assistive technology is not offered Open there. */
  readonly isOpenable?: (item: ListItem) => boolean;
  /** Where the keyboard's focus ring goes: on the cursor's row (default) or around the list. */
  readonly focusRing?: FocusRingPlacement;
  /** One row's title being edited, for as long as the app gives it: a field in the title's place,
   *  with the error under it over the rows below; nothing moves. As the table's `edit`: the field
   *  belongs to the item and moves with it, and the app has the last word on when it ends. */
  readonly edit?: ItemEdit;
  /** As the table's: a row was double-pressed (once for a run of quick presses, however long), or
   *  asked to open by assistive technology, which is offered that when this is given as the list
   *  appears. Neither opens while a title is edited. Return is the window's. */
  readonly onOpen?: (ids: string[]) => void;
}

/** `variant="framed"`: a box to choose one from, with a picture and a note to a row (the head of
 *  this file). Its rows are given as `items`, or as `sections` with a heading each. */
export type FramedListProps = ListCommonProps & FramedContent & {
  readonly variant: "framed";
  /** The rows' testIDs are `<rowTestID>-<item id>`; `testID`'s, where this is not given. */
  readonly rowTestID?: string;
  /** The row was pressed twice, or assistive technology asked for Open. Return is the window's. */
  readonly onOpen?: (ids: string[]) => void;
  readonly isOpenable?: never;
  readonly selectionMode?: never;
  readonly size?: never;
  readonly rowHeight?: never;
  readonly isAlternating?: never;
  readonly accessoryPlacement?: never;
  readonly titleCut?: never;
  readonly look?: never;
  readonly isInSidebar?: never;
  readonly focusRing?: never;
  readonly edit?: never;
};

type FramedContent =
  | { readonly items: readonly ListItem[]; readonly sections?: never }
  | { readonly sections: readonly ListSection[]; readonly items?: never };

export type ListProps = PlainListProps | FramedListProps;

//
// Style.
//

// The focus ring (keyboard only): on the cursor's row by default (focus.ts, ROW_FOCUS_RING), the
// list marked `group` for it; or inside the list's edge (`focusRing="list"`).
//
// A framed list's is a box as high as its rows (list-framed.ts), and its ring goes around it. What
// clips its rows to the corners is the Body within: the renderer clips an element's own ring by its
// `overflow-hidden` (test/framed_list.py, T2834).
const Rows = tiwi.view`
  flex
  flex-col
  min-h-0
  corner-continuous

  ${{
    form: {
      plain: `
        grow
        rounded-lg
      `,
      framed: `
        shrink-0
        rounded-xl
        border-hairline
        border-line-1
        bg-fill-1
        focus-visible:ring-2
        ring-focus-ring
      `,
    },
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
  }}
`;

const Body = tiwi.view`
  flex
  flex-col
  grow
  min-h-0

  ${{
    framed: `
      overflow-hidden
      rounded-xl
      corner-continuous
    `,
    // In a split view the rows end where the pane's divider begins; the list goes on over it to the
    // pane's end, where its scroll bar is (as in sidebar.tsx).
    width: {
      box: "w-full",
      pane: `
        -me-2.5
        w-auto
      `,
    },
  }}
`;

// The edited title's place: as tall as its line, the field over its edges.
const TitleEdit = tiwi.view`
  flex
  flex-row
  items-center
  w-full
  min-w-0
`;

const LineTitleEdit = tiwi(TitleEdit)`
  grow
  w-0
`;

const Empty = tiwi.text`
  text-secondary

  ${{
    material: `text-secondary-material`,
  }}
`;

// Around the rows, whose scroll view fills the room.
const CutNames = tiwi(CutTextTooltip)`
  grow
  min-h-0
  w-full
`;

// The rows start 3 pt in from the list's ends (a content inset, py-[3px]). Nothing lies over
// those 3 pt, so the scroll bar goes on to the list's ends (T2336). In a sidebar the rows fade toward both ends, as the Sidebar's do (T691).
const Scroller = tiwi(TemplateList<ListRecord>)`
  grow
  min-h-0
  w-full
  py-[3px]

  ${{
    bounce: "bounce-always-y",
    fade: "scroll-fade",
    reaching: "pe-2.5",
  }}
`;

const RowFrame = tiwi.view`
  w-full
`;

const Outer = tiwi.view`
  flex
  flex-row
  ps-2.5
  w-full
  h-full

  ${{
    end: {
      own: "pe-2.5",
      pane: "pe-0",
    },
  }}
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

const Line = tiwi.view`
  flex
  flex-row
  items-center
  grow
  min-w-0
  h-full
  px-1.5
  corner-continuous
  text-primary

  ${{
    // A sidebar's row with no picture: its texts stand further in from the highlight, as far on
    // both sides.
    plain: "px-3",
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

// Around the row a menu is about, when it is not selected (row-menu.ts): the ring's look and shape.
const Outline = tiwi.view`
  absolute
  inset-0
  rounded-md
  corner-continuous
  ring-2
  ring-focus-ring
  ring-inset
`;

const IconCell = tiwi.view`
  w-[22px]
  h-full
  shrink-0
  items-center
  justify-center

  ${{
    ink: {
      row: "",
      secondary: "text-secondary",
      accent: "text-accent",
      "row-secondary": "inactive:text-secondary",
      "row-accent": "inactive:text-accent",
    },
  }}
`;

const Glyph = tiwi.icon`
  w-4
  h-4
  shrink-0
`;

// Takes the width left (from zero, so a long title truncates instead of pushing the row wider).
const Texts = tiwi.view`
  flex
  flex-col
  w-0
  grow
  min-w-0
  justify-center
`;

const Title = tiwi.text`
  w-full
  min-w-0
  truncate-fade
`;

const TitleWithEnds = tiwi(Title)`
  truncate-middle
`;

const Subtitle = tiwi.text`
  w-full
  min-w-0
  truncate-fade
  text-secondary
  inactive:text-secondary
  text-[12px]
  leading-[15px]

  ${{
    material: `
      text-secondary-material
      inactive:text-secondary-material
    `,
    ink: {
      none: "",
      contrast: "text-accent-ink",
      primary: "text-primary",
    },
  }}
`;

const Accessory = tiwi.text`
  shrink-0
  ms-2
  text-secondary
  inactive:text-secondary

  ${{
    material: `
      text-secondary-material
      inactive:text-secondary-material
    `,
    ink: {
      none: "",
      contrast: "text-accent-ink",
      primary: "text-primary",
    },
    // At the end of the title's line, in the subtitle's size.
    onTitle: `
      text-[12px]
      leading-[15px]
    `,
  }}
`;

const AvatarCell = tiwi.view`
  h-full
  shrink-0
  me-2
  items-center
  justify-center
`;

const Disc = tiwi.view`
  w-8
  h-8
  rounded-full
  corner-continuous
  items-center
  justify-center
  bg-fill-4

  ${{
    ink: {
      none: "",
      contrast: `
        bg-accent-ink/15
        inactive:bg-fill-4
      `,
      primary: "",
    },
  }}
`;

const Initials = tiwi.text`
  text-secondary
  inactive:text-secondary
  font-semibold
  text-[12px]
  leading-[15px]

  ${{
    material: `
      text-secondary-material
      inactive:text-secondary-material
    `,
    ink: {
      none: "",
      contrast: "text-accent-ink",
      primary: "text-primary",
    },
  }}
`;

const TextLine = tiwi.view`
  flex
  flex-row
  items-center
  w-full
  min-w-0

  ${{
    // A sidebar's line under a title keeps its height under a count, which is a point taller.
    fixed: "h-[15px]",
  }}
`;

const LineTitle = tiwi.text`
  grow
  w-0
  min-w-0
  truncate-fade

  ${{
    strong: "font-medium",
  }}
`;

const LineTitleWithEnds = tiwi(LineTitle)`
  truncate-middle
`;

const LineSubtitle = tiwi.text`
  grow
  w-0
  min-w-0
  truncate-fade
  text-secondary
  inactive:text-secondary
  text-[12px]
  leading-[15px]

  ${{
    material: `
      text-secondary-material
      inactive:text-secondary-material
    `,
    ink: {
      none: "",
      contrast: "text-accent-ink",
      primary: "text-primary",
    },
  }}
`;

// A mail's subject, over the first words of its body: in the title's ink.
const Subject = tiwi.text`
  grow
  w-0
  min-w-0
  truncate-fade
  text-primary
  inactive:text-primary
  text-[12px]
  leading-[15px]

  ${{
    material: "",
    ink: {
      none: "",
      contrast: "text-accent-ink",
      primary: "",
    },
  }}
`;

const Badge = tiwi.view`
  shrink-0
  ms-2
  h-4
  min-w-4
  px-1
  rounded-full
  corner-continuous
  items-center
  justify-center
  bg-accent

  ${{
    ink: {
      none: "",
      contrast: `
        bg-accent-ink
        inactive:bg-accent
      `,
      primary: "",
    },
  }}
`;

// White on the accent. In a row selected in the accent the capsule is the accent's ink, so the number
// is the opposite of that ink (T1973). No words or numbers are in the accent (owner, 2026-12-26,
// T862).
const BadgeText = tiwi.text`
  text-on-accent
  font-semibold
  text-[11px]
  leading-[14px]

  ${{
    ink: {
      none: "",
      contrast: `
        text-on-accent-ink
        inactive:text-on-accent
      `,
      primary: "",
    },
  }}
`;

//
// Component.
//

export const List: FC<ListProps> = props => {
  const {
    variant, sections: sectionsGiven, items: itemsGiven, label, selectionMode = "single", selected, defaultSelected, size = DEFAULT_SIZE, rowHeight: rowHeightGiven,
    isAlternating = false, accessoryPlacement = "center", titleCut = "end", reveal, contentKey, look: ownLook = "accent",
    emptyText = t`No Items`, emptyContent, shouldBounce = false, isInSidebar = false, shouldAutoFocus, focusRing: focusRingGiven, forceState, className,
    isOpenable, edit, testID = "list", rowTestID, onSelectionChange, onOfferStart, onOfferEnd, onOpen,
  } = props;
  const isFramed = variant === "framed";
  // A framed list's items are its sections', in their order; without sections, one with no heading.
  const sections = isFramed ? sectionsGiven ?? framedSection(itemsGiven!) : undefined;
  const items = itemsGiven ?? sectionItems(sections!);
  const focusRing = isFramed ? "list" : focusRingGiven ?? "row";
  const forced = useForced(forceState);
  const isTwoLine = useMemo(() => items.some((i) => i.subtitle), [items]);
  // In a sidebar, a line under any title gives every row the one form, whatever the list is given.
  const isSidebarRow = isInSidebar && isTwoLine;
  const hasDetails = useMemo(() => isSidebarRow && items.some((i) => i.detail), [isSidebarRow, items]);
  const m = useMetrics(isSidebarRow ? DEFAULT_SIZE : size);
  const hasPeople = useMemo(() => items.some((i) => i.avatar), [items]);
  const isPlain = useMemo(() => isSidebarRow && !items.some((i) => i.avatar || i.icon), [isSidebarRow, items]);
  const ends = isFramed ? FRAMED_ENDS : ENDS;
  const rowHeight = isFramed ? FRAMED_ROW : hasDetails ? SIDEBAR_DETAIL_ROW_HEIGHT : isSidebarRow ? SIDEBAR_ROW_HEIGHT
    : rowHeightGiven ?? (hasPeople ? AVATAR_ROW_HEIGHT : isTwoLine ? TWO_LINE_HEIGHT : ROW_HEIGHTS[size]);
  const isOnTitle = isSidebarRow || (accessoryPlacement === "title" && isTwoLine);
  const SubtitleText = hasDetails ? Subject : LineSubtitle;
  const TitleText = titleCut === "middle" ? TitleWithEnds : Title;
  const LineTitleText = titleCut === "middle" ? LineTitleWithEnds : LineTitle;
  const order = useMemo(() => items.map((i) => i.id), [items]);
  const disabled = useMemo(() => new Set(items.filter((i) => i.isDisabled).map((i) => i.id)), [items]);
  const byKey = useMemo(() => new Map(items.map((i) => [i.id, i])), [items]);
  const shut = useMemo(() => new Set(isOpenable ? items.filter((i) => !isOpenable(i)).map((i) => i.id) : []), [items, isOpenable]);
  const s = useSelectable({
    order, disabled, rowHeight, isUneven: isFramed, inset: ends, mode: selectionMode, selected, defaultSelected, onSelectionChange, hasFirstSpot: focusRing === "row", isFaded: isInSidebar,
    text: (k) => String(byKey.get(k)?.title ?? ""),
  });
  const isPreview = useFocusPreview();
  // An edit of an item that is here. The list looks as focused from the frame that opens it.
  const editIndex = useMemo(() => (edit ? order.indexOf(edit.item) : -1), [order, edit?.item]);
  const editing = editIndex >= 0 ? edit : undefined;
  const isEditing = useRef(false);
  isEditing.current = !!editing;
  const { isAway: isEditAway, onRange: onEditRange, show: showEdit, leave: leaveEdit, onFocus: onEditFocus } = useEditedRow(s.listRef, editing?.item, editIndex, editing?.item);
  const menu = useRowMenu({
    order, disabled, selected: s.state.selected, cursor: s.state.cursor,
    elementOf: (row) => `${testID}-${row}`,
    isFocused: s.focused,
    holder: s.wrapRef,
    isEditing,
    keep: s.keep,
    blankPlace: () => {
      const r = s.bodyRef.current ? native.rect(s.bodyRef.current) : undefined;
      return r ? [r[0] + BLANK_INSET, r[1] + ends] : undefined;
    },
  });
  const isFocused = (menu ? menu.isFocused : s.focused) || !!editing || !!forced.forceState?.includes("focus") || isPreview;
  const look = useSelectionLook(ownLook, "list");
  const isOnMaterial = useOnMaterial();
  const family = selectionFamily(look, isFocused);
  const drawnOf = useDrawnIcons(ICON_SIZE);
  // The records hold finished text: in another language they are made again.
  const { language } = useLocale();

  const cache = useRef(new Map<string, { item: ListItem; sig: string; rec: ListRecord }>());
  const records = useMemo<ListRecord[]>(() => {
    const next = new Map<string, { item: ListItem; sig: string; rec: ListRecord }>();
    const out = items.map((it, i) => {
      const isOn = s.state.selected.has(it.id);
      const sel: Sel = it.isDisabled ? "off" : !isOn ? "rest" : (`${family}${{ one: "1", top: "t", mid: "m", bot: "b" }[runPosition(order, s.state.selected, i)]}` as Sel);
      const band = isAlternating && i % 2 === 1 ? "odd" : "even";
      // The cursor's row draws the ring, unless its selection already shows the focus. While a menu is
      // open there is no ring but the one on the row it is about.
      const isCursor = s.spot === it.id && !(isOn && selectionShowsFocus(look)) && !menu?.isOpen;
      const isOutlined = menu?.outlined === it.id || undefined;
      const cannotOpen = shut.has(it.id) || undefined;
      const sig = `${language}${sel}${band}${isCursor ? "c" : ""}${cannotOpen ? "n" : ""}${isOutlined ? "o" : ""}`;
      const drawn = it.icon && isDrawnIcon(it.icon) ? it.icon : undefined;
      const drawing = drawn && drawnOf(drawn, false);
      const drawingOnAccent = drawn && isOn && family === "a" ? drawnOf(drawn, true) : undefined;
      const old = cache.current.get(it.id);
      if (old && old.item === it && old.sig === sig && old.rec.drawing === drawing && old.rec.drawingOnAccent === drawingOnAccent) {
        next.set(it.id, old);
        return old.rec;
      }
      const ink = isOn ? rowInk(family) : "none";
      // Rows are data the core draws: their text is made now (formatting in the core is a later stage).
      const made: ListRecord = {
        key: it.id, title: String(it.title), name: it.badge && it.badgeLabel ? `${it.title}, ${it.badgeLabel}` : String(it.title), subtitle: String(it.subtitle ?? ""), hasSubtitle: !!it.subtitle, detail: String(it.detail ?? ""), glyph: it.icon && !isDrawnIcon(it.icon) ? it.icon : null, hasIcon: !!it.icon,
        drawing, drawingOnAccent,
        isIconFilled: !!it.isIconFilled, iconInk: iconInk(it, ink),
        accessory: it.accessory != null ? String(it.accessory) : "", hasAccessory: it.accessory != null && it.accessory !== "",
        avatar: it.avatar ?? "", hasAvatar: !!it.avatar, badge: it.badge ? String(it.badge) : "", hasBadge: !!it.badge,
        isSelected: isOn, sel, band, isCursor, isOutlined, cannotOpen, ink,
        // The one the core has, when it says the same: items made anew at each render bring a new object.
        offer: old && isSameOffer(old.rec.offer, it.offer ?? null) ? old.rec.offer : (it.offer ?? null),
      };
      // An app may make its items anew at each render, and a localized title is always a new object.
      // The record holds the finished text: an equal one is the one the core has, and is not sent.
      const rec = old && (Object.keys(made) as (keyof ListRecord)[]).every((k) => Object.is(old.rec[k], made[k])) ? old.rec : made;
      next.set(it.id, { item: it, sig, rec });
      return rec;
    });
    cache.current = next;
    return out;
  }, [items, order, s.state.selected, s.spot, menu?.isOpen, menu?.outlined, family, look, isAlternating, drawnOf, shut, language]);

  const sidebarEnds = useSidebarEnds();
  const hasPaneMargin = useContext(PaneMarginContext) && isInSidebar;
  const titleText = { size: m.text, lh: m.line };
  // 12 pt text sits high in its line: lowered as the small controls' labels are (scale.ts `lower`).
  const lower = isTwoLine ? undefined : labelStyle(m);
  // The row to show, when the list is built and when it or the content changes (as the table's).
  const shown = reveal !== undefined && order.includes(reveal) ? reveal : undefined;
  const sent = useRef<{ list: unknown; row: string | undefined; content: unknown }>({ list: undefined, row: shown, content: contentKey });
  useLayoutEffect(() => {
    const list = s.listRef.current;
    const was = sent.current;
    sent.current = { list, row: shown, content: contentKey };
    if (!list || was.list !== list) {
      return;
    }
    if (was.content !== contentKey) {
      // Other content is opened, not scrolled to: at once.
      native.show(list, shown !== undefined ? { row: shown } : "start", false);
    } else if (shown !== undefined && shown !== was.row) {
      native.show(list, { row: shown });
    }
  }, [shown, contentKey, items.length === 0]);

  const hasEmptyContent = items.length === 0 && emptyContent != null && emptyContent !== false;
  // The template's handlers are captured once: they reach the current props through this.
  const open = useRef((_key: string) => {});
  open.current = (key) => {
    if (!shut.has(key) && !disabled.has(key)) {
      onOpen?.([key]);
    }
  };
  const onKey = (e: KeyDownEvent) => {
    if (menu && e.key === MENU_KEY) {
      menu.openForSelection();
      return;
    }
    s.onKey(e);
  };
  // A row, written once for the template and for the one row React draws (`editing`).
  const drawRow = (r: ListRecord, v: RowValues, field?: ReactNode) => {
    // Heard by the row's frame as well as by the row, which is passed over when it is disabled.
    const onContextMenu = !menu ? undefined : field ? noMenu : (at: { x: number; y: number }) => menu.onPress(String(r.key), at);
    return (
      <RowFrame role="none" style={{ h: rowHeight }} onContextMenu={onContextMenu}>
        <Outer role="none" $end={hasPaneMargin ? "pane" : "own"}>
          <Band role="none" $band={v.band}>
            <Line
              $plain={isPlain}
              $sel={v.sel}
              role="option"
              testID={`${testID}-${r.key}`}
              offer={field === undefined ? r.offer : undefined}
              aria-label={r.name}
              aria-selected={r.isSelected}
              aria-disabled={v.isDisabled}
              pressSelects
              focusable={false}
              onContextMenu={onContextMenu}
              onPress={(e: { shift?: boolean; cmd?: boolean; alt?: boolean; count?: number }) => {
                // The press that left the field, where the app kept the edit.
                if (isEditing.current) {
                  return;
                }
                s.live.current(String(r.key), { shift: !!e?.shift, cmd: !!e?.cmd, alt: !!e?.alt });
                // The second press of a double press opens what the first selected. A third or a
                // fourth of the same run opens nothing more.
                if (e?.count === 2 && !e.shift && !e.cmd) {
                  open.current(String(r.key));
                }
              }}
              accessibleActions={onOpen ? [{ name: t`Open`, isDisabled: r.cannotOpen, onInvoke: () => {
                // Asked while a title is edited: the draft, the field and the selection stay.
                if (isEditing.current) {
                  return;
                }
                s.live.current(String(r.key), { shift: false, cmd: false, alt: false });
                open.current(String(r.key));
              } }] : undefined}
            >
              {field ? undefined : <Cursor role="none" $cur={r.isCursor} />}
              {menu && !field ? when(r.isOutlined, <Outline role="none" />) : undefined}
              {when(r.hasIcon, (
                <IconCell role="none" $ink={v.iconInk}>
                  {when(r.glyph, <Glyph glyph={r.glyph!} filled={r.isIconFilled} stroke={1.75} />)}
                  {when(r.drawing, <DrawnIconPicture picture={r.drawing!} size={ICON_SIZE} windows={v.drawingWindows} testID={`${testID}-${r.key}-drawing`} />)}
                  {when(r.drawingOnAccent, <DrawnIconPicture picture={r.drawingOnAccent!} size={ICON_SIZE} windows="active" testID={`${testID}-${r.key}-drawing-on-accent`} />)}
                </IconCell>
              ))}
              {when(r.hasAvatar, (
                <AvatarCell role="none">
                  <Disc role="none" $ink={v.ink}><Initials $material={isOnMaterial} $ink={v.ink}>{r.avatar}</Initials></Disc>
                </AvatarCell>
              ))}
              {isOnTitle ? (
                <Texts role="none">
                  <TextLine role="none">
                    {field ? <LineTitleEdit role="none" style={{ h: m.line }}>{field}</LineTitleEdit> : <LineTitleText $strong={isSidebarRow} style={titleText}>{r.title}</LineTitleText>}
                    {when(r.hasAccessory, <Accessory $material={isOnMaterial} $ink={v.ink} $onTitle>{r.accessory}</Accessory>)}
                  </TextLine>
                  <TextLine role="none" $fixed={isSidebarRow}>
                    <SubtitleText $material={isOnMaterial} $ink={v.ink}>{r.subtitle}</SubtitleText>
                    {when(r.hasBadge, <Badge role="none" $ink={v.ink}><BadgeText $ink={v.ink}>{r.badge}</BadgeText></Badge>)}
                  </TextLine>
                  {hasDetails ? (
                    <TextLine role="none" $fixed>
                      <LineSubtitle $material={isOnMaterial} $ink={v.ink}>{r.detail}</LineSubtitle>
                    </TextLine>
                  ) : undefined}
                </Texts>
              ) : (
                <Texts role="none">
                  {field ? <TitleEdit role="none" style={{ h: m.line }}>{field}</TitleEdit> : <TitleText style={{ ...titleText, ...lower }}>{r.title}</TitleText>}
                  {when(r.hasSubtitle, <Subtitle $material={isOnMaterial} $ink={v.ink}>{r.subtitle}</Subtitle>)}
                </Texts>
              )}
              {isOnTitle ? undefined : when(r.hasBadge, <Badge role="none" $ink={v.ink}><BadgeText $ink={v.ink}>{r.badge}</BadgeText></Badge>)}
              {isOnTitle ? undefined : when(r.hasAccessory, <Accessory $material={isOnMaterial} $ink={v.ink} style={{ ...titleText, ...lower }}>{r.accessory}</Accessory>)}
            </Line>
          </Band>
        </Outer>
      </RowFrame>
    );
  };
  const edited = editing ? records[editIndex] : undefined;
  const editedRow = editing && edited ? {
    key: editing.item,
    content: drawRow(edited, { sel: edited.sel, band: edited.band, iconInk: edited.iconInk, ink: edited.ink, isDisabled: edited.sel === "off", drawingWindows: edited.drawingOnAccent ? "inactive" : "all" }, (
      <CellField
        key={editing.item}
        label={editing.label}
        text={editing.text}
        initialSelection={editing.initialSelection}
        error={editing.error}
        reasonAlign="start"
        isAway={isEditAway}
        isPreview={!!forced.forceState?.includes("focus")}
        metrics={m}
        height={Math.min(rowHeight - 4, m.line + 4)}
        testID={`${testID}-edit`}
        onChange={editing.onChange}
        onCommit={editing.onCommit}
        onCancel={editing.onCancel}
        onShow={showEdit}
        leaveRef={leaveEdit}
      />
    )),
  } : undefined;

  return (
    <Rows
      ref={s.wrapRef}
      // With a row selected in a look that shows the focus, no ring of the list's own, not even
      // the renderer's default (focus.ts, NO_FOCUS_RING); a cursor row off the selection keeps its.
      $form={isFramed ? "framed" : "plain"}
      $ring={isFramed ? undefined : menu?.isOpen || s.first !== null || (s.state.selected.size > 0 && selectionShowsFocus(look)) ? "quiet" : focusRing}
      style={sections && { h: framedHeight(framedTops(sections)) }}
      className={className}
      role="listbox"
      aria-label={label}
      aria-multiselectable={selectionMode === "multiple"}
      aria-activedescendant={s.first === null ? undefined : `${testID}-${s.first}`}
      testID={testID}
      focusable
      autoFocus={shouldAutoFocus}
      forceState={forced.forceState}
      // While a title is edited its field has the keys: a letter typed there selects no row. The controls of an
      // empty list keep theirs: the list would take their Space.
      // Return is not claimed: the default button's, or, with none, the list's (`onUnusedKey`).
      keys={editing ? EDITING_KEYS : hasEmptyContent ? (menu ? MENU_KEYS : undefined)
        : menu ? KEYS_WITH_MENU : SELECTABLE_KEYS}
      onKeyDown={onKey}
      onUnusedKey={editing || hasEmptyContent ? undefined : s.onUnusedKey}
      // Its own focus or that of what is in it: the field of an edit gives it back without the
      // selection ever changing its color.
      onFocusWithin={s.setFocused}
      onFocus={(e) => {
        onEditFocus();
        s.arrive(e);
      }}
    >
      <Body ref={s.bodyRef} $framed={isFramed} $width={hasPaneMargin ? "pane" : "box"} measure role="none">
        {hasEmptyContent ? (
          <EmptyContent holder={s.wrapRef} shouldBounce={shouldBounce}>{emptyContent}</EmptyContent>
        ) : items.length === 0 ? (
          <EmptyContent holder={s.wrapRef} shouldBounce={shouldBounce}><Empty $material={isOnMaterial} testID={`${testID}-empty`}>{emptyText}</Empty></EmptyContent>
        ) : isFramed ? (
          <ListFramedRows
            sections={sections!}
            records={records}
            shownRow={shown}
            shouldBounce={shouldBounce}
            listRef={s.listRef}
            testID={testID}
            rowTestID={rowTestID ?? testID}
            onPress={(key, mods) => s.live.current(key, mods)}
            onOpen={onOpen}
            onMenu={menu && ((key, at) => menu.onPress(key, at))}
          />
        ) : (
          <CutNames isEnabled={titleCut === "middle"} testID={testID}>
            <Scroller
              // A template writes its row once: another form of a sidebar's row is another list.
              key={isSidebarRow ? `${rowHeight}-${isPlain}` : "rows"}
              items={records}
              keyField="key"
              rowHeight={rowHeight}
              listRef={s.listRef}
              initialScroll={shown !== undefined ? { row: shown } : undefined}
              $bounce={shouldBounce}
              $fade={isInSidebar}
              $reaching={hasPaneMargin}
              style={isInSidebar ? sidebarEnds : undefined}
              testID={`${testID}-list`}
              onVisibleRange={onEditRange}
              onOfferStart={onOfferStart}
              onOfferEnd={onOfferEnd}
              reactRow={editedRow}
              row={(r) => drawRow(r as unknown as ListRecord, {
                sel: r.sel.is(...SELS), band: r.band.is("even", "odd"), iconInk: r.iconInk.is(...ICON_INKS), ink: r.ink.is(...ROW_INKS), isDisabled: r.sel.eq("off"), drawingWindows: r.drawingOnAccent.not().map({ true: "all", false: "inactive" }),
              })}
            />
          </CutNames>
        )}
      </Body>
    </Rows>
  );
};
