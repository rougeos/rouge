// The list: one column of rows, each with an optional icon, a title, an optional subtitle under
// it and an optional accessory at the end (a count, a size, a date), with single or multiple
// selection kept as AppKit's table view keeps it (selection.ts). The table's single-column
// sibling: the same selection, keys, insets and looks (Table.tsx has what was measured).
//
// Ours: rows 20, 24 and 28 pt by control size (the table's), 40 pt when any row has a subtitle
// (a 13 pt title over a 12 pt subtitle); a 16 pt icon in a 22 pt column, as the sidebar's.
import type { Icon as IconData } from "@rouge-kit/icons";
import { TemplateList, when } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useMemo, useRef } from "react";
import { useForced, type ForcedState } from "./preview.tsx";
import { SCALE, type ControlSize, DEFAULT_SIZE, labelStyle } from "./scale.ts";
import { runPosition, SELECTABLE_KEYS, useSelectable } from "./selectable.ts";
import type { SelectionMode } from "./selection.ts";
import { strings as defaultStrings } from "./strings.ts";

export interface ListItem {
  id: string;
  title: string;
  subtitle?: string;
  icon?: IconData;
  /** Short text at the row's end, in secondary ink with digits of equal width. */
  accessory?: string | number;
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
  /** As the table's and the sidebar's: `fill` (default) or `accent` while focused. */
  look?: "fill" | "accent";
  /** The list's accessible name. */
  label: string;
  emptyText?: string;
  className?: string;
  testID?: string;
  /** Previews only: `focus` draws the list as keyboard-focused. */
  forceState?: readonly ForcedState[];
}

const ROW_HEIGHTS: Record<ControlSize, number> = { small: 20, regular: 24, large: 28 };
const TWO_LINE_HEIGHT = 40;
const SELS = ["rest", "off", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab"] as const;
type Sel = (typeof SELS)[number];

interface Rec {
  key: string;
  title: string;
  subtitle: string;
  hasSubtitle: boolean;
  glyph: IconData | null;
  hasIcon: boolean;
  accessory: string;
  hasAccessory: boolean;
  selected: boolean;
  sel: Sel;
  band: "even" | "odd";
  onAccent: boolean;
}

const Rows = tiwi.view`flex flex-col min-h-0 grow rounded-lg corner-continuous focus-visible:ring-2 ring-focus-ring ring-inset`;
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
      a1: "rounded-md bg-accent text-on-accent inactive:bg-fill-2 inactive:text-primary",
      at: "rounded-t-md bg-accent text-on-accent inactive:bg-fill-2 inactive:text-primary",
      am: "bg-accent text-on-accent inactive:bg-fill-2 inactive:text-primary",
      ab: "rounded-b-md bg-accent text-on-accent inactive:bg-fill-2 inactive:text-primary",
    },
  }}
`;
const IconCell = tiwi.view`w-[22px] h-full shrink-0 items-center justify-center`;
// Takes the width left (from zero, so a long title truncates instead of pushing the row wider).
const Texts = tiwi.view`flex flex-col w-0 grow min-w-0 justify-center`;
const Title = tiwi.text`w-full min-w-0 truncate`;
const Subtitle = tiwi.text`w-full min-w-0 truncate text-secondary ${{ on: "text-on-accent inactive:text-secondary" }}`;
const Accessory = tiwi.text`shrink-0 ms-2 text-secondary tabular-nums ${{ on: "text-on-accent inactive:text-secondary" }}`;

const ICON = { w: 16, h: 16, shrink: 0 } as const;

export function List({
  items, selectionMode = "single", selected, defaultSelected, onSelectionChange, size = DEFAULT_SIZE, rowHeight: rowHeightProp,
  alternating = false, look = "fill", label, emptyText = defaultStrings.noItems, className, testID = "list", forceState,
}: ListProps) {
  const forced = useForced(forceState);
  const m = SCALE.sizes[size];
  const twoLine = useMemo(() => items.some((i) => i.subtitle), [items]);
  const rowHeight = rowHeightProp ?? (twoLine ? TWO_LINE_HEIGHT : ROW_HEIGHTS[size]);
  const order = useMemo(() => items.map((i) => i.id), [items]);
  const disabled = useMemo(() => new Set(items.filter((i) => i.disabled).map((i) => i.id)), [items]);
  const byKey = useMemo(() => new Map(items.map((i) => [i.id, i])), [items]);
  const s = useSelectable({
    order, disabled, rowHeight, mode: selectionMode, selected, defaultSelected, onSelectionChange,
    text: (k) => byKey.get(k)?.title ?? "",
  });
  const focused = s.focused || !!forced.forceState?.includes("focus");
  const accent = look === "accent" && focused;

  const cache = useRef(new Map<string, { item: ListItem; sig: string; rec: Rec }>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, { item: ListItem; sig: string; rec: Rec }>();
    const out = items.map((it, i) => {
      const on = s.state.selected.has(it.id);
      const sel: Sel = it.disabled ? "off" : !on ? "rest" : (`${accent ? "a" : "f"}${{ one: "1", top: "t", mid: "m", bot: "b" }[runPosition(order, s.state.selected, i)]}` as Sel);
      const band = alternating && i % 2 === 1 ? "odd" : "even";
      const sig = `${sel}${band}`;
      const old = cache.current.get(it.id);
      if (old && old.item === it && old.sig === sig) { next.set(it.id, old); return old.rec; }
      const rec: Rec = {
        key: it.id, title: it.title, subtitle: it.subtitle ?? "", hasSubtitle: !!it.subtitle, glyph: it.icon ?? null, hasIcon: !!it.icon,
        accessory: it.accessory != null ? String(it.accessory) : "", hasAccessory: it.accessory != null && it.accessory !== "",
        selected: on, sel, band, onAccent: on && accent,
      };
      next.set(it.id, { item: it, sig, rec });
      return rec;
    });
    cache.current = next;
    return out;
  }, [items, order, s.state.selected, accent, alternating]);

  const titleText = { size: m.text, lh: m.line };
  // 12 pt text sits high in its line: lowered as the small controls' labels are (scale.ts `lower`).
  const lower = twoLine ? undefined : labelStyle(m);
  return (
    <Rows
      ref={s.wrapRef}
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
            className="grow min-h-0 w-full"
            testID={`${testID}-list`}
            row={(r) => (
              <view role="none" className="w-full" style={{ h: rowHeight }}>
                <Outer role="none">
                  <Band role="none" $band={r.band.is("even", "odd")}>
                    <Line
                      $sel={r.sel.is(...SELS)}
                      role="option"
                      testID={`${testID}-${r.key}`}
                      aria-label={r.title}
                      aria-selected={r.selected}
                      focusable={false}
                      onPress={(e: { shift?: boolean; cmd?: boolean; alt?: boolean }) =>
                        s.live.current(String(r.key), { shift: !!e?.shift, cmd: !!e?.cmd, alt: !!e?.alt })}
                    >
                      {when(r.hasIcon, <IconCell role="none"><icon glyph={r.glyph} stroke={1.75} style={ICON} /></IconCell>)}
                      <Texts role="none">
                        <Title style={{ ...titleText, ...lower }}>{r.title}</Title>
                        {when(r.hasSubtitle, <Subtitle $on={r.onAccent} style={{ size: 12, lh: 16 }}>{r.subtitle}</Subtitle>)}
                      </Texts>
                      {when(r.hasAccessory, <Accessory $on={r.onAccent} style={{ ...titleText, ...lower }}>{r.accessory}</Accessory>)}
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
