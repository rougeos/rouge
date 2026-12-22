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
// entry); the header in the 13 pt label size, semibold and tertiary, at the bottom of its row.
//
// Built on the template list: the row is written once and the core builds it for every record,
// so a long sidebar scrolls with no JavaScript work. Selection, expansion and the trailing
// actions' visibility are record fields; a change splices the records that changed.
//
// Keys (the list has the focus): Up and Down move the selection, Home and End go to the first and
// last rows, typing selects the next row whose label starts with what was typed. The end
// direction (Right while text runs left to right) expands a collapsed row or goes to its first
// child; the start direction collapses an expanded row or goes to its parent.
import type { Icon as IconData } from "@rouge-kit/icons";
import { chevronDown, chevronRight } from "@rouge-kit/icons";
import { native, TemplateList, when, type HostNode, type KeyDownEvent, type ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useCallback, useMemo, useRef, useState, type FC } from "react";
import { useForced, type ForcedState } from "./preview.tsx";
import { useKeepInView } from "./selectable.ts";
import { ROW_INKS, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "./selection-look.ts";
import { CONTINUOUS_CORNER_SPAN, TOOLBAR_INSET, WINDOW_CARD_RADIUS, useWindowLayout } from "./window-context.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Types.
//

export interface SidebarItem {
  readonly id: string;
  readonly label: Text;
  readonly icon?: IconData;
  /** A count or short text at the end of the row (unread messages, items). */
  readonly badge?: string | number;
  readonly children?: SidebarItem[];
  readonly isDisabled?: boolean;
  /** Which of the sidebar's `actions` this row offers (all of them when not given). */
  readonly actions?: string[];
}

export interface SidebarSection {
  readonly id: string;
  /** The header; a section without one follows the previous section directly. */
  readonly title?: Text;
  readonly items: SidebarItem[];
}

export interface SidebarAction {
  readonly id: string;
  /** Announced; the button draws only its icon. */
  readonly label: Text;
  readonly icon: IconData;
}

export type SidebarRowHeight = 24 | 28 | 32;

/** Where a faded sidebar's scroll bar ends, in the unified layout (T298, put to the owner):
 *  `panel` on the content card's top and bottom lines; `panel-1` and `panel-2` 1 or 2 points
 *  inside them; `radius` the card's corner radius inside them; `curve` where the card's
 *  continuous corner meets its straight side (1.25 radii). */
export type SidebarBarEnds = "panel" | "panel-1" | "panel-2" | "radius" | "curve";

const BAR_END_INSETS: Record<SidebarBarEnds, number> = {
  "panel": 0,
  "panel-1": 1,
  "panel-2": 2,
  "radius": WINDOW_CARD_RADIUS,
  "curve": WINDOW_CARD_RADIUS * CONTINUOUS_CORNER_SPAN,
};

/** A scroll fade's sizes, in points; what is left out is the tokens'. */
export interface ScrollFadeSizes {
  /** The full fade's cap. */
  readonly length?: number;
  /** The full fade as a share of the list's height, 0 to 1. */
  readonly share?: number;
  /** The fade at rest at an end. */
  readonly min?: number;
  /** How far the list scrolls from an end before that end's fade is full. */
  readonly reveal?: number;
  /** How far above the bottom edge the bottom fade ends (something pinned there). */
  readonly insetEnd?: number;
}

type Depth = (typeof DEPTHS)[number];
type Tone = "rest" | "selected" | "focused" | "tint" | "disabled";

/** A row's record, for the template list. An absent value is `null`, as a record carries it. */
interface Rec {
  key: string;
  isHeader: boolean;
  isItem: boolean;
  label: string;
  glyph: IconData | null;
  badge: string;
  hasBadge: boolean;
  depth: Depth;
  isExpandable: boolean;
  /** Has an icon and does not expand: its icon stays put (`chevron="icon"`). */
  hasLeafIcon: boolean;
  /** Null for a row that does not expand (a leaf). */
  isExpanded: boolean | null;
  chevron: IconData;
  /** The disclosure button's name: expand or collapse. */
  disclose: string;
  isSelected: boolean;
  tone: Tone;
  /** The ink of the count and the actions on a selection drawn in the accent. */
  ink: RowInk;
  hasAction0: boolean;
  hasAction1: boolean;
  hasAction2: boolean;
  hasAction3: boolean;
}

interface Flat { key: string; item?: SidebarItem; title?: string; depth: number; parent: string | null }

//
// Constants.
//

/** The theme's --sidebar-row-height. */
export const SIDEBAR_ROW_HEIGHT: SidebarRowHeight = 28;
/** Nested rows step in this far per level (AppKit's outline view: 13 pt, measured). */
const INDENT = 13;
const TYPEAHEAD_MS = 1000;
const DEPTHS = ["d0", "d1", "d2", "d3", "d4"] as const;
const TONES = ["rest", "selected", "focused", "tint", "disabled"] as const;

const ICON = { w: 16, h: 16, shrink: 0 } as const;
const SMALL = { w: 12, h: 12, shrink: 0 } as const;
const ACTION_ICON = { w: 14, h: 14, shrink: 0 } as const;

/** The inline style that asks a scrolling element for a fade of `sizes` (the same properties
 *  the scroll-fade-* classes set). */
export function scrollFadeStyle(sizes: ScrollFadeSizes | true): Record<string, unknown> {
  const s = sizes === true ? {} : sizes;
  const st: Record<string, unknown> = { fade: true };
  if (s.length != null) { st.fade_s = s.length; st.fade_e = s.length; }
  if (s.share != null) st.fade_share = s.share;
  if (s.min != null) { st.fade_min_s = s.min; st.fade_min_e = s.min; }
  if (s.reveal != null) { st.fade_reveal_s = s.reveal; st.fade_reveal_e = s.reveal; }
  if (s.insetEnd != null) st.fade_inset_e = s.insetEnd;
  return st;
}

function flatten(sections: readonly SidebarSection[], open: ReadonlySet<string>): Flat[] {
  const out: Flat[] = [];
  const walk = (items: readonly SidebarItem[], depth: number, parent: string | null) => {
    for (const it of items) {
      out.push({ key: it.id, item: it, depth, parent });
      if (it.children?.length && open.has(it.id)) walk(it.children, depth + 1, it.id);
    }
  };
  for (const s of sections) {
    if (s.title) out.push({ key: `section:${s.id}`, title: String(s.title), depth: 0, parent: null });
    walk(s.items, 0, null);
  }
  return out;
}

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
  /** The rows fade toward the list's top and bottom instead of meeting a hard edge: small at rest
   *  at an end, growing as the list scrolls away from it (`scroll-fade`, the tokens'
   *  --scroll-fade-* sizes; packages/style/README.md, "Scroll fade"). `true` for the tokens' sizes,
   *  or the sizes to use. Off by default: put to the owner to try (T149). With it, the list
   *  meets the content panel's lines (T167, T176; design/components.md, "Scroll edge
   *  treatments"): its rows start 4 points in from its top (a content inset; the pane gives it no
   *  padding of its own) and its bar's thumb starts on its top edge; in the unified layout it runs
   *  to the pane's bottom, its last row resting the toolbar inset above it (a content inset) and
   *  its bar ending there, on the card's bottom line. */
  readonly scrollFade?: boolean | ScrollFadeSizes;
  /** With `scrollFade`, in the unified layout: where the bar's track ends against the content
   *  card's corners (`SidebarBarEnds`). `panel` by default. Under trial (T298). */
  readonly barEnds?: SidebarBarEnds;
  /** With `scrollFade`: the content inset above the first row, in points (4 by default). Under
   *  trial (T298: the owner found too much space above the first section's title). */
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
  readonly onExpandedChange?: (ids: string[]) => void;
  readonly onAction?: (row: string, action: string) => void;
}

//
// Style.
//

// The sidebar takes the focus as a whole; its ring is drawn on the selected row, the one the
// keyboard is on (focus.ts, ROW_FOCUS_RING), never around the sidebar. With a row selected in a
// look that shows the focus by itself, it draws none at all (`quiet`; focus.ts, NO_FOCUS_RING).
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
  }}
`;

// Its bar clears the list's rounded corners (rounded-lg, 10 points; kit/docs/scrolling.md).
const Rows = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
  scroll-bar-inset-y-[4.5px]

  ${{
    bounce: "bounce-always-y",
  }}
`;

const RowBox = tiwi.view`
  w-full
`;

// The row is the list's full width; the selection is inset 10 pt from each edge (measured).
const Outer = tiwi.view`
  flex
  flex-row
  px-2.5
  w-full
  h-full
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
    tone: {
      // A resting row is the primary ink, as a selected one: the fill alone marks the selection
      // (owner, T285: fewer shades of gray in the sidebar).
      rest: "text-primary",
      // The selected row is the keyboard's: it draws the sidebar's ring (focus.ts, ROW_FOCUS_RING),
      // except in the accent, which shows the focus by itself (selection-look.ts,
      // selectionShowsFocus).
      selected: `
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
        inactive:text-primary
        inactive:bg-fill-2
      `,
      tint: `
        text-primary
        bg-accent-tint
        inactive:bg-fill-2
        group-focus-visible:ring-2
        ring-focus-ring
        ring-inset
      `,
      disabled: "text-tertiary",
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
    stack: "relative",
  }}
`;

const Label = tiwi.text`
  grow
  min-w-0
  truncate
  ms-0.75
`;

// On the accent (the `accent` look, focused) the count and the actions take the row's ink.
const Badge = tiwi.text`
  shrink-0
  ms-1.5
  me-1
  text-tertiary

  ${{
    ink: {
      none: "",
      contrast: `
        text-accent-ink
        inactive:text-tertiary
      `,
      primary: `
        text-primary
        inactive:text-tertiary
      `,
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
  active:bg-fill-3
  dark:active:bg-fill-4

  ${{
    ink: {
      none: "",
      contrast: `
        text-accent-ink
        inactive:text-secondary
      `,
      primary: `
        text-primary
        inactive:text-secondary
      `,
    },
  }}
`;

const Header = tiwi.view`
  flex
  flex-row
  items-end
  w-full
  h-full
  px-2.5
  pb-1
`;

const HeaderText = tiwi.text`
  grow
  min-w-0
  truncate
  px-[6px]
  text-xs
  font-semibold
  text-tertiary
`;

//
// Component.
//

export const Sidebar: FC<SidebarProps> = props => {
  const {
    label, sections, selected: selectedProp, defaultSelected = null, expanded: expandedProp, defaultExpanded = [], actions = [],
    actionsShown = "selected", rowHeight = SIDEBAR_ROW_HEIGHT, look: ownLook = "fill", shouldBounce = true, chevron: chevronAt = "end",
    scrollFade, barEnds = "panel", topInset = 4, initialScroll, className, testID = "sidebar", forceState, shouldRevealChevrons = false,
    onSelect, onExpandedChange, onAction,
  } = props;
  const forced = useForced(forceState);
  const [selOwn, setSelOwn] = useState<string | null>(defaultSelected);
  const [openOwn, setOpenOwn] = useState<readonly string[]>(defaultExpanded);
  const [isFocusedOwn, setIsFocused] = useState(false);
  const isPreview = useFocusPreview();
  const isFocused = isFocusedOwn || !!forced.forceState?.includes("focus") || isPreview;
  const look = useSelectionLook(ownLook, "sidebar");
  const sel = selectedProp !== undefined ? selectedProp : selOwn;
  const openIds = expandedProp ?? openOwn;
  const open = useMemo(() => new Set(openIds), [openIds]);
  const flat = useMemo(() => flatten(sections, open), [sections, open]);

  const records = useMemo<Rec[]>(() => flat.map((f) => {
    const it = f.item;
    const isSel = !!it && it.id === sel;
    // Rows are data the core draws: their text is made now (formatting in the core is a later stage).
    const name = String(it?.label ?? "");
    const acts = actions.map((a) => !!it && !it.isDisabled && (actionsShown === "always" || isSel) && (!it.actions || it.actions.includes(a.id)));
    return {
      key: f.key, isHeader: !it, isItem: !!it, label: String(it?.label ?? f.title ?? ""), glyph: it?.icon ?? null,
      badge: it?.badge != null ? String(it.badge) : "", hasBadge: it?.badge != null && it.badge !== "",
      depth: DEPTHS[Math.min(f.depth, 4)]!, isExpandable: !!it?.children?.length, hasLeafIcon: !it?.children?.length,
      isExpanded: it?.children?.length ? open.has(it.id) : null,
      chevron: it && open.has(it.id) ? chevronDown : chevronRight,
      disclose: it && open.has(it.id) ? t.string`Collapse ${name}` : t.string`Expand ${name}`, isSelected: isSel,
      tone: it?.isDisabled ? "disabled" : isSel ? (look === "tint" ? "tint" : look === "accent" && isFocused ? "focused" : "selected") : "rest",
      ink: !it || !isSel ? "none" : look === "tint" ? "primary" : isFocused && look === "accent" ? "contrast" : "none",
      hasAction0: !!acts[0], hasAction1: !!acts[1], hasAction2: !!acts[2], hasAction3: !!acts[3],
    };
  }), [flat, sel, open, actions, actionsShown, look, isFocused]);

  const listRef = useRef<HostNode>(null);
  const wrapRef = useRef<HostNode>(null);
  // The template's handlers are captured once; they reach the current state through this.
  const live = useRef({ select: (_k: string) => {}, toggle: (_k: string) => {}, action: (_k: string, _a: string) => {} });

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
    // A collapsed parent takes the selection of a row hidden inside it.
    if (!shouldOpen && sel && isInside(sel, key)) select(key);
  };
  const isInside = (id: string, ancestor: string): boolean => {
    const find = (items: readonly SidebarItem[], isWithin: boolean): boolean =>
      items.some((i) => (isWithin && i.id === id) || (i.children ? find(i.children, isWithin || i.id === ancestor) : false));
    return sections.some((s) => find(s.items, false));
  };
  live.current = {
    select: (k) => { select(k); if (wrapRef.current) native.focus(wrapRef.current); },
    toggle: (k) => toggle(k),
    action: (k, a) => onAction?.(k, a),
  };

  // Keeps a row in view after the keyboard moved to it, in the frame that draws the move.
  const keep = useKeepInView(listRef);
  const go = (key: string | undefined) => { if (key) { select(key); keep(key); } };

  const typed = useRef({ text: "", at: 0 });
  const onKey = (e: KeyDownEvent) => {
    const rows = flat.filter((f) => f.item && !f.item.isDisabled);
    if (!rows.length) return;
    const at = rows.findIndex((f) => f.key === sel);
    const cur = at >= 0 ? rows[at]! : undefined;
    switch (e.key) {
      case "ArrowDown": return go(rows[at < 0 ? 0 : Math.min(rows.length - 1, at + 1)]!.key);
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

  const fadeKey = JSON.stringify(scrollFade ?? false);
  // A faded list on the content panel's lines (T167, T176): the rows' 4 points at the top are a
  // content inset and the thumb starts on the list's top edge (no inset there); in the unified
  // layout the list runs to the pane's bottom, the fade touching it, with the toolbar inset (the
  // card's mb-2) inside it as a content inset and as the bar's room at that end.
  // Under trial (T298): the bar may end inside the card's lines instead, by 1 or 2 points, by its
  // radius or where its curve meets the straight side. Without the card there are no corners
  // there, so no inset.
  const isUnified = useWindowLayout() === "unified";
  const corner = isUnified ? BAR_END_INSETS[barEnds] : 0;
  const fadeStyle = useMemo(
    () => (scrollFade ? { ...scrollFadeStyle(scrollFade), pt: topInset, bar_top: corner, ...(isUnified ? { pb: TOOLBAR_INSET, bar_bottom: TOOLBAR_INSET + corner } : {}) } : undefined),
    [fadeKey, isUnified, corner, topInset],
  );

  const n = Math.min(actions.length, 4);
  const acts = actions.slice(0, n);
  return (
    <List
      ref={wrapRef}
      $quiet={selectionShowsFocus(look) && flat.some((f) => f.item && f.item.id === sel)}
      measure
      className={className}
      role="tree"
      aria-label={label}
      testID={testID}
      focusable
      forceState={forced.forceState}
      keys={["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End", "*"]}
      onKeyDown={onKey}
      onFocus={() => setIsFocused(true)}
      onBlur={() => setIsFocused(false)}
    >
      <Rows
        $bounce={shouldBounce}
        items={records}
        keyField="key"
        rowHeight={rowHeight}
        listRef={listRef}
        style={fadeStyle}
        initialScroll={initialScroll}
        testID={`${testID}-list`}
        row={(r) => {
          // The chevron button: toggles the row without selecting it; shown with the row
          // hovered or the keyboard's (`reveal`), or always in a preview.
          const disclosure = () => (
            <Action $ink={r.ink.is(...ROW_INKS)} role="button" aria-label={r.disclose} focusable={false} reveal={shouldRevealChevrons ? undefined : "hover"}
              testID={`${testID}-${r.key}-disclosure`} onPress={() => live.current.toggle(String(r.key))}>
              <icon glyph={r.chevron} stroke={2} style={SMALL} />
            </Action>
          );
          return (
          <RowBox role="none" style={{ h: rowHeight }}>
            {when(r.isHeader, (
              <Header role="none">
                <HeaderText role="heading">{r.label}</HeaderText>
              </Header>
            ))}
            {when(r.isItem, (
              <Outer role="none">
                <Pill
                  $tone={r.tone.is(...TONES)}
                  role="treeitem"
                  testID={`${testID}-${r.key}`}
                  aria-label={r.label}
                  aria-selected={r.isSelected}
                  aria-expanded={r.isExpanded}
                  focusable={false}
                  onPress={() => live.current.select(String(r.key))}
                >
                  <Indent role="none" $depth={r.depth.is(...DEPTHS)} />
                  {chevronAt === "icon" ? (
                    <IconCell role="none" $stack>
                      {when(r.hasLeafIcon, <icon glyph={r.glyph} stroke={1.75} style={ICON} />)}
                      {shouldRevealChevrons ? undefined : when(r.isExpandable, <icon glyph={r.glyph} stroke={1.75} style={ICON} reveal="rest" />)}
                      {when(r.isExpandable, <OverIcon role="none">{disclosure()}</OverIcon>)}
                    </IconCell>
                  ) : (
                    <IconCell role="none"><icon glyph={r.glyph} stroke={1.75} style={ICON} /></IconCell>
                  )}
                  <Label>{r.label}</Label>
                  {/* After the label, before the count and the actions, so their columns line up on
                      every row; at the row's end when it has neither. */}
                  {chevronAt === "end" ? when(r.isExpandable, disclosure()) : undefined}
                  {when(r.hasBadge, <Badge $ink={r.ink.is(...ROW_INKS)}>{r.badge}</Badge>)}
                  {acts.map((a, i) => when((r as any)[`hasAction${i}`], (
                    <Action key={a.id} $ink={r.ink.is(...ROW_INKS)} role="button" aria-label={a.label} focusable={false} testID={`${testID}-${r.key}-${a.id}`}
                      onPress={() => live.current.action(String(r.key), a.id)}>
                      <icon glyph={a.icon} stroke={1.75} style={ACTION_ICON} />
                    </Action>
                  )))}
                </Pill>
              </Outer>
            ))}
          </RowBox>
          );
        }}
      />
    </List>
  );
};
