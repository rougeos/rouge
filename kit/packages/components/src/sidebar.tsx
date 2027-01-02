// The sidebar (a source list): sections under headers, rows with an icon, a label that
// truncates, an optional count, trailing actions, and disclosure for nested rows. One row is
// selected; the keyboard moves the selection as AppKit's outline view does.
//
// The icons start where the section titles do, with no column kept for disclosure (the owner,
// 2026-12-16). A row that expands has a chevron button, shown while the pointer is over the row
// or while the row is the keyboard's (the row reveals it, `reveal`; a hover exception the owner
// made the same day): after the label by default (before the count and the actions, which keep
// their columns), or in the icon's place (`chevron="icon"`, put
// to the owner in a compare entry). It points to the end when collapsed and down when expanded,
// at once (no motion), and toggles the row without selecting it.
//
// Measured on macOS 27 in the test VM (AppKit's source list and Finder): rows of 24, 32 and 40 pt
// for the small, medium and large sidebar sizes; nested rows indented 13 pt per level; the
// selection inset 10 pt from both edges of the sidebar and as tall as the row; the selection a
// gray when the list does not have the focus (white at 17% in dark, black at 8% in light) and
// fainter in an inactive window; header rows 19 pt with 13 pt above each. Ours: the default row
// of 28 pt with a 22 pt icon column, 3 pt inside the selection and a 13 pt label, as the
// reference app's; the selection a neutral fill whether the list has the focus or not (the
// macOS look, the accent while focused, is the `accent` look, put to the owner in a compare
// entry); the header in the 13 pt label size, semibold and secondary, at the bottom of its row.
//
// Built on the template list: the row is written once and the core builds it for every record,
// so a long sidebar scrolls with no JavaScript work. Selection, expansion and the trailing
// actions' visibility are record fields; a change splices the records that changed.
//
// Keys (the list has the focus): Up and Down move the selection, Home and End go to the first and
// last rows, typing selects the next row whose label starts with what was typed. The end
// direction (Right while text runs left to right) expands a collapsed row or goes to its first
// child; the start direction collapses an expanded row or goes to its parent.
//
// Inside a ContextMenu whose entries are made for the rows, the menu is about a row (row-menu.ts,
// as in Table). A row that opens nothing (`isOpenable: false`) is never selected, but the keyboard
// stops on it, so that its menu can be asked for without a pointer: the ring goes there alone and
// the selection stays where it was.
//
// With no row selected (none matches, or its row is folded away) the keyboard stands on the first
// row that can be chosen: that row draws the ring, and Down, Return or Space choose it (T2560).
//
// A row can have a picture in its icon's place (T372; owner, 2026-12-31: "I still want the color
// icons like before, and the separations"): its icon in white on a tile of a color (`tile`), or a
// person's initials on a disc (`initials`). A sidebar with such a row gives every row's picture the
// same wider column. A section can stand apart from the one before it (`isApart`): a gap of 12 pt.
// A sidebar that uses none of the three is drawn as without them.
//
// A row with a `tooltip` shows it as the pointer rests on the row (sidebar-tooltip.tsx), and a screen
// reader has it as the row's description.
//
// With `onReorder`, a movable row is dragged into another place in its section, or moved there by
// Option-Up and Option-Down (Alt) on the keyboard's row (T2060). Nothing of the keys is drawn.
import type { Icon as IconData } from "@rouge-kit/icons";
import { chevronDown, chevronRight } from "@rouge-kit/icons";
import { native, TemplateList, when, type HostNode, type KeyDownEvent, type ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useCallback, useContext, useEffect, useMemo, useRef, useState, type FC } from "react";
import { useForced, type ForcedState } from "./preview.tsx";
import { MENU_KEY, useRowMenu } from "./row-menu.ts";
import { useKeepInView } from "./selectable.ts";
import { useOnMaterial } from "./material-context.ts";
import { Spinner } from "./spinner.tsx";
import { ROW_INKS, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "./selection-look.ts";
import { useSidebarEnds } from "./sidebar-ends.ts";
import { useSidebarTooltip } from "./sidebar-tooltip.tsx";
import { PaneMarginContext } from "./window-context.ts";
import { currentLanguage, t, useLocale, type Text } from "@rouge-kit/intl";

//
// Types.
//

/** The color of the tile under a row's icon: the app icons' hues. */
export type SidebarHue = (typeof HUES)[number];

export interface SidebarItem {
  readonly id: string;
  readonly label: Text;
  readonly icon?: IconData;
  /** The icon in white, filled where it has a filled form, on a tile of this color. */
  readonly tile?: SidebarHue;
  /** A person's row: their initials on a disc, in the icon's place. */
  readonly initials?: string;
  /** A count or short text at the end of the row (unread messages, items). A count stays. A word
   *  (anything not written in digits) is drawn only where it fits whole beside the whole name; it is
   *  in the row's name for a screen reader either way (T1974). */
  readonly badge?: string | number;
  /** A shorter word badge, drawn where the whole `badge` does not fit whole beside the name and this
   *  one does (T2631). A screen reader is told the whole one, or `badgeLabel`, at any width. Without a
   *  `badge`, or beside a count, it means nothing. */
  readonly shortBadge?: string;
  /** What the badge says to a screen reader: announced after the label ("Disk 2"), in the row's name
   *  and its disclosure button's. Without it a word is announced as it is and a count not at all. */
  readonly badgeLabel?: Text;
  /** What more there is to say of the row ("This disk is not connected"): a tooltip as the pointer
   *  rests on it, not over its actions, and the row's description to a screen reader, never part of
   *  its name. Where the name is drawn cut, the tooltip says the name before it. The keyboard alone
   *  shows none, as with every tooltip. */
  readonly tooltip?: Text;
  readonly children?: SidebarItem[];
  /** A disabled row: dimmed, never selected, no menu, and the keyboard passes it over. */
  readonly isDisabled?: boolean;
  /** A first-level row that can be dragged into another place in its section, and another before it,
   *  in a sidebar with `onReorder`. Its children move with it. */
  readonly isMovable?: boolean;
  /** `false` for a row that opens nothing for now (a disk that is away): dimmed and never selected,
   *  but it has its menu and its actions, and the keyboard stops on it. A screen reader is not
   *  told that it opens nothing: `tooltip` (or `badgeLabel`) is what says why, and without one
   *  nothing does. */
  readonly isOpenable?: boolean;
  /** Which of the sidebar's `actions` this row offers (all of them when not given). */
  readonly actions?: string[];
  /** The one of them that is at work: a spinner stands in its button, which takes no press. */
  readonly busyAction?: string;
}

export interface SidebarSection {
  readonly id: string;
  /** The header; a section without one follows the previous section directly. */
  readonly title?: Text;
  /** Stands apart from the section before it: a gap over it. */
  readonly isApart?: boolean;
  readonly items: SidebarItem[];
}

export interface SidebarAction {
  readonly id: string;
  /** Announced; the button draws only its icon. An action that several rows offer is named for each
   *  by a function, so that a person who goes by buttons hears which row it is for
   *  (``(item) => t`Eject ${item.label}` ``). */
  readonly label: Text | ((item: SidebarItem) => Text);
  readonly icon: IconData;
}

export type SidebarRowHeight = 24 | 28 | 32;

type Depth = (typeof DEPTHS)[number];
type Fit = (typeof FITS)[number];
/** How a row is drawn: its fill and its ring, in one field, since a template lets one prop of a
 *  component depend on the record. `Keys`: the ring while the sidebar has the keyboard's focus;
 *  `Menu`: the ring while a menu about the row is open, however it was asked for. */
type Tone = (typeof TONES)[number];
type Cell = (typeof CELLS)[number];

/** A row's record, for the template list. An absent value is `null`, as a record carries it. */
interface Rec {
  key: string;
  isHeader: boolean;
  isItem: boolean;
  /** The gap over a section that stands apart. */
  isGap: boolean;
  hasTile: boolean;
  hue: SidebarHue;
  initials: string;
  hasInitials: boolean;
  /** Neither a tile nor initials: the icon alone. */
  isPlain: boolean;
  /** The picture's column: wider in a sidebar with a tile or initials; dim on a row that opens nothing. */
  cell: Cell;
  label: string;
  /** The row's accessible name: the label, and what the badge says. */
  name: string;
  /** The row's `tooltip`; a row without one sends no field. */
  description: string | undefined;
  glyph: IconData | null;
  badge: string;
  /** A badge that is a number: it never gives way. */
  hasCount: boolean;
  /** A badge in words, with no shorter one: it is left out where it does not fit whole beside the name
   *  (T1974). */
  hasWord: boolean;
  /** A badge in words with a shorter one to draw where it does not fit (`shortBadge`, or empty). */
  hasPair: boolean;
  shortBadge: string;
  /** How the name takes its room: `grow`, all that is left; `word`, its own width, beside a word;
   *  `pair`, its own width, beside a word and its shorter one. */
  fit: Fit;
  depth: Depth;
  isExpandable: boolean;
  /** For dragging rows into another order: the first-level row it moves with, its section (none for a
   *  heading), and whether that row moves. */
  block: string;
  group: string;
  isMovable: boolean;
  /** Has an icon and does not expand: its icon stays put (`chevron="icon"`). */
  hasLeafIcon: boolean;
  /** Null for a row that does not expand (a leaf). */
  isExpanded: boolean | null;
  chevron: IconData;
  /** The disclosure button's name: expand or collapse. */
  disclose: string;
  isSelected: boolean;
  tone: Tone;
  /** Opens nothing (`isOpenable: false`): its icon and label are dimmed. */
  isShut: boolean;
  /** The ink of the count and the actions on a selection drawn in the accent. */
  ink: RowInk;
  hasAction0: boolean;
  hasAction1: boolean;
  hasAction2: boolean;
  hasAction3: boolean;
  /** The action is at work (`busyAction`): its button has a spinner, and `hasAction` is false. */
  hasBusy0: boolean;
  hasBusy1: boolean;
  hasBusy2: boolean;
  hasBusy3: boolean;
  /** Each action's accessible name on this row; empty where the row does not offer it. */
  actionName0: string;
  actionName1: string;
  actionName2: string;
  actionName3: string;
}

interface Flat { key: string; item?: SidebarItem; title?: string; isGap?: boolean; depth: number; parent: string | null; top?: SidebarItem; section: string }

//
// Constants.
//

/** The theme's --sidebar-row-height. */
export const SIDEBAR_ROW_HEIGHT: SidebarRowHeight = 28;
/** Nested rows step in this far per level (AppKit's outline view: 13 pt, measured). */
const INDENT = 13;
const HUES = ["red", "orange", "amber", "green", "sea", "cyan", "sky", "blue", "indigo", "violet", "pink", "silver", "graphite"] as const;
const CELLS = ["icon", "iconDim", "picture", "pictureDim"] as const;
const TYPEAHEAD_MS = 1000;
const FITS = ["grow", "word", "pair"] as const;
/** A badge written in digits, with the marks a formatted count has ("1,204", "99+"). */
const COUNT = /^\p{Nd}[\p{Nd}.,\s]*\+?$/u;
const DEPTHS = ["d0", "d1", "d2", "d3", "d4"] as const;
const TONES = ["rest", "restKeys", "restMenu", "selected", "selectedKeys", "focused", "tint", "tintKeys", "disabled"] as const;
// The room a menu about no row keeps from the list's start when the keyboard asks for it.
const BLANK_INSET = 10;

const ICON = { w: 16, h: 16, shrink: 0 } as const;
const SMALL = { w: 12, h: 12, shrink: 0 } as const;
const TILE_ICON = { w: 14, h: 14, shrink: 0 } as const;
const ACTION_ICON = { w: 14, h: 14, shrink: 0 } as const;
// The list on the content panel's lines (T167, T176, T298). Its room above its first row: none, so
// the first section's title starts on the list's top edge, the panel's top line (the owner,
// 2026-12-22: "Let's do 0 for now"; it was 4). Measured against that line: the title's letters
// 6.5 pt below it. `topInset` is the exception. Its other ends are in sidebar-ends.ts.
const TOP_INSET = 0;

function flatten(sections: readonly SidebarSection[], open: ReadonlySet<string>): Flat[] {
  const out: Flat[] = [];
  const walk = (items: readonly SidebarItem[], depth: number, parent: string | null, section: string, above?: SidebarItem) => {
    for (const it of items) {
      const top = above ?? it;
      out.push({ key: it.id, item: it, depth, parent, top, section });
      if (it.children?.length && open.has(it.id)) walk(it.children, depth + 1, it.id, section, top);
    }
  };
  for (const s of sections) {
    if (s.isApart && out.length) out.push({ key: `gap:${s.id}`, isGap: true, depth: 0, parent: null, section: "" });
    if (s.title) out.push({ key: `section:${s.id}`, title: String(s.title), depth: 0, parent: null, section: "" });
    walk(s.items, 0, null, s.id);
  }
  return out;
}

// Where each first-level row is in its section, for what a screen reader is told after a move.
const placesOf = (sections: readonly SidebarSection[]) =>
  new Map(sections.flatMap((s) => s.items.map((it, i) => [it.id, { name: String(it.label), at: i + 1, of: s.items.length }] as const)));

// A secondary press that opens nothing, and that nothing around it hears (a section's heading).
const noMenu = () => {};

//
// Props.
//

export interface SidebarProps {
  /** The list's accessible name. */
  readonly label: Text;
  readonly sections: SidebarSection[];
  /** The selected row's id (controlled); `null` for none. */
  readonly selected?: string | null;
  readonly defaultSelected?: string | null;
  /** The ids of the expanded rows (controlled). */
  readonly expanded?: readonly string[];
  readonly defaultExpanded?: readonly string[];
  /** Trailing icon buttons. Fixed for the sidebar's life (the row is written once). */
  readonly actions?: SidebarAction[];
  /** Where the actions show: on every row, or only on the selected row. Never on hover. */
  readonly actionsShown?: "always" | "selected";
  /** The row height: the theme's --sidebar-row-height (28) until the owner picks. */
  readonly rowHeight?: SidebarRowHeight;
  /** `fill`: a neutral selection, focused or not (the reference's). `accent`: the accent while the
   *  list has the focus, as macOS draws a source list, under the accent's ink (`accent-ink`, chosen
   *  by contrast); `tint` (selection-look.ts).
   *  A SelectionLookContext above sets it for every sidebar inside. */
  readonly look?: SelectionLook;
  /** When its rows fit, a drag still stretches the sidebar and springs it back (`bounce-always-y` on
   *  its rows). On by default: a sidebar answers a drag whether or not it has more rows than fit,
   *  as a source list does on macOS. */
  readonly shouldBounce?: boolean;
  /** Where a row that expands shows its chevron, when the row is hovered or the keyboard's: at
   *  the row's end (the default), or in the icon's place. */
  readonly chevron?: "end" | "icon";
  /** The room above the first row, inside the list, in points; none by default. For a sidebar whose
   *  first row is level with another list's first row (the Tasks app, T150), in place of a padding
   *  of the pane's, which would move the list and its fade off the content panel's top line. */
  readonly topInset?: number;
  /** Where the list starts scrolled to when it first appears (`"start"`, `"end"`, a row's key);
   *  read once. */
  readonly initialScroll?: ScrollPlace;
  readonly className?: string;
  readonly testID?: string;
  /** Previews only: `focus` draws the list as keyboard-focused. */
  readonly forceState?: readonly ForcedState[];
  /** Previews only: draw the chevrons as shown (as with the pointer over every row). */
  readonly shouldRevealChevrons?: boolean;
  readonly onSelect?: (id: string) => void;
  /** The row that is selected already was pressed on purpose: by the pointer (on the row, not on its
   *  chevron or an action, and not a drag), by Return or Space, or by assistive technology's press.
   *  For a way back to the top of a section, as on a Mac. A double press calls it once, or not at all
   *  when its first press selected the row. Arrows, typing, the focus, a secondary press and a
   *  selection the app sets call nothing. With it, Return is the sidebar's while it has the focus on
   *  the selected row, not the window's default button's. */
  readonly onPressSelected?: (id: string) => void;
  readonly onExpandedChange?: (ids: string[]) => void;
  readonly onAction?: (row: string, action: string) => void;
  /** With it, a first-level row with `isMovable` is dragged into another place among its section's
   *  movable rows: `before` the row with that id, or after the last of them (`null`). The app gives the
   *  sections in the new order. Option-Up and Option-Down on a movable row that has the keyboard ask
   *  for the place above or below in the same way, and nothing at the ends; the selection stays. A
   *  screen reader is told the new place. The app adds no menu items for it. */
  readonly onReorder?: (id: string, before: string | null) => void;
}

//
// Style.
//

// The sidebar takes the focus as a whole; its ring is drawn on the row the keyboard is on (focus.ts,
// ROW_FOCUS_RING), never around the sidebar: a ring around it shows at the divider's edge alone and
// reads as the divider's. With a row selected in a look that shows the focus by itself, it draws
// none at all (`quiet`; focus.ts, NO_FOCUS_RING), nor of its own while the keyboard stands on a row
// that is not selected. With no row to stand on, the ring is
// inside the sidebar's edge, on all four sides (`empty`).
const List = tiwi.view`
  group
  flex
  flex-col
  min-h-0
  grow
  rounded-lg
  corner-continuous

  ${{
    quiet: "outline-none",
    empty: `
      focus-visible:ring-2
      ring-focus-ring
      ring-inset
    `,
  }}
`;

// The rows fade toward the list's top and bottom instead of meeting a hard edge, in every sidebar
// (the owner, 2026-12-22, T539: "we should scrollfade in all sidebars"; packages/style/README.md,
// "Scroll fade"). Its insets are the component's (`insets`).
const Rows = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
  scroll-fade

  ${{
    bounce: "bounce-always-y",
    // In a split view the rows end where the pane's divider begins; the list goes on over it to the
    // pane's end, where its scroll bar is.
    reaching: `
      pe-2.5
      -me-2.5
      w-auto
    `,
  }}
`;

const RowBox = tiwi.view`
  w-full
`;

// What a screen reader is told and nothing shows.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

// Behind the dragged row's copy: the row's pill, raised over the list.
const Lift = tiwi.view`
  h-full
  mx-2.5
  rounded-md
  corner-continuous
  bg-surface-2
  shadow-md
`;

// The row is the list's full width; the selection is inset 10 pt from each edge (measured).
const Outer = tiwi.view`
  flex
  flex-row
  ps-2.5
  w-full

  ${{
    end: {
      own: "pe-2.5",
      pane: "pe-0",
    },
  }}
`;

const Pill = tiwi.view`
  group
  flex
  flex-row
  items-center
  grow
  min-w-0
  h-full
  px-0.75
  rounded-md
  corner-continuous
  text-xs

  ${{
    // In a window behind another every name and icon is in the second gray, as the window's title
    // is (owner, 2026-12-26, T862).
    behind: {
      chrome: "inactive:text-secondary",
      material: "inactive:text-secondary-material",
    },
    tone: {
      // A resting row is the primary ink, as a selected one: the fill alone marks the selection
      // (owner, T285: fewer shades of gray in the sidebar).
      rest: "text-primary",
      // A row that is not selected has a ring in two cases: it opens nothing and the keyboard
      // stands on it, or an open menu is about it (focus.ts, ROW_MENU_RING).
      restKeys: `
        text-primary
        group-focus-visible:ring-2
        ring-focus-ring
        ring-inset
      `,
      restMenu: `
        text-primary
        ring-2
        ring-focus-ring
        ring-inset
      `,
      selected: `
        text-primary
        bg-fill-3
        inactive:bg-fill-2
      `,
      // The selected row is the keyboard's: it draws the sidebar's ring (focus.ts, ROW_FOCUS_RING),
      // except in the accent, which shows the focus by itself (selection-look.ts,
      // selectionShowsFocus).
      selectedKeys: `
        text-primary
        bg-fill-3
        inactive:bg-fill-2
        group-focus-visible:ring-2
        ring-focus-ring
        ring-inset
      `,
      focused: `
        text-accent-ink
        bg-accent
        inactive:bg-fill-2
      `,
      tint: `
        text-primary
        bg-accent-tint
        inactive:bg-fill-2
      `,
      tintKeys: `
        text-primary
        bg-accent-tint
        inactive:bg-fill-2
        group-focus-visible:ring-2
        ring-focus-ring
        ring-inset
      `,
      disabled: `
        text-primary
        inactive:text-primary
        opacity-disabled
      `,
    },
  }}
`;

// Nested rows step in 13 pt per level (INDENT).
const Indent = tiwi.view`
  h-full
  shrink-0

  ${{
    depth: {
      d0: "w-0",
      d1: "w-[13px]",
      d2: "w-[26px]",
      d3: "w-[39px]",
      d4: "w-[52px]",
    },
  }}
`;

// The chevron in the icon's place (`chevron="icon"`): over the icon's column.
const OverIcon = tiwi.view`
  absolute
  inset-0
  items-center
  justify-center
`;

// `stack`: the column the chevron is laid over (`chevron="icon"`).
const IconCell = tiwi.view`
  w-[22px]
  h-full
  shrink-0
  items-center
  justify-center

  ${{
    // One field says both the column's width and whether the row opens nothing: a template's
    // element has one prop that depends on the record.
    cell: {
      icon: "",
      iconDim: "opacity-disabled",
      // A 20 pt tile with 4 pt on each side.
      picture: "w-[28px]",
      pictureDim: `
        w-[28px]
        opacity-disabled
      `,
    },
    stack: "relative",
  }}
`;

// The icon or picture as one element, for where a chevron takes its place.
const Picture = tiwi.view`
  items-center
  justify-center
`;

// A row's picture: the app icons' tiles (kit/design/app-icons.md), the same top-to-bottom gradients
// and our continuous corners. Fixed colors, not tokens: a tile keeps its color whatever the accent
// and the appearance, as an app icon does.
const Tile = tiwi.view`
  size-5
  shrink-0
  items-center
  justify-center
  rounded-[5px]
  corner-continuous
  bg-linear-to-b
  text-white

  ${{
    hue: {
      red: `
        from-[#F88344]
        to-[#D33A3C]
      `,
      orange: `
        from-[#FEB75E]
        to-[#EF6C05]
      `,
      amber: `
        from-[#FFD754]
        to-[#E39A01]
      `,
      green: `
        from-[#81E281]
        to-[#07A75D]
      `,
      sea: `
        from-[#6CD9AF]
        to-[#0C9C83]
      `,
      cyan: `
        from-[#60DDE2]
        to-[#029EB0]
      `,
      sky: `
        from-[#7BD9FE]
        to-[#0A9AD7]
      `,
      blue: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
      indigo: `
        from-[#828FFE]
        to-[#6047C8]
      `,
      violet: `
        from-[#B68EFE]
        to-[#8F45C0]
      `,
      pink: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      silver: `
        from-[#B9C0C8]
        to-[#7E858E]
      `,
      graphite: `
        from-[#5C6168]
        to-[#2A2E36]
      `,
    },
  }}
`;

const Disc = tiwi.view`
  size-5
  shrink-0
  items-center
  justify-center
  rounded-full
  bg-linear-to-b
  from-[#B9C0C8]
  to-[#7E858E]
`;

const Initials = tiwi.text`
  text-[9px]
  font-semibold
  text-white
`;

// The room over a section that stands apart (`isApart`).
const Gap = tiwi.view`
  w-full
  h-3
`;

const Label = tiwi.text`
  grow
  min-w-0
  truncate-fade
  ms-0.75

  ${{
    dim: "opacity-disabled",
  }}
`;

// The name and a word at the row's end share this; the actions and a count are outside it, so that
// they never leave the row. Beside a word it is one line high and wraps: a word that does not fit
// whole beside the whole name goes to a second line, which is clipped (T1974, the lean of the
// owner's question: how a word gives way is here alone).
const Middle = tiwi.view`
  flex
  flex-row
  grow
  min-w-0
  overflow-hidden

  ${{
    fit: {
      grow: `
        items-center
        h-full
      `,
      word: `
        flex-wrap
        h-4
      `,
      pair: "h-4",
    },
  }}
`;

// The name and its chevron. Beside a word its own width, so that the line breaks before the word.
const Name = tiwi.view`
  flex
  flex-row
  items-center
  min-w-0

  ${{
    fit: {
      grow: "grow",
      word: "shrink",
      pair: "shrink",
    },
  }}
`;

// Between a name and a word, so that the word is at the row's end.
const Room = tiwi.view`
  grow
`;

// The room left beside a name whose word has a shorter one (T2631), one line high, with two layers
// over each other. The whole word is in the first, as in `Middle`: it wraps out of sight where it does
// not fit. The second holds the shorter one two lines up, out of sight, unless the unseen copy of the
// whole word above it wraps and so takes those two lines.
const Slot = tiwi.view`
  relative
  grow
  min-w-0
  h-4
  overflow-hidden
`;

const Layer = tiwi.view`
  absolute
  inset-0
  flex
  flex-col
  overflow-hidden
`;

// A word at the end of a line that it leaves for the next where it does not fit whole.
const Line = tiwi.view`
  flex
  flex-row
  flex-wrap
  justify-end
  shrink-0

  ${{
    raised: "-mt-8",
  }}
`;

// Holds the first line, so that a word too long for it goes to the second.
const Strut = tiwi.view`
  w-0
  h-4
`;

// On the accent (the `accent` look, focused) the count and the actions take the row's ink.
const Badge = tiwi.text`
  shrink-0
  ms-1.5
  me-1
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
  }}
`;

const Action = tiwi.view`
  w-[22px]
  h-[22px]
  shrink-0
  items-center
  justify-center
  rounded-md
  corner-continuous
  text-secondary
  inactive:text-secondary
  active:bg-fill-3
  dark:active:bg-fill-4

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

// Around an action at work. Its button takes no press, so the press comes here and not to the row's
// pill, where it would be one on the row.
const Busy = tiwi.view`
  shrink-0
`;

const Header = tiwi.view`
  flex
  flex-row
  items-end
  w-full
  px-2.5
  pb-1
`;

const HeaderText = tiwi.text`
  grow
  min-w-0
  truncate-fade
  px-[6px]
  text-xs
  font-semibold
  text-secondary

  ${{
    material: `text-secondary-material`,
  }}
`;

//
// Component.
//

export const Sidebar: FC<SidebarProps> = props => {
  const {
    label, sections, selected: selectedProp, defaultSelected = null, expanded: expandedProp, defaultExpanded = [], actions = [],
    actionsShown = "selected", rowHeight = SIDEBAR_ROW_HEIGHT, look: ownLook = "fill", shouldBounce = true, chevron: chevronAt = "end",
    topInset = TOP_INSET, initialScroll, className, testID = "sidebar", forceState, shouldRevealChevrons = false,
    onSelect, onPressSelected, onExpandedChange, onAction, onReorder,
  } = props;
  const forced = useForced(forceState);
  const [selOwn, setSelOwn] = useState<string | null>(defaultSelected);
  const [openOwn, setOpenOwn] = useState<readonly string[]>(defaultExpanded);
  const [isFocusedOwn, setIsFocused] = useState(false);
  const isPreview = useFocusPreview();
  const look = useSelectionLook(ownLook, "sidebar");
  const isOnMaterial = useOnMaterial();
  const sel = selectedProp !== undefined ? selectedProp : selOwn;
  const openIds = expandedProp ?? openOwn;
  const open = useMemo(() => new Set(openIds), [openIds]);
  // The rows hold finished text: in another language they are made again.
  const { language } = useLocale();
  const flat = useMemo(() => flatten(sections, open), [sections, open, language]);
  const order = useMemo(() => flat.filter((f) => f.item).map((f) => f.key), [flat]);
  const disabled = useMemo(() => new Set(flat.filter((f) => f.item?.isDisabled).map((f) => f.key)), [flat]);
  const shut = useMemo(() => new Set(flat.filter((f) => f.item?.isOpenable === false).map((f) => f.key)), [flat]);
  // Where the keyboard's ring is when it is not on the selection: on a row that opens nothing.
  const [away, setAway] = useState<string | null>(null);
  const ringRow = away !== null && shut.has(away) && !disabled.has(away) ? away : null;
  const cursor = ringRow ?? sel;
  // With no row selected, the row the keys moved (Option-Up, Option-Down) keeps the keyboard.
  const [stood, setStood] = useState<string | null>(null);
  const first = useMemo(() => {
    const canStand = (id: string) => !disabled.has(id) && !shut.has(id);
    return stood !== null && order.includes(stood) && canStand(stood) ? stood : order.find(canStand) ?? null;
  }, [stood, order, disabled, shut]);
  const isUnplaced = ringRow === null && (sel === null || !order.includes(sel) || disabled.has(sel));
  // The row the keyboard is on: the cursor's, or the first one while the cursor has no row.
  const spot = isUnplaced ? first : cursor;
  // Whether Return and Space are for the selected row, the one the keyboard is on.
  const canPressSelected = onPressSelected !== undefined && !isUnplaced && ringRow === null;

  const listRef = useRef<HostNode>(null);
  const wrapRef = useRef<HostNode>(null);
  // Keeps a row in view after the keyboard moved to it, in the frame that draws the move.
  const keep = useKeepInView(listRef);
  // The row that may be about to move (below).
  const moving = useRef<string | null>(null);
  const menu = useRowMenu({
    order, disabled, cursor,
    // What the menu key is about: the row the ring is on. A ring on the first row for want of a
    // selection is not one: the menu is then about no row (T2060).
    selected: new Set(cursor === null || disabled.has(cursor) ? [] : [cursor]),
    elementOf: (row) => `${testID}-${row}`,
    isFocused: isFocusedOwn,
    holder: wrapRef,
    keep,
    // Closed with nothing chosen, or not opened at all: the row is not about to be moved.
    onNothingChosen: () => {
      moving.current = null;
    },
    blankPlace: () => {
      const r = wrapRef.current ? native.rect(wrapRef.current) : undefined;
      return r ? [r[0] + BLANK_INSET, r[1] + topInset] : undefined;
    },
  });
  const isFocused = (menu ? menu.isFocused : isFocusedOwn) || !!forced.forceState?.includes("focus") || isPreview;
  // A row the user moved, or may move from its menu: once it has another place, a screen reader is
  // told which, once.
  const places = useRef(placesOf(sections));
  const [said, setSaid] = useState<{ readonly text: string; readonly turn: number; readonly language: string } | undefined>(undefined);
  useEffect(() => {
    const key = moving.current;
    const was = key === null ? undefined : places.current.get(key);
    places.current = placesOf(sections);
    const is = key === null ? undefined : places.current.get(key);
    if (onReorder && was && is && was.at !== is.at) {
      moving.current = null;
      setSaid((old) => ({ text: t.string`${is.name}, ${is.at} of ${is.of}`, turn: (old?.turn ?? 0) + 1, language: currentLanguage() }));
    }
  }, [sections]);
  // The one row an open menu is about, when the selection does not show it.
  const outlined = menu?.only === sel ? null : menu?.only ?? null;
  // The ring goes back to the selection when the app selects another row, when its row goes or
  // opens again, and when the sidebar gets back a focus it had lost. A menu takes the focus and
  // gives it back: that is no loss.
  const isLeft = useRef(false);
  useEffect(() => {
    setAway(null);
    setStood(null);
  }, [sel]);
  useEffect(() => {
    if (away !== null && ringRow === null) {
      setAway(null);
    }
  }, [away, ringRow]);

  // The accent is the mark of the keyboard: while the ring stands on another row, the selected one
  // is drawn as in a sidebar without the focus.
  const hasAccent = look === "accent" && isFocused && ringRow === null;
  const hasPictures = useMemo(() => flat.some((f) => f.item?.tile != null || f.item?.initials != null), [flat]);
  const cache = useRef(new Map<string, Rec>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, Rec>();
    const out = flat.map((f) => {
      const it = f.item;
      const isSel = !!it && it.id === sel;
      // Rows are data the core draws: their text is made now (formatting in the core is a later stage).
      const hasBadge = it?.badge != null && it.badge !== "";
      const badge = hasBadge ? String(it.badge) : "";
      const isWord = hasBadge && typeof it.badge === "string" && !COUNT.test(badge);
      const shortBadge = isWord ? it.shortBadge ?? "" : "";
      const hasPair = shortBadge !== "";
      const said = hasBadge ? it.badgeLabel ?? (isWord ? badge : undefined) : undefined;
      const name = said !== undefined ? `${it!.label}, ${said}` : String(it?.label ?? "");
      const acts = actions.map((a) => !!it && !it.isDisabled && (actionsShown === "always" || isSel) && (!it.actions || it.actions.includes(a.id)));
      const actionName = (i: number): string => {
        if (!it || !acts[i]) return "";
        const { label: named } = actions[i]!;
        return String(typeof named === "function" ? named(it) : named);
      };
      const busy = actions.map((a, i) => !!acts[i] && it?.busyAction === a.id);
      // The ring the row would have: the menu's on the row it is about, else the keyboard's on the
      // row it stands on. While a menu is open there is no other.
      const isMenuRow = f.key === outlined;
      const isRinged = !menu?.isOpen && !!it && it.id === spot;
      const tone: Tone = it?.isDisabled ? "disabled"
        : !isSel ? (isMenuRow ? "restMenu" : isRinged ? "restKeys" : "rest")
        : hasAccent ? "focused"
        : look === "tint" ? (isRinged ? "tintKeys" : "tint")
        : isRinged ? "selectedKeys" : "selected";
      const made: Rec = {
        key: f.key, isHeader: !it && !f.isGap, isItem: !!it, isGap: !!f.isGap,
        hasTile: it?.tile != null && it.initials == null, hue: it?.tile ?? "silver", initials: it?.initials ?? "", hasInitials: it?.initials != null,
        isPlain: it?.tile == null && it?.initials == null, cell: `${hasPictures ? "picture" : "icon"}${it?.isOpenable === false && !it.isDisabled ? "Dim" : ""}` as Cell, label: String(it?.label ?? f.title ?? ""), name,
        description: it?.tooltip === undefined ? undefined : String(it.tooltip), glyph: it?.icon ?? null,
        badge, hasCount: hasBadge && !isWord, hasWord: isWord && !hasPair, hasPair, shortBadge,
        fit: hasPair ? "pair" : isWord ? "word" : "grow",
        block: f.top?.id ?? f.key, group: f.section, isMovable: !!f.top?.isMovable && !f.top.isDisabled,
        depth: DEPTHS[Math.min(f.depth, 4)]!, isExpandable: !!it?.children?.length, hasLeafIcon: !it?.children?.length,
        isExpanded: it?.children?.length ? open.has(it.id) : null,
        chevron: it && open.has(it.id) ? chevronDown : chevronRight,
        disclose: it && open.has(it.id) ? t.string`Collapse ${name}` : t.string`Expand ${name}`, isSelected: isSel,
        tone,
        isShut: it?.isOpenable === false && !it.isDisabled,
        ink: !it || !isSel ? "none" : look === "tint" ? "primary" : hasAccent ? "contrast" : "none",
        hasAction0: !!acts[0] && !busy[0], hasAction1: !!acts[1] && !busy[1], hasAction2: !!acts[2] && !busy[2], hasAction3: !!acts[3] && !busy[3],
        hasBusy0: !!busy[0], hasBusy1: !!busy[1], hasBusy2: !!busy[2], hasBusy3: !!busy[3],
        actionName0: actionName(0), actionName1: actionName(1), actionName2: actionName(2), actionName3: actionName(3),
      };
      // An app may write its actions or sections anew at each render. A record equal to the one the
      // core has is kept, and is not sent again (as the List's).
      const old = cache.current.get(f.key);
      const rec = old && (Object.keys(made) as (keyof Rec)[]).every((k) => Object.is(old[k], made[k])) ? old : made;
      next.set(f.key, rec);
      return rec;
    });
    cache.current = next;
    return out;
  }, [flat, sel, spot, open, actions, actionsShown, look, hasAccent, hasPictures, menu?.isOpen, outlined, language]);

  // Only a sidebar with a tooltip to show listens for the pointer.
  const hasTooltips = useMemo(() => flat.some((f) => f.item?.tooltip !== undefined), [flat]);
  const hasPaneMargin = useContext(PaneMarginContext);
  const tooltip = useSidebarTooltip({
    list: listRef, holder: wrapRef, hasPaneMargin, rowHeight, topInset, isOff: !!menu?.isOpen, testID,
    rowAt: (index) => {
      const f = flat[index];
      const it = f?.item;
      const row = records[index];
      return it?.tooltip === undefined || !row ? undefined : {
        key: row.key, name: row.label, tooltip: String(it.tooltip), indent: Math.min(f!.depth, 4) * INDENT,
        buttons: [row.hasAction0, row.hasAction1, row.hasAction2, row.hasAction3, row.hasBusy0, row.hasBusy1, row.hasBusy2, row.hasBusy3].filter(Boolean).length,
      };
    },
  });

  // The template's handlers are captured once; they reach the current state through this.
  const live = useRef({
    press: (_k: string, _isAgainOk: boolean) => {}, toggle: (_k: string) => {}, action: (_k: string, _a: string) => {},
    menu: (_k: string, _at: { x: number; y: number }) => {},
  });

  const setOpen = useCallback((ids: string[]) => {
    if (expandedProp === undefined) setOpenOwn(ids);
    onExpandedChange?.(ids);
  }, [expandedProp, onExpandedChange]);
  const select = (key: string) => {
    if (key === sel) return;
    if (selectedProp === undefined) setSelOwn(key);
    onSelect?.(key);
  };
  const toggle = (key: string, isOpening?: boolean) => {
    const isOpenNow = open.has(key);
    const shouldOpen = isOpening ?? !isOpenNow;
    if (shouldOpen === isOpenNow) return;
    setOpen(shouldOpen ? [...openIds, key] : openIds.filter((k) => k !== key));
    // A collapsed parent takes the selection of a row hidden inside it, if it can be selected.
    if (!shouldOpen && sel && !disabled.has(key) && !shut.has(key) && isInside(sel, key)) select(key);
  };
  const isInside = (id: string, ancestor: string): boolean => {
    const find = (items: readonly SidebarItem[], isWithin: boolean): boolean =>
      items.some((i) => (isWithin && i.id === id) || (i.children ? find(i.children, isWithin || i.id === ancestor) : false));
    return sections.some((s) => find(s.items, false));
  };
  // Brings the row chosen wholly into view, clear of the fade (T372). The first and the last row
  // take the list to its very end, where there is none.
  const reveal = (key: string) => {
    const rows = flat.filter((f) => f.item);
    keep(key, key === rows[0]?.key ? "start" : key === rows[rows.length - 1]?.key ? "end" : undefined);
  };
  live.current = {
    // `isAgainOk`: a press on the row itself, the first of a run of quick ones.
    press: (k, isAgainOk) => {
      tooltip.hide();
      if (!disabled.has(k) && !shut.has(k)) {
        setAway(null);
        if (k !== sel) {
          select(k);
        } else if (isAgainOk) {
          onPressSelected?.(k);
        }
        reveal(k);
      }
      if (wrapRef.current) native.focus(wrapRef.current);
    },
    toggle: (k) => toggle(k),
    action: (k, a) => {
      tooltip.hide();
      onAction?.(k, a);
    },
    menu: (k, at) => {
      tooltip.hide();
      moving.current = k;
      menu?.onPress(k, at);
    },
  };

  const go = (key: string | undefined) => {
    if (!key) return;
    if (shut.has(key)) {
      setAway(key);
    } else {
      setAway(null);
      select(key);
    }
    reveal(key);
  };

  const typed = useRef({ text: "", at: 0 });
  const onKey = (e: KeyDownEvent) => {
    tooltip.hide();
    if (menu && e.key === MENU_KEY) {
      moving.current = cursor;
      menu.openForSelection();
      return;
    }
    // Option-Up and Option-Down move a movable row among its section's, as a drop does: it is not
    // chosen or opened by it. On any other row they are the arrows.
    if (onReorder && e.alt && !e.shift && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      const movable = flat.filter((f) => f.depth === 0 && f.item?.isMovable && !f.item.isDisabled);
      const row = movable.find((f) => f.key === spot);
      if (row) {
        const peers = movable.filter((f) => f.section === row.section);
        const at = peers.indexOf(row);
        const to = at + (e.key === "ArrowUp" ? -1 : 1);
        keep(row.key);
        if (to < 0 || to >= peers.length) return;
        moving.current = row.key;
        if (isUnplaced) setStood(row.key);
        // Before the row above, or before the one after the row below.
        onReorder(row.key, peers[e.key === "ArrowUp" ? to : to + 1]?.key ?? null);
        return;
      }
    }
    const rows = flat.filter((f) => f.item && !f.item.isDisabled);
    if (!rows.length) return;
    const at = rows.findIndex((f) => f.key === cursor);
    const cur = at >= 0 ? rows[at]! : undefined;
    // A space that does not go on a typed name chooses the row the keyboard came to; Return does where
    // no default button takes it (`onUnusedKey`).
    const isSpace = e.key === " " && Date.now() - typed.current.at >= TYPEAHEAD_MS;
    if (isUnplaced && first !== null && isSpace) return go(first);
    if (canPressSelected && (e.key === "Enter" || isSpace)) {
      keep(sel!);
      // A held key presses once.
      if (!e.repeat) onPressSelected!(sel!);
      return;
    }
    switch (e.key) {
      case "ArrowDown": return go(isUnplaced && first !== null ? first : rows[at < 0 ? 0 : Math.min(rows.length - 1, at + 1)]!.key);
      case "ArrowUp": return go(rows[at < 0 ? rows.length - 1 : Math.max(0, at - 1)]!.key);
      case "Home": return go(rows[0]!.key);
      case "End": return go(rows[rows.length - 1]!.key);
      // The end and start directions: right and left while text runs left to right (D75).
      case "ArrowRight":
        if (!cur?.item?.children?.length) return;
        if (!open.has(cur.key)) return toggle(cur.key, true);
        return go(flat[flat.indexOf(cur) + 1]?.key);
      case "ArrowLeft":
        if (!cur) return;
        if (cur.item?.children?.length && open.has(cur.key)) return toggle(cur.key, false);
        return go(cur.parent ?? undefined);
    }
    if (e.key.length !== 1) return;
    // Typing selects the next row whose label starts with what was typed within a second.
    const now = Date.now();
    const ty = typed.current;
    ty.text = now - ty.at < TYPEAHEAD_MS ? ty.text + e.key.toLowerCase() : e.key.toLowerCase();
    ty.at = now;
    const from = at + (ty.text.length === 1 ? 1 : 0);
    const order = [...rows.slice(from), ...rows.slice(0, from)];
    go(order.find((f) => String(f.item!.label).toLowerCase().startsWith(ty.text))?.key);
  };

  // The list on the content panel's lines (T167, T176, T298; design/components.md, "Scroll edge
  // treatments"): its rows start on its top edge; the rest is every sidebar's (sidebar-ends.ts).
  const ends = useSidebarEnds();
  const insets = useMemo(() => ({ pt: topInset, ...ends }), [topInset, ends]);

  const n = Math.min(actions.length, 4);
  const acts = actions.slice(0, n);
  return (
    <List
      ref={wrapRef}
      $quiet={menu?.isOpen || (isUnplaced && first !== null) || (selectionShowsFocus(look) && flat.some((f) => f.item && f.item.id === sel))}
      $empty={first === null && ringRow === null}
      measure
      className={className}
      role="tree"
      aria-label={label}
      aria-activedescendant={spot !== null && (ringRow !== null || isUnplaced) ? `${testID}-${spot}` : undefined}
      testID={testID}
      focusable
      forceState={forced.forceState}
      // Return is the window's, but while there is a row here for it to press again.
      keys={["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End", "*", ...(canPressSelected ? ["Enter", " "] : isUnplaced && first !== null ? [" "] : []), ...(menu ? [MENU_KEY] : [])]}
      onKeyDown={onKey}
      onUnusedKey={e => {
        if (!isUnplaced || first === null || e.key !== "Enter" || e.cmd || e.ctrl) return false;
        if (!e.repeat) go(first);
        return true;
      }}
      onPointerMove={hasTooltips ? tooltip.move : undefined}
      onHoverChange={hasTooltips ? tooltip.hoverChange : undefined}
      onFocus={(e) => {
        setIsFocused(true);
        // The row the keyboard comes to may be scrolled out of sight (T2571). Above the first of all
        // is its section's title, which comes with the list's start.
        if (isUnplaced && first !== null && e.isFromKeyboard) {
          keep(first, first === flat.find((f) => f.item)?.key ? "start" : undefined);
        }
        if (isLeft.current) {
          isLeft.current = false;
          setAway(null);
          setStood(null);
        }
      }}
      onBlur={() => {
        setIsFocused(false);
        isLeft.current = !menu?.isOpen;
      }}
    >
      <Rows
        $bounce={shouldBounce}
        reorder={onReorder && {
          blockField: "block", groupField: "group", movableField: "isMovable",
          onReorder: (id, before) => {
            moving.current = id;
            onReorder(id, before);
          },
          lift: <Lift />,
        }}
        $reaching={hasPaneMargin}
        items={records}
        keyField="key"
        countedField="isItem"
        rowHeight={rowHeight}
        listRef={listRef}
        style={insets}
        initialScroll={initialScroll}
        testID={`${testID}-list`}
        row={(r) => {
          // The chevron button: toggles the row without selecting it; shown with the row
          // hovered or the keyboard's (`reveal`), or always in a preview.
          const disclosure = () => (
            <Action $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)} role="button" aria-label={r.disclose} focusable={false} reveal={shouldRevealChevrons ? undefined : "hover"}
              testID={`${testID}-${r.key}-disclosure`} onPress={() => live.current.toggle(String(r.key))}>
              <icon glyph={r.chevron} stroke={2} style={SMALL} />
            </Action>
          );
          // A row's icon, or the picture in its place: one of the three is shown. A list of them,
          // not a fragment, which a template takes only around one element.
          const picture = () => [
            when(r.isPlain, <icon key="icon" glyph={r.glyph} stroke={1.75} style={ICON} />),
            when(r.hasTile, <Tile key="tile" role="none" $hue={r.hue.is(...HUES)}><icon glyph={r.glyph} filled stroke={1.75} style={TILE_ICON} /></Tile>),
            when(r.hasInitials, <Disc key="disc" role="none"><Initials role="none">{r.initials}</Initials></Disc>),
          ];
          return (
          // As high as what it holds: a row, or the gap over a section.
          <RowBox role="none">
            {when(r.isGap, <Gap role="none" />)}
            {when(r.isHeader, (
              <Header role="none" style={{ h: rowHeight }} onContextMenu={menu ? noMenu : undefined}>
                <HeaderText $material={isOnMaterial} role="heading">{r.label}</HeaderText>
              </Header>
            ))}
            {when(r.isItem, (
              <Outer role="none" style={{ h: rowHeight }} $end={hasPaneMargin ? "pane" : "own"} onContextMenu={menu ? (at: { x: number; y: number }) => live.current.menu(String(r.key), at) : undefined}>
                <Pill
                  $behind={isOnMaterial ? "material" : "chrome"}
                  $tone={r.tone.is(...TONES)}
                  role="treeitem"
                  testID={`${testID}-${r.key}`}
                  aria-label={r.name}
                  aria-description={r.description}
                  aria-selected={r.isSelected}
                  aria-expanded={r.isExpanded}
                  focusable={false}
                  onPress={(e?: { count?: number }) => live.current.press(String(r.key), (e?.count ?? 1) <= 1)}
                  // On the row a screen reader is on, too: its command for a menu (T2195).
                  onContextMenu={menu ? (at: { x: number; y: number }) => live.current.menu(String(r.key), at) : undefined}
                >
                  <Indent role="none" $depth={r.depth.is(...DEPTHS)} />
                  {chevronAt === "icon" ? (
                    <IconCell role="none" $cell={r.cell.is(...CELLS)} $stack>
                      {when(r.hasLeafIcon, <Picture role="none">{picture()}</Picture>)}
                      {shouldRevealChevrons ? undefined : when(r.isExpandable, <Picture role="none" reveal="rest">{picture()}</Picture>)}
                      {when(r.isExpandable, <OverIcon role="none">{disclosure()}</OverIcon>)}
                    </IconCell>
                  ) : (
                    <IconCell role="none" $cell={r.cell.is(...CELLS)}>{picture()}</IconCell>
                  )}
                  <Middle role="none" $fit={r.fit.is(...FITS)}>
                    {/* The chevron is with the name, so that a word that wraps leaves it in place. */}
                    <Name role="none" $fit={r.fit.is(...FITS)}>
                      <Label $dim={r.isShut}>{r.label}</Label>
                      {/* After the label, before the count and the actions, so their columns line
                          up on every row; at the row's end when it has neither. */}
                      {chevronAt === "end" ? when(r.isExpandable, disclosure()) : undefined}
                    </Name>
                    {when(r.hasWord, <Room role="none" />)}
                    {/* The row's name says the word, and here it may be clipped away: a screen reader
                        is not told of it twice. */}
                    {when(r.hasWord, <Badge aria-hidden $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)}>{r.badge}</Badge>)}
                    {when(r.hasPair, (
                      <Slot role="none">
                        <Layer role="none">
                          <Line role="none">
                            <Strut role="none" />
                            <Badge aria-hidden $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)}>{r.badge}</Badge>
                          </Line>
                        </Layer>
                        <Layer role="none">
                          <Line role="none" $raised>
                            <Strut role="none" />
                            <Badge aria-hidden $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)}>{r.badge}</Badge>
                          </Line>
                          <Line role="none">
                            <Strut role="none" />
                            <Badge aria-hidden $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)}>{r.shortBadge}</Badge>
                          </Line>
                        </Layer>
                      </Slot>
                    ))}
                  </Middle>
                  {when(r.hasCount, <Badge $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)}>{r.badge}</Badge>)}
                  {acts.map((a, i) => when((r as any)[`hasAction${i}`], (
                    <Action key={a.id} $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)} role="button" aria-label={(r as any)[`actionName${i}`]} focusable={false} testID={`${testID}-${r.key}-${a.id}`}
                      onPress={() => live.current.action(String(r.key), a.id)}>
                      <icon glyph={a.icon} stroke={1.75} style={ACTION_ICON} />
                    </Action>
                  )))}
                  {acts.map((a, i) => when((r as any)[`hasBusy${i}`], (
                    <Busy key={`${a.id}-busy`} role="none" focusable={false} onPress={() => live.current.press(String(r.key), false)}>
                      <Action $material={isOnMaterial} $ink={r.ink.is(...ROW_INKS)} role="button" aria-label={(r as any)[`actionName${i}`]} disabled focusable={false} testID={`${testID}-${r.key}-${a.id}-busy`}>
                        <Spinner size={16} isImmediate />
                      </Action>
                    </Busy>
                  )))}
                </Pill>
              </Outer>
            ))}
          </RowBox>
          );
        }}
      />
      {tooltip.panel}
      {said?.language === language ? <Said key={said.turn} role="status" aria-label={said.text} /> : undefined}
    </List>
  );
};
