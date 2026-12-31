// A design round's copy of the library's List (T2720), so that a look can change what a row draws.
// Selection, keys and focus are the library's own code. Not for use outside this folder: the look
// the owner chooses goes into list.tsx and this file goes.
import type { Icon as IconData } from "@rouge-kit/icons";
import { native, TemplateList, when, type DecodedImage, type KeyDownEvent, type Offer } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useContext, useLayoutEffect, useMemo, useRef, type FC, type ReactNode } from "react";
import { CellField, EDITING_KEYS, type ItemEdit } from "../../../packages/components/src/cellField.tsx";
import { CutTextTooltip } from "../../../packages/components/src/cutTextTooltip.tsx";
import { EmptyContent } from "../../../packages/components/src/emptyContent.tsx";
import { isDrawnIcon, type DrawnIcon } from "../../../packages/components/src/drawn-icons.ts";
import { DrawnIconPicture } from "../../../packages/components/src/drawnIconPicture.tsx";
import type { FocusRingPlacement } from "../../../packages/components/src/focus.ts";
import { useForced, type ForcedState } from "../../../packages/components/src/preview.tsx";
import { type ControlSize, DEFAULT_SIZE, labelStyle, useMetrics } from "../../../packages/components/src/scale.ts";
import { runPosition, SELECTABLE_KEYS, useSelectable } from "../../../packages/components/src/selectable.ts";
import { useOnMaterial } from "../../../packages/components/src/material-context.ts";
import { KEYS_WITH_MENU, MENU_KEY, MENU_KEYS, noMenu, useRowMenu } from "../../../packages/components/src/row-menu.ts";
import { ROW_INKS, rowInk, selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "../../../packages/components/src/selection-look.ts";
import type { SelectionMode } from "../../../packages/components/src/selection.ts";
import { useSidebarEnds } from "../../../packages/components/src/sidebar-ends.ts";
import { useEditedRow } from "../../../packages/components/src/useEditedRow.ts";
import { PaneMarginContext } from "../../../packages/components/src/window-context.ts";
import { useDrawnIcons } from "../../../packages/components/src/useDrawnIcons.ts";
import { t, type Text } from "@rouge-kit/intl";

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
}

const SELS = ["rest", "off", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab", "t1", "tt", "tm", "tb"] as const;
type Sel = (typeof SELS)[number];
// An icon's ink: the row's (its text's), its own tone, or the row's on a selection that has an ink,
// where its tone comes back in an inactive window.
const ICON_INKS = ["row", "secondary", "accent", "row-secondary", "row-accent"] as const;
type IconInk = (typeof ICON_INKS)[number];

// A row's record, as the template's row reads it. Its icon is `null` when it has none: a record's
// fields all go to the core, which reads a missing one as unset.
interface Rec {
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
  hasRule: boolean;
  offer: Offer | null;
  /** The cursor's row, when it draws the list's focus ring (not on a selection in the accent). */
  isCursor: boolean;
  /** The row an open menu is about, when the selection does not say so. */
  isOutlined: boolean | undefined;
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
 *  T1953, the owner's to change. */
const ENDS = 3;
// How far in from the list's start a menu about no row opens from the keyboard: where the rows begin.
const BLANK_INSET = 10;

function iconInk({ iconTone = "primary", isDisabled }: ListItem, ink: RowInk): IconInk {
  if (isDisabled || iconTone === "primary") {
    return "row";
  }
  return ink === "none" ? iconTone : `row-${iconTone}`;
}

//
// Props.
//

export type ListShape = "well" | "well6" | "well8" | "card" | "row" | "open" | "piece" | "today";

export interface ListProps {
  readonly shape: ListShape;
  /** The list's accessible name. */
  readonly label: Text;
  readonly items: readonly ListItem[];
  readonly selectionMode?: SelectionMode;
  /** The selected items' ids (controlled). The arrows go on from the row last clicked or moved to
   *  while it is selected, else from the last one here. */
  readonly selected?: readonly string[];
  readonly defaultSelected?: readonly string[];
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
  /** The row to show: the list is built showing it, and moved to it in the frame that draws a
   *  change of it (centred unless already in view). */
  readonly reveal?: string;
  /** As the table's: what the list shows; when it changes, the list shows its start (or
   *  `reveal`) with the new items in the same frame. */
  readonly contentKey?: string | number;
  /** As the table's: `accent` while focused (default; under the accent's ink, `accent-ink`),
   *  `fill`, or `tint` (selection-look.ts). A SelectionLookContext above sets it for every list inside. */
  readonly look?: SelectionLook;
  readonly emptyText?: Text;
  /** Shown in the place of `emptyText` when there are no items, as the table's: centered inside the
   *  list, an EmptyState as a pane has it. Tab goes from the list to its controls, and their keys are
   *  theirs: while it is shown the list claims none. When a button in it has the focus and goes or is
   *  disabled, the list takes the focus, so that the arrows work at once. */
  readonly emptyContent?: ReactNode;
  /** When its rows fit, a drag still stretches the list and springs it back (`bounce-always-y` on
   *  its rows). Off by default: a list with nothing to scroll does not move. */
  readonly shouldBounce?: boolean;
  /** The list is a window's sidebar (conversations, mailboxes), beside the content: its rows fade
   *  out at its ends, and the room under the last row and the scroll bar's ends are the Sidebar's
   *  (sidebar-ends.ts). With a subtitle on any item, its rows are the sidebar's standard row. */
  readonly isInSidebar?: boolean;
  /** The list takes the keyboard focus as it appears, as a field's `shouldAutoFocus` does: in
   *  the window's first frame or mounted later, the first element that asks, only when nothing in
   *  the window has the focus, never inside an `ignoresAutoFocus` container (a canvas entry). The
   *  panel a window starts in (docs/commands.md, "Focus scopes"). */
  readonly shouldAutoFocus?: boolean;
  /** Where the keyboard's focus ring goes: on the cursor's row (default) or around the list. */
  readonly focusRing?: FocusRingPlacement;
  /** One row's title being edited, for as long as the app gives it: a field in the title's place,
   *  with the error under it over the rows below; nothing moves. As the table's `edit`: the field
   *  belongs to the item and moves with it, and the app has the last word on when it ends. */
  readonly edit?: ItemEdit;
  /** Previews only: `focus` draws the list as keyboard-focused. */
  readonly forceState?: readonly ForcedState[];
  readonly className?: string;
  readonly testID?: string;
  readonly onSelectionChange?: (ids: string[]) => void;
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
  }}
`;

const Body = tiwi.view`
  flex
  flex-col
  grow
  min-h-0

  ${{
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

const EmptyLayout = tiwi.view`
  grow
  items-center
  justify-center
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
const Scroller = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full

  ${{
    bounce: "bounce-always-y",
    ends: { well: "py-1", well6: "py-1.5", well8: "py-2", card: "", row: "", open: "py-1", piece: "py-1", today: "py-[3px]" },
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
  w-full
  h-full

  ${{
    shape: {
      well: "ps-1 pe-1",
      well6: "ps-1.5 pe-1.5",
      well8: "ps-2 pe-2",
      card: "",
      row: "",
      open: "",
      piece: "ps-1 pe-1",
      today: "ps-2.5 pe-2.5",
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
  corner-continuous
  text-primary

  ${{
    // A sidebar's row with no picture: its texts stand further in from the highlight, as far on
    // both sides.
    plain: "px-3",
    pad: {
      well: "px-2",
      well6: "px-2",
      well8: "px-2",
      card: "px-3",
      row: "px-2.5",
      open: "px-2.5",
      piece: "px-1.5",
      today: "px-1.5",
    },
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

// The sign, and 8 pt to the text.
const IconCell = tiwi.view`
  w-4
  me-2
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

// The card's hairline, from where the text starts, at the top of every row but the first.
const Rule = tiwi.view`
  absolute
  top-0
  end-0
  h-px
  bg-line-1

  ${{
    from: {
      card: "start-3",
      cardIcon: "start-9",
      row: "start-2.5",
      rowIcon: "start-[34px]",
    },
  }}
`;

//
// Component.
//

export const List: FC<ListProps> = props => {
  const {
    shape, label, items, selectionMode = "single", selected, defaultSelected, size = DEFAULT_SIZE, rowHeight: rowHeightGiven,
    isAlternating = false, accessoryPlacement = "center", titleCut = "end", reveal, contentKey, look: ownLook = "accent",
    emptyText = t`No Items`, emptyContent, shouldBounce = false, isInSidebar = false, shouldAutoFocus, focusRing = "row", forceState, className,
    edit, testID = "list", onSelectionChange,
  } = props;
  const forced = useForced(forceState);
  const isTwoLine = useMemo(() => items.some((i) => i.subtitle), [items]);
  // In a sidebar, a line under any title gives every row the one form, whatever the list is given.
  const isSidebarRow = isInSidebar && isTwoLine;
  const hasDetails = useMemo(() => isSidebarRow && items.some((i) => i.detail), [isSidebarRow, items]);
  const m = useMetrics(isSidebarRow ? DEFAULT_SIZE : size);
  const hasPeople = useMemo(() => items.some((i) => i.avatar), [items]);
  const isCard = shape === "card" || shape === "row";
  const ruleFrom = `${shape === "row" ? "row" : "card"}${items.some((i) => i.icon) ? "Icon" : ""}` as "card" | "cardIcon" | "row" | "rowIcon";
  const isPlain = useMemo(() => isSidebarRow && !items.some((i) => i.avatar || i.icon), [isSidebarRow, items]);
  const rowHeight = hasDetails ? SIDEBAR_DETAIL_ROW_HEIGHT : isSidebarRow ? SIDEBAR_ROW_HEIGHT
    : rowHeightGiven ?? (hasPeople ? AVATAR_ROW_HEIGHT : isTwoLine ? TWO_LINE_HEIGHT : ROW_HEIGHTS[size]);
  const isOnTitle = isSidebarRow || (accessoryPlacement === "title" && isTwoLine);
  const SubtitleText = hasDetails ? Subject : LineSubtitle;
  const TitleText = titleCut === "middle" ? TitleWithEnds : Title;
  const LineTitleText = titleCut === "middle" ? LineTitleWithEnds : LineTitle;
  const order = useMemo(() => items.map((i) => i.id), [items]);
  const disabled = useMemo(() => new Set(items.filter((i) => i.isDisabled).map((i) => i.id)), [items]);
  const byKey = useMemo(() => new Map(items.map((i) => [i.id, i])), [items]);
  const s = useSelectable({
    order, disabled, rowHeight, inset: isCard ? 0 : shape === "today" ? 3 : shape === "well6" ? 6 : shape === "well8" ? 8 : 4, mode: selectionMode, selected, defaultSelected, onSelectionChange, hasFirstSpot: focusRing === "row",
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
      return r ? [r[0] + BLANK_INSET, r[1] + ENDS] : undefined;
    },
  });
  const isFocused = (menu ? menu.isFocused : s.focused) || !!editing || !!forced.forceState?.includes("focus") || isPreview;
  const look = useSelectionLook(ownLook, "list");
  const isOnMaterial = useOnMaterial();
  const family = selectionFamily(look, isFocused);
  const drawnOf = useDrawnIcons(ICON_SIZE);

  const cache = useRef(new Map<string, { item: ListItem; sig: string; rec: Rec }>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, { item: ListItem; sig: string; rec: Rec }>();
    const out = items.map((it, i) => {
      const isOn = s.state.selected.has(it.id);
      const sel: Sel = it.isDisabled ? "off" : !isOn ? "rest" : isCard ? (`${family}m` as Sel) : (`${family}${{ one: "1", top: "t", mid: "m", bot: "b" }[runPosition(order, s.state.selected, i)]}` as Sel);
      const band = isAlternating && i % 2 === 1 ? "odd" : "even";
      // The cursor's row draws the ring, unless its selection already shows the focus. While a menu is
      // open there is no ring but the one on the row it is about.
      const isCursor = s.spot === it.id && !(isOn && selectionShowsFocus(look)) && !menu?.isOpen;
      const isOutlined = menu?.outlined === it.id || undefined;
      const hasRule = isCard && i > 0 && !isOn && !s.state.selected.has(order[i - 1]!);
      const sig = `${hasRule}${sel}${band}${isCursor ? "c" : ""}${isOutlined ? "o" : ""}`;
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
      const made: Rec = {
        key: it.id, title: String(it.title), name: it.badge && it.badgeLabel ? `${it.title}, ${it.badgeLabel}` : String(it.title), subtitle: String(it.subtitle ?? ""), hasSubtitle: !!it.subtitle, detail: String(it.detail ?? ""), glyph: it.icon && !isDrawnIcon(it.icon) ? it.icon : null, hasIcon: !!it.icon,
        drawing, drawingOnAccent,
        isIconFilled: !!it.isIconFilled, iconInk: iconInk(it, ink),
        accessory: it.accessory != null ? String(it.accessory) : "", hasAccessory: it.accessory != null && it.accessory !== "",
        avatar: it.avatar ?? "", hasAvatar: !!it.avatar, badge: it.badge ? String(it.badge) : "", hasBadge: !!it.badge,
        hasRule, isSelected: isOn, sel, band, isCursor, isOutlined, ink,
        // The one the core has, when it says the same: items made anew at each render bring a new object.
        offer: old && JSON.stringify(old.rec.offer) === JSON.stringify(it.offer ?? null) ? old.rec.offer : (it.offer ?? null),
      };
      // An app may make its items anew at each render, and a localized title is always a new object.
      // The record holds the finished text: an equal one is the one the core has, and is not sent.
      const rec = old && (Object.keys(made) as (keyof Rec)[]).every((k) => Object.is(old.rec[k], made[k])) ? old.rec : made;
      next.set(it.id, { item: it, sig, rec });
      return rec;
    });
    cache.current = next;
    return out;
  }, [items, order, s.state.selected, s.spot, menu?.isOpen, menu?.outlined, family, look, isAlternating, drawnOf]);

  const ends = useSidebarEnds();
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
      native.show(list, shown !== undefined ? { row: shown } : "start");
    } else if (shown !== undefined && shown !== was.row) {
      native.show(list, { row: shown });
    }
  }, [shown, contentKey, items.length === 0]);

  const hasEmptyContent = items.length === 0 && emptyContent != null && emptyContent !== false;
  const onKey = (e: KeyDownEvent) => {
    if (menu && e.key === MENU_KEY) {
      menu.openForSelection();
      return;
    }
    s.onKey(e);
  };
  // A row, written once for the template and for the one row React draws (`editing`).
  const drawRow = (r: Rec, v: RowValues, field?: ReactNode) => {
    // Heard by the row's frame as well as by the row, which is passed over when it is disabled.
    const onContextMenu = !menu ? undefined : field ? noMenu : (at: { x: number; y: number }) => menu.onPress(String(r.key), at);
    return (
      <RowFrame role="none" style={{ h: rowHeight }} onContextMenu={onContextMenu}>
        <Outer role="none" $shape={shape}>
          <Band role="none" $band={v.band}>
            {when(r.hasRule, <Rule role="none" $from={ruleFrom} />)}
            <Line
              $plain={isPlain}
              $pad={shape}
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
              onPress={(e: { shift?: boolean; cmd?: boolean; alt?: boolean }) => {
                // The press that left the field, where the app kept the edit.
                if (!isEditing.current) {
                  s.live.current(String(r.key), { shift: !!e?.shift, cmd: !!e?.cmd, alt: !!e?.alt });
                }
              }}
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
      $ring={menu?.isOpen || s.first !== null || (s.state.selected.size > 0 && selectionShowsFocus(look)) ? "quiet" : focusRing}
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
      // Return is the window's, but while there is a row here for it to choose.
      keys={editing ? EDITING_KEYS : hasEmptyContent ? (menu ? MENU_KEYS : undefined)
        : [...(menu ? KEYS_WITH_MENU : SELECTABLE_KEYS), ...(s.first !== null ? ["Enter"] : [])]}
      onKeyDown={onKey}
      // Its own focus or that of what is in it: the field of an edit gives it back without the
      // selection ever changing its color.
      onFocusWithin={s.setFocused}
      onFocus={(e) => {
        onEditFocus();
        s.arrive(e);
      }}
    >
      <Body ref={s.bodyRef} $width={hasPaneMargin ? "pane" : "box"} measure role="none">
        {hasEmptyContent ? (
          <EmptyContent holder={s.wrapRef}>{emptyContent}</EmptyContent>
        ) : items.length === 0 ? (
          <EmptyLayout role="none"><Empty $material={isOnMaterial} testID={`${testID}-empty`}>{emptyText}</Empty></EmptyLayout>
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
              $fade={!isCard && shape !== "today"}
              $ends={shape}
              $reaching={hasPaneMargin}
              style={isInSidebar ? ends : undefined}
              testID={`${testID}-list`}
              onVisibleRange={onEditRange}
              reactRow={editedRow}
              row={(r) => drawRow(r as unknown as Rec, {
                sel: r.sel.is(...SELS), band: r.band.is("even", "odd"), iconInk: r.iconInk.is(...ICON_INKS), ink: r.ink.is(...ROW_INKS), isDisabled: r.sel.eq("off"), drawingWindows: r.drawingOnAccent.not().map({ true: "all", false: "inactive" }),
              })}
            />
          </CutNames>
        )}
      </Body>
    </Rows>
  );
};
