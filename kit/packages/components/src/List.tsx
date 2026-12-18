// The list: one column of rows, each with an optional icon, a title, an optional subtitle under
// it and an optional accessory at the end (a count, a size, a date), with single or multiple
// selection kept as AppKit's table view keeps it (selection.ts). The table's single-column
// sibling: the same selection, keys, insets and looks (Table.tsx has what was measured).
//
// Ours: rows 20, 24 and 28 pt by control size (the table's), 40 pt when any row has a subtitle
// (a 13 pt title over a 12 pt subtitle); a 16 pt icon in a 22 pt column, as the sidebar's.
// A person's row (a conversation, a contact): a 32 pt disc with their initials before the texts,
// 52 pt rows, and a count (unread messages) in an accent capsule at the end of the subtitle's
// line; with `accessoryPlacement="title"` the accessory (a time) sits at the end of the title's
// line, as in Mail and Messages. All ours.
import type { Icon as IconData } from "@rouge-kit/icons";
import { native, TemplateList, when } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useLayoutEffect, useMemo, useRef } from "react";
import type { FocusRingPlacement } from "./focus.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { SCALE, type ControlSize, DEFAULT_SIZE, labelStyle } from "./scale.ts";
import { runPosition, SELECTABLE_KEYS, useSelectable } from "./selectable.ts";
import { ROW_INKS, rowInk, selectionFamily, selectionShowsFocus, useFocusPreview, useSelectionLook, type RowInk, type SelectionLook } from "./selection-look.ts";
import type { SelectionMode } from "./selection.ts";
import { strings as defaultStrings } from "./strings.ts";

export interface ListItem {
  id: string;
  title: string;
  subtitle?: string;
  icon?: IconData;
  /** Short text at the row's end, in secondary ink with digits of equal width. */
  accessory?: string | number;
  /** A person's initials, drawn in a disc before the texts (instead of an icon). */
  avatar?: string;
  /** A count in an accent capsule at the row's end (unread messages); none when 0. */
  badge?: number;
  /** What the badge counts, announced after the title ("2 unread"); without it the count is
   *  only drawn. */
  badgeLabel?: string;
  disabled?: boolean;
}

export interface ListProps {
  items: readonly ListItem[];
  selectionMode?: SelectionMode;
  /** The selected items' ids (controlled). */
  selected?: readonly string[];
  defaultSelected?: readonly string[];
  onSelectionChange?: (ids: string[]) => void;
  size?: ControlSize;
  /** Overrides the row height (the canvas's comparison). */
  rowHeight?: number;
  alternating?: boolean;
  /** Where a two-line row's accessory sits: centred at the row's end (default), or at the end of
   *  the title's line (a time over a count, as in Mail and Messages). */
  accessoryPlacement?: "center" | "title";
  /** The row to show: the list is built showing it, and moved to it in the frame that draws a
   *  change of it (centred unless already in view). */
  reveal?: string | null;
  /** As the table's: what the list shows; when it changes, the list shows its start (or
   *  `reveal`) with the new items in the same frame. */
  contentKey?: string | number;
  /** As the table's and the sidebar's: `fill` (default), `accent` while focused (under the
   *  accent's ink, `accent-ink`), or `tint` (selection-look.ts). A SelectionLookContext above sets it for every list inside. */
  look?: SelectionLook;
  /** The list's accessible name. */
  label: string;
  emptyText?: string;
  /** When its rows fit, a drag still stretches the list and springs it back (`bounce-always-y` on
   *  its rows). Off by default: a list with nothing to scroll does not move. */
  bounce?: boolean;
  className?: string;
  testID?: string;
  /** Where the keyboard's focus ring goes: on the cursor's row (default) or around the list. */
  focusRing?: FocusRingPlacement;
  /** Previews only: `focus` draws the list as keyboard-focused. */
  forceState?: readonly ForcedState[];
}

const ROW_HEIGHTS: Record<ControlSize, number> = { small: 20, regular: 24, large: 28 };
const TWO_LINE_HEIGHT = 40;
const AVATAR_ROW_HEIGHT = 52;
const SELS = ["rest", "off", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab", "t1", "tt", "tm", "tb"] as const;
type Sel = (typeof SELS)[number];

interface Rec {
  key: string;
  title: string;
  /** The accessible name: the title, and what the badge counts. */
  name: string;
  subtitle: string;
  hasSubtitle: boolean;
  glyph: IconData | null;
  hasIcon: boolean;
  accessory: string;
  hasAccessory: boolean;
  avatar: string;
  hasAvatar: boolean;
  badge: string;
  hasBadge: boolean;
  selected: boolean;
  /** The cursor's row, when it draws the list's focus ring (not on a selection in the accent). */
  cur: boolean;
  sel: Sel;
  band: "even" | "odd";
  /** The ink of the secondary text, the disc and the badge on a selection drawn in the accent. */
  ink: RowInk;
}

// The focus ring (keyboard only): on the cursor's row by default (focus.ts, ROW_FOCUS_RING), the
// list marked `group` for it; or inside the list's edge (`focusRing="list"`).
const Rows = tiwi.view`flex flex-col min-h-0 grow rounded-lg corner-continuous ${{ ring: { row: "group", list: "focus-visible:ring-2 ring-focus-ring ring-inset", quiet: "group outline-none" } }}`;
const Body = tiwi.view`flex flex-col grow min-h-0 w-full`;
const Empty = tiwi.text`text-tertiary`;

const Outer = tiwi.view`flex flex-row px-2.5 w-full h-full`;
const Band = tiwi.view`flex flex-row grow h-full rounded-md corner-continuous ${{ band: { even: "", odd: "bg-fill-1" } }}`;
const Line = tiwi.view`
  flex flex-row items-center grow min-w-0 h-full px-1.5 corner-continuous text-primary
  ${{
    sel: {
      rest: "",
      off: "text-tertiary",
      f1: "rounded-md bg-fill-3 inactive:bg-fill-2",
      ft: "rounded-t-md bg-fill-3 inactive:bg-fill-2",
      fm: "bg-fill-3 inactive:bg-fill-2",
      fb: "rounded-b-md bg-fill-3 inactive:bg-fill-2",
      a1: "rounded-md bg-accent text-accent-ink inactive:bg-fill-2 inactive:text-primary",
      at: "rounded-t-md bg-accent text-accent-ink inactive:bg-fill-2 inactive:text-primary",
      am: "bg-accent text-accent-ink inactive:bg-fill-2 inactive:text-primary",
      ab: "rounded-b-md bg-accent text-accent-ink inactive:bg-fill-2 inactive:text-primary",
      t1: "rounded-md bg-accent-tint inactive:bg-fill-2",
      tt: "rounded-t-md bg-accent-tint inactive:bg-fill-2",
      tm: "bg-accent-tint inactive:bg-fill-2",
      tb: "rounded-b-md bg-accent-tint inactive:bg-fill-2",
    },
  }}
`;
// The cursor's ring, over the row in the row's shape (a template row's style depends on one field
// only, so it is its own element): drawn while the list has focus from the keyboard.
const Cursor = tiwi.view`absolute inset-0 rounded-md corner-continuous ${{ cur: "group-focus-visible:ring-2 ring-focus-ring ring-inset" }}`;
const IconCell = tiwi.view`w-[22px] h-full shrink-0 items-center justify-center`;
// Takes the width left (from zero, so a long title truncates instead of pushing the row wider).
const Texts = tiwi.view`flex flex-col w-0 grow min-w-0 justify-center`;
const Title = tiwi.text`w-full min-w-0 truncate`;
const Subtitle = tiwi.text`w-full min-w-0 truncate text-secondary ${{ ink: { none: "", contrast: "text-accent-ink inactive:text-secondary", primary: "text-primary inactive:text-secondary" } }}`;
const Accessory = tiwi.text`shrink-0 ms-2 text-secondary tabular-nums ${{ ink: { none: "", contrast: "text-accent-ink inactive:text-secondary", primary: "text-primary inactive:text-secondary" } }}`;

const ICON = { w: 16, h: 16, shrink: 0 } as const;

const AvatarCell = tiwi.view`h-full shrink-0 me-2 items-center justify-center`;
const Disc = tiwi.view`w-8 h-8 rounded-full corner-continuous items-center justify-center bg-fill-4 ${{ ink: { none: "", contrast: "bg-accent-ink/15 inactive:bg-fill-4", primary: "" } }}`;
const Initials = tiwi.text`text-secondary font-semibold ${{ ink: { none: "", contrast: "text-accent-ink inactive:text-secondary", primary: "text-primary inactive:text-secondary" } }}`;
const TextLine = tiwi.view`flex flex-row items-center w-full min-w-0`;
const LineTitle = tiwi.text`grow w-0 min-w-0 truncate`;
const LineSubtitle = tiwi.text`grow w-0 min-w-0 truncate text-secondary ${{ ink: { none: "", contrast: "text-accent-ink inactive:text-secondary", primary: "text-primary inactive:text-secondary" } }}`;
const Badge = tiwi.view`shrink-0 ms-2 h-4 min-w-4 px-1 rounded-full corner-continuous items-center justify-center bg-accent ${{ ink: { none: "", contrast: "bg-accent-ink inactive:bg-accent", primary: "" } }}`;
const BadgeText = tiwi.text`text-on-accent font-semibold tabular-nums ${{ ink: { none: "", contrast: "text-accent inactive:text-on-accent", primary: "" } }}`;

export function List({
  items, selectionMode = "single", selected, defaultSelected, onSelectionChange, size = DEFAULT_SIZE, rowHeight: rowHeightProp,
  alternating = false, look: ownLook = "fill", label, emptyText = defaultStrings.noItems, bounce = false, className, testID = "list", forceState,
  accessoryPlacement = "center", reveal, contentKey, focusRing = "row",
}: ListProps) {
  const forced = useForced(forceState);
  const m = SCALE.sizes[size];
  const twoLine = useMemo(() => items.some((i) => i.subtitle), [items]);
  const people = useMemo(() => items.some((i) => i.avatar), [items]);
  const rowHeight = rowHeightProp ?? (people ? AVATAR_ROW_HEIGHT : twoLine ? TWO_LINE_HEIGHT : ROW_HEIGHTS[size]);
  const onTitle = accessoryPlacement === "title" && twoLine;
  const order = useMemo(() => items.map((i) => i.id), [items]);
  const disabled = useMemo(() => new Set(items.filter((i) => i.disabled).map((i) => i.id)), [items]);
  const byKey = useMemo(() => new Map(items.map((i) => [i.id, i])), [items]);
  const s = useSelectable({
    order, disabled, rowHeight, mode: selectionMode, selected, defaultSelected, onSelectionChange,
    text: (k) => byKey.get(k)?.title ?? "",
  });
  const preview = useFocusPreview();
  const focused = s.focused || !!forced.forceState?.includes("focus") || preview;
  const look = useSelectionLook(ownLook, "list");
  const family = selectionFamily(look, focused);

  const cache = useRef(new Map<string, { item: ListItem; sig: string; rec: Rec }>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, { item: ListItem; sig: string; rec: Rec }>();
    const out = items.map((it, i) => {
      const on = s.state.selected.has(it.id);
      const sel: Sel = it.disabled ? "off" : !on ? "rest" : (`${family}${{ one: "1", top: "t", mid: "m", bot: "b" }[runPosition(order, s.state.selected, i)]}` as Sel);
      const band = alternating && i % 2 === 1 ? "odd" : "even";
      // The cursor's row draws the ring, unless its selection already shows the focus.
      const cur = s.state.cursor === it.id && !(on && selectionShowsFocus(look));
      const sig = `${sel}${band}${cur ? "c" : ""}`;
      const old = cache.current.get(it.id);
      if (old && old.item === it && old.sig === sig) { next.set(it.id, old); return old.rec; }
      const rec: Rec = {
        key: it.id, title: it.title, name: it.badge && it.badgeLabel ? `${it.title}, ${it.badgeLabel}` : it.title, subtitle: it.subtitle ?? "", hasSubtitle: !!it.subtitle, glyph: it.icon ?? null, hasIcon: !!it.icon,
        accessory: it.accessory != null ? String(it.accessory) : "", hasAccessory: it.accessory != null && it.accessory !== "",
        avatar: it.avatar ?? "", hasAvatar: !!it.avatar, badge: it.badge ? String(it.badge) : "", hasBadge: !!it.badge,
        selected: on, sel, band, cur, ink: on ? rowInk(family) : "none",
      };
      next.set(it.id, { item: it, sig, rec });
      return rec;
    });
    cache.current = next;
    return out;
  }, [items, order, s.state.selected, s.state.cursor, family, look, alternating]);

  const titleText = { size: m.text, lh: m.line };
  // 12 pt text sits high in its line: lowered as the small controls' labels are (scale.ts `lower`).
  const lower = twoLine ? undefined : labelStyle(m);
  // The row to show, when the list is built and when it or the content changes (as the table's).
  const shown = reveal != null && order.includes(reveal) ? reveal : null;
  const sent = useRef<{ list: unknown; row: string | null; content: unknown }>({ list: null, row: shown, content: contentKey });
  useLayoutEffect(() => {
    const list = s.listRef.current;
    const was = sent.current;
    sent.current = { list, row: shown, content: contentKey };
    if (!list || was.list !== list) return;
    if (was.content !== contentKey) native.show(list, shown != null ? { row: shown } : "start");
    else if (shown != null && shown !== was.row) native.show(list, { row: shown });
  }, [shown, contentKey, items.length === 0]);
  return (
    <Rows
      ref={s.wrapRef}
      // With a row selected in a look that shows the focus, no ring of the list's own, not even
      // the renderer's default (focus.ts, NO_FOCUS_RING); a cursor row off the selection keeps its.
      $ring={s.state.selected.size > 0 && selectionShowsFocus(look) ? "quiet" : focusRing}
      className={className}
      role="listbox"
      aria-label={label}
      aria-multiselectable={selectionMode === "multiple"}
      testID={testID}
      focusable
      forceState={forced.forceState}
      keys={SELECTABLE_KEYS}
      onKeyDown={s.onKey}
      onFocus={() => s.setFocused(true)}
      onBlur={() => s.setFocused(false)}
    >
      <Body ref={s.bodyRef} measure role="none">
        {items.length === 0 ? (
          <view role="none" className="grow items-center justify-center"><Empty testID={`${testID}-empty`}>{emptyText}</Empty></view>
        ) : (
          <TemplateList
            items={records}
            keyField="key"
            rowHeight={rowHeight}
            listRef={s.listRef}
            initialScroll={shown != null ? { row: shown } : undefined}
            /* The rows start 3 pt in from the list's ends (a content inset, py-[3px]): the scroll
               bar's own gap from the ends (--scroll-bar-inset), so its knob at rest is level
               with the first row and the last (the bar follows a list's content inset; T128). */
            className={bounce ? "grow min-h-0 w-full py-[3px] bounce-always-y" : "grow min-h-0 w-full py-[3px]"}
            testID={`${testID}-list`}
            row={(r) => (
              <view role="none" className="w-full" style={{ h: rowHeight }}>
                <Outer role="none">
                  <Band role="none" $band={r.band.is("even", "odd")}>
                    <Line
                      $sel={r.sel.is(...SELS)}
                      role="option"
                      testID={`${testID}-${r.key}`}
                      aria-label={r.name}
                      aria-selected={r.selected}
                      focusable={false}
                      onPress={(e: { shift?: boolean; cmd?: boolean; alt?: boolean }) =>
                        s.live.current(String(r.key), { shift: !!e?.shift, cmd: !!e?.cmd, alt: !!e?.alt })}
                    >
                      <Cursor role="none" $cur={r.cur} />
                      {when(r.hasIcon, <IconCell role="none"><icon glyph={r.glyph} stroke={1.75} style={ICON} /></IconCell>)}
                      {when(r.hasAvatar, (
                        <AvatarCell role="none">
                          <Disc role="none" $ink={r.ink.is(...ROW_INKS)}><Initials $ink={r.ink.is(...ROW_INKS)} style={{ size: 12, lh: 16 }}>{r.avatar}</Initials></Disc>
                        </AvatarCell>
                      ))}
                      {onTitle ? (
                        <Texts role="none">
                          <TextLine role="none">
                            <LineTitle style={titleText}>{r.title}</LineTitle>
                            {when(r.hasAccessory, <Accessory $ink={r.ink.is(...ROW_INKS)} style={{ size: 12, lh: 16 }}>{r.accessory}</Accessory>)}
                          </TextLine>
                          <TextLine role="none">
                            <LineSubtitle $ink={r.ink.is(...ROW_INKS)} style={{ size: 12, lh: 16 }}>{r.subtitle}</LineSubtitle>
                            {when(r.hasBadge, <Badge role="none" $ink={r.ink.is(...ROW_INKS)}><BadgeText $ink={r.ink.is(...ROW_INKS)} style={{ size: 11, lh: 16 }}>{r.badge}</BadgeText></Badge>)}
                          </TextLine>
                        </Texts>
                      ) : (
                        <Texts role="none">
                          <Title style={{ ...titleText, ...lower }}>{r.title}</Title>
                          {when(r.hasSubtitle, <Subtitle $ink={r.ink.is(...ROW_INKS)} style={{ size: 12, lh: 16 }}>{r.subtitle}</Subtitle>)}
                        </Texts>
                      )}
                      {onTitle ? null : when(r.hasBadge, <Badge role="none" $ink={r.ink.is(...ROW_INKS)}><BadgeText $ink={r.ink.is(...ROW_INKS)} style={{ size: 11, lh: 16 }}>{r.badge}</BadgeText></Badge>)}
                      {onTitle ? null : when(r.hasAccessory, <Accessory $ink={r.ink.is(...ROW_INKS)} style={{ ...titleText, ...lower }}>{r.accessory}</Accessory>)}
                    </Line>
                  </Band>
                </Outer>
              </view>
            )}
          />
        )}
      </Body>
    </Rows>
  );
}
