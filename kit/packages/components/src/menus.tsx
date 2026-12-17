// Menus, context menus and selects: one list-like popup in the window's overlay layer
// (components.md, sections 10 to 12; docs/overlays.md).
//
// The popup appears complete and in place in the frame after the press that opens it, and is
// gone in the frame after it closes (D70): no motion. Items highlight under the pointer and with
// the keyboard (the one list-like place where the pointer changes anything); keys as on the Mac:
// Up and Down move, Home and End jump, typing a label's first letters moves to it, Return and
// Space choose, Escape, Tab and a press outside close. Focus goes into the popup when it opens
// and back to the trigger when it closes.
//
// Submenus, as AppKit's menus behave (measured in the macOS test VM, an NSMenu driven by
// synthetic pointer and key events; build/comp/vm/subprobe.swift):
//   - An item with a submenu opens it 200 ms after it is highlighted, by the pointer (resting or
//     still moving: AppKit opened it 207 to 215 ms after the pointer arrived, either way) or by
//     the arrow keys. A press on it, Right (the end direction), Return or Space open it at once
//     with its first item highlighted and the keys in it.
//   - The submenu's first row lines up with its item; it lies 5 pt over the menu's end edge
//     (AppKit: 5 pt) and flips to the start edge where the window has no room.
//   - Moving to another item closes the submenu at once (AppKit: 3 ms), unless the pointer is on
//     its way to the submenu: each move inside the triangle between the last point and the
//     submenu's near edge keeps it open for 450 ms (AppKit closed it 420 to 500 ms after the
//     pointer left the item, when the pointer was slow or stopped; a move at a normal speed
//     reached it). A move out of the triangle closes it at once, as AppKit did (27 ms).
//   - While the pointer is in the submenu, its item stays highlighted.
//   - Left (the start direction) closes the submenu and gives the keys back to the menu; Escape
//     and Tab close every level; typing selects inside the submenu as in the menu.
import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type KeyDownEvent, type OverlaySpec } from "@rouge-kit/react";
import { check, chevronDown, chevronRight, chevronsUpDown, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { pressable, type PressableProps } from "./Button.tsx";
import { useForced, useInPreview } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { formatShortcut } from "./shortcut-notation.ts";

/** One line of a menu: an item, a separator or a group's label. An item with `submenu` opens it. */
export type MenuEntry =
  | { value: string; label: string; icon?: IconData; shortcut?: string; disabled?: boolean; checked?: boolean; destructive?: boolean; submenu?: MenuEntry[] }
  | { separator: true }
  | { group: string };

type Item = Extract<MenuEntry, { value: string }>;
const isItem = (e: MenuEntry): e is Item => "value" in e;

// ---------------------------------------------------------------- the popup surface

// frosted-2 over the popup blur, a hairline, radius 12, the soft short shadow (the Shadows
// entry's candidate C), 4 pt above and below the rows.
const Surface = tiwi.view`
  flex flex-col py-1 min-w-40 rounded-xl corner-continuous bg-frosted-2 backdrop-blur-popup
  border-hairline border-line-1 dark:border-line-2
  shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]
`;
// Rows as tall as a button of the menu's row size (28 pt large, 24 pt regular: MenuRowSize),
// inset 4 pt from the surface, 10 pt sides; radius 8 at both (the surface's 12 less the 4 pt
// inset, so the corners are concentric; ours, the design file says 10). The 18 pt line sits in
// the middle: 5 pt above and below at 28, 3 pt at 24.
const Row = tiwi.view`
  flex flex-row items-center mx-1 ps-2.5 pe-2.5 rounded-lg corner-continuous text-primary
  highlighted:bg-fill-2 disabled:opacity-disabled
  ${{ tone: { normal: "", danger: "text-danger" } }}
`;
// The label keeps its own width; the spacer after it takes what is left (a growing label would
// count for nothing in the popup's width, which is its rows' widest).
const Label = tiwi.text`shrink-0`;
const Spacer = tiwi.view`grow`;
const Shortcut = tiwi.text`ms-8 shrink-0 text-secondary`;
const Slot = tiwi.view`flex items-center justify-center size-3.5 shrink-0 ${{ at: { lead: "me-2", trail: "ms-3 text-secondary" } }}`;
const Separator = tiwi.view`h-[0.5px] mx-3.5 my-1 bg-line-1`;
// A group label is as tall as a row: its 18 pt line 2 pt below the middle (6 and 4 pt at 28,
// 4 and 2 pt at 24), so it sits nearer the rows it names.
const GroupLabel = tiwi.text`ps-3.5 pe-3.5 text-tertiary`;

/** A menu's row size, from the control scale (scale.ts): a row is as tall as a button of that
 *  size. Large (28 pt) until the owner picks (canvas: "Menu: row height (compare)"). */
export type MenuRowSize = "regular" | "large";
export const DEFAULT_MENU_ROW: MenuRowSize = "large";
/** The height of a row (and a group label) at `size`, under the scale in effect. */
function useRowHeight(size: MenuRowSize) {
  return useMetrics(size).height;
}
// What a submenu is placed against: a zero-height line along its item's top, 4.5 pt above it and
// as wide as the surface (the row's 4 pt inset and the 0.5 pt edge each side), so the submenu
// opens at the surface's end edge (or, flipped, its start edge) with its first row on the item.
const SubAnchor = tiwi.view`absolute h-0`;

const TYPEAHEAD_MS = 1000;
/** An item's submenu opens this long after the item is highlighted (AppKit: 207 to 215 ms). */
export const SUBMENU_OPEN_MS = 200;
/** On the way to an open submenu, another item takes over after this long (AppKit: 420 to 500 ms). */
export const SUBMENU_GRACE_MS = 450;
/** How far a submenu lies over its menu's edge: the theme's --menu-submenu-overlap (AppKit: 5 pt). */
export const SUBMENU_OVERLAP = 5;

type Pt = [number, number];
/** Whether `p` is inside the triangle from `a` to the near edge of `r` ([x, y, w, h], window points). */
function towardRect(a: Pt, p: Pt, r: [number, number, number, number]) {
  const near = r[0] >= a[0] ? r[0] : r[0] + r[2];
  const b: Pt = [near, r[1]], c: Pt = [near, r[1] + r[3]];
  const side = (p1: Pt, p2: Pt, p3: Pt) => (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1]);
  const d1 = side(p, a, b), d2 = side(p, b, c), d3 = side(p, c, a);
  const neg = d1 < 0 || d2 < 0 || d3 < 0, pos = d1 > 0 || d2 > 0 || d3 > 0;
  return !(neg && pos);
}

interface ListProps {
  entries: MenuEntry[];
  /** The popup's accessible name. */
  label: string;
  role: "menu" | "listbox";
  overlay: OverlaySpec;
  /** The item highlighted when it opens. */
  initial?: string | null;
  /** A list box's chosen value: its row shows the check. */
  selected?: string;
  minWidth?: number;
  onPick: (value: string) => void;
  onClose: () => void;
  testID?: string;
  /** A submenu: Left gives the keys back to the menu it came from. */
  onBack?: () => void;
  /** A submenu: the pointer came into it. */
  onPointerInside?: () => void;
  /** A submenu: where it puts its key handler for the menu above, which keeps the focus and
   *  passes the keys on while the submenu has them. */
  keysTo?: { current: ((e: KeyDownEvent) => void) | null };
  /** The surface, for the menu above to read where it is. */
  surfaceRef?: { current: any };
  /** Previews only: this item's submenu shows. */
  openSubmenu?: string;
  /** The rows' size; a submenu takes its menu's. */
  rowSize: MenuRowSize;
}

/** The popup: a modal overlay with the rows, the highlight, the keys and any submenu. */
function MenuList({ entries, label, role, overlay, initial, selected, minWidth, onPick, onClose, testID, onBack, onPointerInside, keysTo, surfaceRef, openSubmenu, rowSize }: ListProps) {
  const rowH = useRowHeight(rowSize);
  const groupPad = (rowH - 18) / 2;
  const items = entries.filter(isItem);
  const enabled = items.filter((i) => !i.disabled);
  const [hi, setHi] = useState<string | null>(initial ?? openSubmenu ?? null);
  const [sub, setSub] = useState<{ value: string; keys: boolean } | null>(openSubmenu ? { value: openSubmenu, keys: false } : null);
  const typed = useRef({ text: "", at: 0 });
  const icons = items.some((i) => i.icon);
  const checks = role === "listbox" || items.some((i) => i.checked !== undefined);
  const subs = items.some((i) => i.submenu);
  const preview = useInPreview();
  const lk = useAnchorKey(testID);
  const subSurface = useRef<any>(null);
  // The keys stay with the top menu's focused list; while a submenu has them (opened by the
  // keys, or the pointer went into it) they are passed on to it.
  const childKeys = useRef<((e: KeyDownEvent) => void) | null>(null);
  const keysInSub = useRef(false);
  // Timers and the pointer's way toward an open submenu.
  const t = useRef({ open: null as ReturnType<typeof setTimeout> | null, grace: null as ReturnType<typeof setTimeout> | null, pending: null as string | null, prev: null as Pt | null, toward: false });
  useEffect(() => () => { if (t.current.open) clearTimeout(t.current.open); if (t.current.grace) clearTimeout(t.current.grace); }, []);

  const itemOf = (v: string | null) => (v == null ? undefined : items.find((i) => i.value === v));
  const clearOpen = () => { if (t.current.open) clearTimeout(t.current.open); t.current.open = null; };
  const clearGrace = () => { if (t.current.grace) clearTimeout(t.current.grace); t.current.grace = null; };
  const openSub = (v: string, keys: boolean) => { clearOpen(); clearGrace(); keysInSub.current = keys; setHi(v); setSub({ value: v, keys }); };
  // Highlight an item (the pointer or the keys): another item's submenu closes at once, this
  // one's opens after the delay.
  const highlight = (v: string | null) => {
    clearGrace();
    clearOpen();
    setHi(v);
    if (sub && sub.value !== v) { setSub(null); keysInSub.current = false; }
    const it = itemOf(v);
    if (v && it?.submenu && !it.disabled && sub?.value !== v) t.current.open = setTimeout(() => openSub(v, false), SUBMENU_OPEN_MS);
  };
  // A row lights under the pointer only once the pointer has moved over the menu (AppKit): a
  // menu that opens under a resting pointer (a submenu, or one opened from the keyboard) draws
  // no row lit in its first frame and none the frame after; the first move lights the row it
  // is over. The row the pointer rests on meanwhile is kept for that move.
  const moved = useRef(false);
  const resting = useRef<string | null>(null);
  const onRowHover = (v: string, over: boolean) => {
    if (!moved.current) {
      resting.current = over ? v : resting.current === v ? null : resting.current;
      return;
    }
    hoverRow(v, over);
  };
  const onMove = (at: { x: number; y: number }) => {
    if (!moved.current) {
      moved.current = true;
      if (resting.current) hoverRow(resting.current, true);
    }
    if (sub) onPointer(at);
  };
  const hoverRow = (v: string, over: boolean) => {
    if (!over) {
      if (sub) return; // the open submenu's item stays highlighted
      clearOpen();
      setHi((h) => (h === v ? null : h));
      return;
    }
    keysInSub.current = false;
    onPointerInside?.();
    if (sub && sub.value !== v && t.current.toward) {
      // On the way to the submenu: this item takes over only if the pointer stays out of it.
      t.current.pending = v;
      if (!t.current.grace) t.current.grace = setTimeout(() => { t.current.grace = null; highlight(t.current.pending); }, SUBMENU_GRACE_MS);
      return;
    }
    highlight(v);
  };
  const onPointer = ({ x, y }: { x: number; y: number }) => {
    const prev = t.current.prev;
    t.current.prev = [x, y];
    const r = subSurface.current ? native.rect(subSurface.current) : null;
    t.current.toward = !!(prev && r && towardRect(prev, [x, y], r));
    if (!t.current.toward && t.current.grace) { clearGrace(); highlight(t.current.pending); }
  };

  const move = (by: number) => {
    if (!enabled.length) return;
    const at = enabled.findIndex((i) => i.value === hi);
    const next = at < 0 ? (by > 0 ? 0 : enabled.length - 1) : Math.min(enabled.length - 1, Math.max(0, at + by));
    highlight(enabled[next].value);
  };
  const onKey = (e: KeyDownEvent) => {
    if (sub && keysInSub.current && childKeys.current) return childKeys.current(e);
    const it = itemOf(hi);
    switch (e.key) {
      case "ArrowDown": return move(1);
      case "ArrowUp": return move(-1);
      case "Home": return enabled.length && highlight(enabled[0].value);
      case "End": return enabled.length && highlight(enabled[enabled.length - 1].value);
      // The end and start directions: right and left while text runs left to right (Q86).
      case "ArrowRight":
        if (hi && it?.submenu && !it.disabled) openSub(hi, true);
        return;
      case "ArrowLeft":
        return onBack?.();
      case "Enter":
      case " ":
        if (hi && it?.submenu && !it.disabled) return openSub(hi, true);
        if (hi && enabled.some((i) => i.value === hi)) onPick(hi);
        else onClose();
        return;
      case "Escape":
      case "Tab":
        return onClose();
    }
    // Typing selects: the next enabled item whose label starts with what was typed within a second.
    const now = Date.now();
    const ty = typed.current;
    ty.text = now - ty.at < TYPEAHEAD_MS ? ty.text + e.key.toLowerCase() : e.key.toLowerCase();
    ty.at = now;
    const at = enabled.findIndex((i) => i.value === hi);
    const order = [...enabled.slice(at + (ty.text.length === 1 ? 1 : 0)), ...enabled.slice(0, at + (ty.text.length === 1 ? 1 : 0))];
    const found = order.find((i) => i.label.toLowerCase().startsWith(ty.text));
    if (found) highlight(found.value);
  };

  if (keysTo) keysTo.current = onKey;
  const subItem = sub ? itemOf(sub.value) : undefined;
  return (
    <Surface
      ref={surfaceRef}
      measure={!!surfaceRef}
      overlay={preview ? { ...overlay, modal: false } : overlay}
      onDismiss={overlay.modal ? onClose : undefined}
      onPointerMove={onMove}
      role={role}
      aria-label={label}
      testID={testID}
      style={minWidth ? { min_w: minWidth } : undefined}
    >
      <view
        focusable={!keysTo}
        keys={keysTo ? undefined : ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End", "Enter", " ", "Escape", "Tab", "*"]}
        onKeyDown={keysTo ? undefined : onKey}
        className="flex flex-col"
      >
        <IconContext.Provider value={{ size: 14, stroke: 1.75 }}>
          {entries.map((e, k) => {
            if ("separator" in e) return <Separator key={`s${k}`} role="separator" />;
            if ("group" in e) return <GroupLabel key={`g${k}`} role="none" style={{ pt: groupPad + 1, pb: groupPad - 1 }}>{e.group}</GroupLabel>;
            const on = role === "listbox" ? e.value === selected : !!e.checked;
            return (
              <Row
                key={e.value}
                $tone={e.destructive ? "danger" : "normal"}
                role={role === "menu" ? "menuitem" : "option"}
                aria-label={e.label}
                aria-selected={role === "listbox" ? on : undefined}
                aria-checked={role === "menu" && e.checked !== undefined ? on : undefined}
                aria-haspopup={e.submenu ? "menu" : undefined}
                aria-expanded={e.submenu ? sub?.value === e.value : undefined}
                highlighted={hi === e.value && !e.disabled}
                disabled={e.disabled}
                focusable={false}
                onHoverChange={(over: boolean) => { if (!e.disabled) onRowHover(e.value, over); else if (over && moved.current) highlight(null); }}
                onPress={e.disabled ? undefined : () => (e.submenu ? openSub(e.value, false) : onPick(e.value))}
                testID={`${lk}-${e.value}`}
                style={{ h: rowH }}
              >
                {icons ? <Slot $at="lead">{e.icon ? <Icon icon={e.icon} /> : null}</Slot> : null}
                <Label>{e.label}</Label>
                <Spacer />
                {e.shortcut ? <Shortcut>{formatShortcut(e.shortcut)}</Shortcut> : null}
                {checks ? <Slot $at="trail">{on ? <Icon icon={check} /> : null}</Slot> : null}
                {subs ? <Slot $at="trail">{e.submenu ? <Icon icon={chevronRight} /> : null}</Slot> : null}
                {e.submenu ? <SubAnchor style={{ abs: [-4.5, -4.5, -4.5, null] }} testID={`${lk}-${e.value}-at`} role="none" /> : null}
              </Row>
            );
          })}
        </IconContext.Provider>
      </view>
      {sub && subItem?.submenu ? (
        <MenuList
          key={`${sub.value}${sub.keys ? "-keys" : ""}`}
          entries={subItem.submenu}
          label={subItem.label}
          role="menu"
          overlay={{ anchor: `${lk}-${sub.value}-at`, side: "end", align: "start", gap: -SUBMENU_OVERLAP, fit: true, restore: false }}
          initial={sub.keys ? subItem.submenu.filter(isItem).find((i) => !i.disabled)?.value ?? null : null}
          keysTo={childKeys}
          onPick={onPick}
          onClose={onClose}
          onBack={() => { keysInSub.current = false; setSub(null); }}
          onPointerInside={() => { clearGrace(); clearOpen(); keysInSub.current = true; setHi(sub.value); }}
          surfaceRef={subSurface}
          rowSize={rowSize}
          testID={`${lk}-${sub.value}-menu`}
        />
      ) : null}
    </Surface>
  );
}

/** A stable key for an element an overlay is placed against: the caller's test id, or ours. */
function useAnchorKey(testID?: string) {
  const id = useId();
  return testID ?? `kit-anchor${id.replace(/[^a-zA-Z0-9]/g, "")}`;
}

// ---------------------------------------------------------------- Menu

export interface MenuProps {
  /** The trigger: given the props that open the menu, it renders a button with them. */
  trigger: (props: { onPress: () => void; open: boolean; popup: "menu"; testID: string }) => ReactNode;
  entries: MenuEntry[];
  /** The popup's accessible name (usually the trigger's). */
  label: string;
  onAction: (value: string) => void;
  /** Along the trigger's bottom edge: its start (default), centre or end. */
  align?: "start" | "center" | "end";
  /** Previews only: open. */
  defaultOpen?: boolean;
  /** Previews only: open, with this item's submenu showing. */
  defaultSubmenu?: string;
  /** The rows' size, for the menu and its submenus (default large, 28 pt). */
  rowSize?: MenuRowSize;
  testID?: string;
}

/** A button that opens a menu of actions below it. */
export function Menu({ trigger, entries, label, onAction, align = "start", defaultOpen, defaultSubmenu, rowSize = DEFAULT_MENU_ROW, testID }: MenuProps) {
  const [open, setOpen] = useState(!!defaultOpen || !!defaultSubmenu);
  const key = useAnchorKey(testID);
  return (
    <>
      {trigger({ onPress: () => setOpen(true), open, popup: "menu", testID: key })}
      {open ? (
        <MenuList
          entries={entries}
          label={label}
          role="menu"
          overlay={{ anchor: key, side: "bottom", align, gap: 2, modal: true, fit: true }}
          onPick={(v) => { setOpen(false); onAction(v); }}
          onClose={() => setOpen(false)}
          openSubmenu={defaultSubmenu}
          rowSize={rowSize}
          testID={`${key}-menu`}
        />
      ) : null}
    </>
  );
}

// ---------------------------------------------------------------- ContextMenu

export interface ContextMenuProps {
  entries: MenuEntry[];
  label: string;
  onAction: (value: string) => void;
  children: ReactNode;
  /** Previews only: open at this point in the window. */
  defaultAt?: [number, number];
  /** The rows' size, for the menu and its submenus (default large, 28 pt). */
  rowSize?: MenuRowSize;
  testID?: string;
}

/** A menu that opens at the pointer on a secondary press (right-click, Control-click) over its children. */
export function ContextMenu({ entries, label, onAction, children, defaultAt, rowSize = DEFAULT_MENU_ROW, testID }: ContextMenuProps) {
  const [at, setAt] = useState<[number, number] | null>(defaultAt ?? null);
  return (
    <view className="flex flex-col" onContextMenu={(p: { x: number; y: number }) => setAt([p.x, p.y])} testID={testID}>
      {children}
      {at ? (
        <MenuList
          // A new opening is a new menu (its rows light only after the pointer moves over it).
          key={at.join(",")}
          entries={entries}
          label={label}
          role="menu"
          overlay={{ at, side: "end", align: "start", gap: 0, modal: true, restore: false }}
          onPick={(v) => { setAt(null); onAction(v); }}
          onClose={() => setAt(null)}
          rowSize={rowSize}
          testID={testID && `${testID}-menu`}
        />
      ) : null}
    </view>
  );
}

// ---------------------------------------------------------------- Select

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface SelectProps extends Omit<PressableProps, "onPress" | "popup" | "isDefault" | "isCancel"> {
  /** The accessible name (a visible label is the caller's). */
  label: string;
  options: (SelectOption | { separator: true } | { group: string })[];
  value?: string;
  defaultValue?: string;
  onChange?: (value: string) => void;
  /** Where the list opens: below the trigger (default), or over it with the chosen item where
   *  the trigger's label is, as macOS's pop-up button does. Both are shown in the canvas for the
   *  owner to choose. */
  placement?: "below" | "over";
  size?: ControlSize;
  /** A fixed width for the trigger; by default it fits its label. */
  width?: number;
  /** Previews only: open. */
  defaultOpen?: boolean;
  /** The list's row size (default large, 28 pt), independent of the trigger's `size`. */
  rowSize?: MenuRowSize;
}

// The trigger: the base button's fill and state ladder, the chosen label, and a chevron.
const Trigger = tiwi.view`
  relative flex flex-row items-center justify-between min-w-0 corner-continuous
  text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
`;
const Value = tiwi.text`truncate`;
const Chevron = tiwi.view`flex items-center justify-center shrink-0 text-secondary`;
// Where the list goes when it opens over the trigger (a zero-size point the overlay is placed
// against): the chosen row's label over the trigger's label.
const Point = tiwi.view`absolute size-0`;

/** The list starts 4.5 pt into the surface: its 0.5 pt edge and 4 pt of padding (Surface,
 *  Row above); rows and group labels are the row size's height, a separator 8.5 pt. */
const LIST_PAD = 4.5;
/** From the surface's outer edge to a row's label: the 0.5 pt edge, the row's inset and side padding. */
const LABEL_INSET = 0.5 + 4 + 10;

export function Select({ label, options, value, defaultValue, onChange, placement = "below", size: sizeGiven, width, defaultOpen, rowSize = DEFAULT_MENU_ROW, ...p }: SelectProps) {
  const forced = useForced(p.forceState);
  const m = useMetrics(useControlSize(sizeGiven));
  const ROW = useRowHeight(rowSize);
  const [own, setOwn] = useState(defaultValue ?? value ?? "");
  const current = value ?? own;
  const [open, setOpen] = useState<{ width: number } | null>(defaultOpen ? { width: width ?? 0 } : null);
  const key = useAnchorKey(p.testID);
  const ref = useRef<any>(null);
  const items = options.filter((o): o is SelectOption => "value" in o);
  const chosen = items.find((o) => o.value === current);

  // Opening needs the trigger's width (the list is at least as wide), read before the list is
  // drawn so its first frame is the right size (D70).
  const show = async () => {
    const r = ref.current ? await native.rect(ref.current) : null;
    setOpen({ width: r ? r[2] : width ?? 0 });
  };
  const pick = (v: string) => {
    setOpen(null);
    if (value === undefined) setOwn(v);
    onChange?.(v);
  };

  // Over the trigger: the chosen row's centre on the trigger's centre, its label on the
  // trigger's label. The index counts the rows above, separators and group labels included.
  let above = 0;
  for (const o of options) {
    if ("value" in o && o.value === current) break;
    above += "separator" in o ? 8.5 : ROW;
  }
  const over = placement === "over";
  const at = { abs: [m.pad - LABEL_INSET, (m.height - ROW) / 2 - (LIST_PAD + above)] };

  return (
    <>
      <Trigger
        ref={ref}
        style={{ ...controlStyle(m), ...(width ? { w: width } : {}) }}
        {...pressable({ ...p, label, popup: "listbox", open: !!open || forced.open, onPress: show }, forced)}
        testID={key}
      >
        <Value style={labelStyle(m)}>{chosen?.label ?? ""}</Value>
        <Chevron><Icon icon={over ? chevronsUpDown : chevronDown} size={m.icon} stroke={1.75} /></Chevron>
        {over ? <Point style={at} testID={`${key}-at`} role="none" /> : null}
      </Trigger>
      {open ? (
        <MenuList
          entries={options as MenuEntry[]}
          label={label}
          role="listbox"
          selected={current}
          initial={current || null}
          minWidth={over ? open.width + 2 * (LABEL_INSET - m.pad) : open.width}
          overlay={over
            ? { anchor: `${key}-at`, side: "end", align: "start", gap: 0, modal: true, restore: false }
            : { anchor: key, side: "bottom", align: "start", gap: 2, modal: true, fit: true }}
          onPick={pick}
          onClose={() => setOpen(null)}
          rowSize={rowSize}
          testID={`${key}-list`}
        />
      ) : null}
    </>
  );
}
