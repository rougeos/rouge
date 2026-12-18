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
//   - The submenu's first row lines up with its item; it opens 1 pt past the menu's end edge
//     and flips to the start edge where the window has no room. (AppKit lays it 5 pt over the
//     edge, measured; the owner asked for a point of space between the two, 2026-12-18, T125.)
//   - Moving to another item closes the submenu at once (AppKit: 3 ms), unless the pointer is on
//     its way to the submenu (the safe triangle; the owner asked for it by name, 2026-12-18,
//     T141). The triangle runs from the apex, the last point the pointer was accepted at, to the
//     submenu's two near corners (top and bottom of the edge that faces the menu, on whichever
//     side it opened). While the pointer has not yet left the submenu's own item the apex
//     follows it. Once it is over another row (or a separator, a disabled row, the menu's
//     padding or the gap), each move of at least APEX_STEP points from the apex is judged: inside
//     the triangle, the apex moves up to it, the highlight and the submenu stay, and the pause
//     allowed restarts; outside, the row under the pointer takes the highlight at once. Moves
//     shorter than APEX_STEP are not judged, so that the pointer's own jitter (a step of a point
//     straight down on the way along a steep diagonal) does not count as leaving. A pointer that
//     stops inside the triangle over another row hands it the highlight after SUBMENU_GRACE_MS.
//     (AppKit closed its submenu 420 to 500 ms after the pointer left the item when the pointer
//     was slow or stopped, measured in the macOS test VM for T061; a move at a normal speed
//     reached it, and a move out of the triangle closed it at once, 27 ms.) Every level of nested
//     submenus has its own triangle.
//   - While the pointer is in the submenu, its item stays highlighted.
//   - Left (the start direction) closes the submenu and gives the keys back to the menu; Escape
//     and Tab close every level; typing selects inside the submenu as in the menu.
//
// Every row of every menu, context menu and submenu is as tall as a regular control (24 pt; the
// owner, 2026-12-18, T125); a select's rows are as tall as its own trigger, so that the chosen
// row lies over the trigger with its text in the same place (AppKit gives a pop-up button's menu
// the button's font). The menu bar (MenuBar) opens one menu at a time and, while one is open,
// moves to another title under the pointer or with Left and Right, as AppKit's does.
import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type KeyDownEvent, type OverlaySpec, type TrackEvent } from "@rouge-kit/react";
import { check, chevronRight, chevronsUpDown, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { pressable, type PressableProps } from "./Button.tsx";
import { useForced, useInPreview } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlMetrics, type ControlSize } from "./scale.ts";
import { formatShortcut } from "./shortcut-notation.ts";

/** One line of a menu: an item, a separator or a group's label. An item with `submenu` opens it. */
export type MenuEntry =
  | { value: string; label: string; icon?: IconData; shortcut?: string; disabled?: boolean; checked?: boolean; destructive?: boolean; submenu?: MenuEntry[] }
  | { separator: true }
  | { group: string };

type Item = Extract<MenuEntry, { value: string }>;
const isItem = (e: MenuEntry): e is Item => "value" in e;

// ---------------------------------------------------------------- the popup surface

// frosted-2 over the popup blur, a hairline, radius 12, the soft short shadow (shadow-menu: the
// Shadows entry's candidate C in light), 4 pt above and below the rows.
const Surface = tiwi.view`
  flex flex-col py-1 min-w-40 rounded-xl corner-continuous bg-frosted-2 backdrop-blur-popup
  border-hairline border-line-1 dark:border-line-2
  shadow-menu
`;
// Rows as tall as a control of the menu's size (MENU_SIZE: regular, 24 pt; a select's list takes
// its trigger's size), with its text size and line; inset 4 pt from the surface, 10 pt sides;
// radius 8 (the surface's 12 less the 4 pt inset, so the corners are concentric). At 24 pt the
// 18 pt line has 3 pt above and below.
const Row = tiwi.view`
  flex flex-row items-center mx-1 ps-2.5 pe-2.5 rounded-lg corner-continuous text-primary
  highlighted:bg-fill-2 disabled:opacity-disabled
  ${{ tone: { normal: "", danger: "text-danger" } }}
`;
// The label keeps its own width; the spacer after it takes what is left (a growing label would
// count for nothing in the popup's width, which is its rows' widest).
const Label = tiwi.text`shrink-0`;
const Spacer = tiwi.view`grow`;
// A shortcut is lighter than its label (tertiary; the owner, 2026-12-18, T125).
const Shortcut = tiwi.text`ms-8 shrink-0 text-tertiary`;
const Slot = tiwi.view`flex items-center justify-center size-3.5 shrink-0 ${{ at: { lead: "me-2", trail: "ms-3 text-secondary" } }}`;
const Separator = tiwi.view`h-[0.5px] mx-3.5 my-1 bg-line-1`;
// A group label is as tall as a row: its line 1 pt below the middle (4 and 2 pt at 24), so it
// sits nearer the rows it names.
const GroupLabel = tiwi.text`ps-3.5 pe-3.5 text-tertiary`;

/** The size of every menu's rows, from the control scale (scale.ts): a row is as tall as a
 *  control of that size and has its text (regular: 24 pt, 13 / 18). One size for every menu,
 *  context menu, submenu and menu bar menu (the owner, 2026-12-18, T125). */
export const MENU_SIZE: ControlSize = "regular";
// What a submenu is placed against: a zero-height line along its item's top, 4.5 pt above it and
// as wide as the surface (the row's 4 pt inset and the 0.5 pt edge each side), so the submenu
// opens past the surface's end edge (or, flipped, its start edge) with its first row on the item.
const SubAnchor = tiwi.view`absolute h-0`;

const TYPEAHEAD_MS = 1000;
/** An item's submenu opens this long after the item is highlighted (AppKit: 207 to 215 ms). */
export const SUBMENU_OPEN_MS = 200;
/** On the way to an open submenu, a pointer that stops over another item hands it the highlight
 *  after this long (AppKit: 420 to 500 ms, measured). */
export const SUBMENU_GRACE_MS = 450;
/** How far the pointer moves from the triangle's apex before the move is judged (points). */
export const APEX_STEP = 4;
/** The space between a menu's edge and its submenu's: the theme's --menu-submenu-gap. AppKit lays
 *  a submenu 5 pt over its menu (measured); the owner asked for a point between them (T125). */
export const SUBMENU_GAP = 1;

type Pt = [number, number];
const far = (a: Pt, p: Pt) => Math.hypot(p[0] - a[0], p[1] - a[1]) >= APEX_STEP;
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
  size: ControlSize;
  /** In a menu bar: Left or Right that the menu does not use moves to the menu before or after. */
  onSide?: (dir: 1 | -1) => void;
  /** More in the popup's overlay (a menu bar's live titles). */
  extra?: ReactNode;
  /** Where it puts its handle for a held press (useHold): the press's moves and its release. */
  drive?: { current: Drive | null };
}

/** A menu's handle for a pointer held down since its trigger's press: the trigger has the press,
 *  so the menu hears its moves and its release from it, in window points (useHold). */
interface Drive {
  move: (p: Pt) => void;
  /** Chose an item; or was released over the menu on no item (a separator, a disabled row, an
   *  item with a submenu); or over none of its levels. */
  up: (p: Pt) => "chose" | "inside" | "none";
}
const inside = (r: [number, number, number, number] | null | undefined, p: Pt) => !!r && p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3];

/** The popup: a modal overlay with the rows, the highlight, the keys and any submenu. */
function MenuList({ entries, label, role, overlay, initial, selected, minWidth, onPick, onClose, testID, onBack, onPointerInside, keysTo, surfaceRef, openSubmenu, size, onSide, extra, drive }: ListProps) {
  const m = useMetrics(size);
  const groupPad = (m.height - m.line) / 2;
  const text = { size: m.text, lh: m.line };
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
  // Timers and the pointer's way toward an open submenu: the triangle's apex, the apex before it
  // (to judge the move that brought the pointer onto another row), and the row (or none: a
  // disabled row) waiting to take the highlight while the pointer is on its way.
  const t = useRef({
    open: null as ReturnType<typeof setTimeout> | null, grace: null as ReturnType<typeof setTimeout> | null,
    pending: undefined as string | null | undefined, apex: null as Pt | null, back: null as Pt | null,
  });
  useEffect(() => () => { if (t.current.open) clearTimeout(t.current.open); if (t.current.grace) clearTimeout(t.current.grace); }, []);

  const itemOf = (v: string | null) => (v == null ? undefined : items.find((i) => i.value === v));
  const clearOpen = () => { if (t.current.open) clearTimeout(t.current.open); t.current.open = null; };
  const clearGrace = () => { if (t.current.grace) clearTimeout(t.current.grace); t.current.grace = null; };
  // The row waiting on the way to the submenu takes the highlight once the pointer has stopped
  // for SUBMENU_GRACE_MS (restarted by every move judged inside the triangle).
  const startGrace = () => {
    clearGrace();
    t.current.grace = setTimeout(() => { t.current.grace = null; const v = t.current.pending; if (v !== undefined) highlight(v); }, SUBMENU_GRACE_MS);
  };
  const openSub = (v: string, keys: boolean) => { clearOpen(); clearGrace(); keysInSub.current = keys; setHi(v); setSub({ value: v, keys }); };
  // Highlight an item (the pointer or the keys): another item's submenu closes at once, this
  // one's opens after the delay.
  const highlight = (v: string | null) => {
    clearGrace();
    clearOpen();
    t.current.pending = undefined;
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
    onPointer(at);
  };
  // The pointer over a row (`v`; null for a disabled one). With a submenu open and the pointer
  // on its way there, the row waits; otherwise it takes the highlight at once.
  const enterRow = (v: string | null) => {
    if (sub && sub.value !== v) {
      // The move that brought the pointer here, if it was long enough to judge (a jump), and
      // otherwise the moves that follow.
      const r = subRect(), a = t.current.back, p = t.current.apex;
      if (t.current.pending === undefined && r && a && p && far(a, p) && !towardRect(a, p, r)) { highlight(v); return; }
      t.current.pending = v;
      if (!t.current.grace) startGrace();
      return;
    }
    highlight(v);
  };
  const hoverRow = (v: string, over: boolean) => {
    if (!over) {
      if (sub) {
        // The open submenu's item stays highlighted; a row the pointer leaves no longer waits.
        if (t.current.pending === v) { t.current.pending = undefined; clearGrace(); }
        return;
      }
      clearOpen();
      setHi((h) => (h === v ? null : h));
      return;
    }
    keysInSub.current = false;
    onPointerInside?.();
    if (sub && sub.value === v) { t.current.pending = undefined; clearGrace(); return; }
    enterRow(v);
  };
  const onDisabledHover = (v: string, over: boolean) => {
    if (!moved.current) return;
    if (over) enterRow(null);
    else if (sub && t.current.pending === null) { t.current.pending = undefined; clearGrace(); }
  };
  // Every move over the menu: the safe triangle toward an open submenu (see the top of the file).
  const subRect = () => (sub && subSurface.current ? native.rect(subSurface.current) : null);
  const onPointer = ({ x, y }: { x: number; y: number }) => {
    const p: Pt = [x, y];
    const r = subRect();
    if (!r || !t.current.apex || t.current.pending === undefined) {
      // No submenu, or the pointer has not yet gone over another row: the apex follows it.
      t.current.back = t.current.apex;
      t.current.apex = p;
      return;
    }
    if (x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]) return; // in the submenu
    const a = t.current.apex;
    if (!far(a, p)) return;
    if (towardRect(a, p, r)) {
      t.current.apex = p;
      startGrace();
    } else {
      highlight(t.current.pending);
    }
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
        else onSide?.(1);
        return;
      case "ArrowLeft":
        return onBack ? onBack() : onSide?.(-1);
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

  // A held press (useHold): its moves go through the same hover and triangle as the pointer's
  // own, the row under it found from the rows' drawn rects; then on to an open submenu.
  const own = useRef<any>(null);
  const rows = useRef<Record<string, any>>({});
  const under = useRef<string | null>(null);
  const childDrive = useRef<Drive | null>(null);
  const rowAt = (p: Pt) => (inside(own.current ? native.rect(own.current) : null, p) ? items.find((e) => inside(rows.current[e.value] ? native.rect(rows.current[e.value]) : null, p)) : undefined);
  const hoverAny = (e: Item, over: boolean) => (e.disabled ? onDisabledHover(e.value, over) : onRowHover(e.value, over));
  const mine = useRef<Drive | null>(null);
  if (drive) {
    drive.current = mine.current = {
      move: (p) => {
        onMove({ x: p[0], y: p[1] });
        const e = rowAt(p);
        if ((e?.value ?? null) !== under.current) {
          const was = itemOf(under.current);
          under.current = e?.value ?? null;
          if (was) hoverAny(was, false);
          if (e) hoverAny(e, true);
        }
        childDrive.current?.move(p);
      },
      up: (p) => {
        const r = childDrive.current?.up(p) ?? "none";
        if (r !== "none") return r;
        if (!inside(own.current ? native.rect(own.current) : null, p)) return "none";
        const e = rowAt(p);
        if (e && !e.disabled && !e.submenu) { onPick(e.value); return "chose"; }
        return "inside";
      },
    };
  }
  // Cleared when this list goes, unless a list that replaced it has already put its own.
  useEffect(() => () => { if (drive && drive.current === mine.current) drive.current = null; }, []);
  const subItem = sub ? itemOf(sub.value) : undefined;
  return (
    <Surface
      ref={(n: any) => { own.current = n; if (surfaceRef) surfaceRef.current = n; }}
      measure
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
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {entries.map((e, k) => {
            if ("separator" in e) return <Separator key={`s${k}`} role="separator" />;
            if ("group" in e) return <GroupLabel key={`g${k}`} role="none" style={{ ...text, pt: groupPad + 1, pb: groupPad - 1 }}>{e.group}</GroupLabel>;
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
                onHoverChange={(over: boolean) => { if (!e.disabled) onRowHover(e.value, over); else onDisabledHover(e.value, over); }}
                onPress={e.disabled ? undefined : () => (e.submenu ? openSub(e.value, false) : onPick(e.value))}
                testID={`${lk}-${e.value}`}
                ref={(n: any) => { rows.current[e.value] = n; }}
                measure
                style={{ ...text, h: m.height }}
              >
                {icons ? <Slot $at="lead" style={slot(m)}>{e.icon ? <Icon icon={e.icon} /> : null}</Slot> : null}
                <Label style={labelStyle(m)}>{e.label}</Label>
                <Spacer />
                {e.shortcut ? <Shortcut>{formatShortcut(e.shortcut)}</Shortcut> : null}
                {checks ? <Slot $at="trail" style={slot(m)}>{on ? <Icon icon={check} /> : null}</Slot> : null}
                {subs ? <Slot $at="trail" style={slot(m)}>{e.submenu ? <Icon icon={chevronRight} /> : null}</Slot> : null}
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
          overlay={{ anchor: `${lk}-${sub.value}-at`, side: "end", align: "start", gap: SUBMENU_GAP, fit: true, restore: false }}
          initial={sub.keys ? subItem.submenu.filter(isItem).find((i) => !i.disabled)?.value ?? null : null}
          keysTo={childKeys}
          onPick={onPick}
          onClose={onClose}
          onBack={() => { keysInSub.current = false; setSub(null); }}
          onPointerInside={() => { clearGrace(); clearOpen(); t.current.pending = undefined; keysInSub.current = true; setHi(sub.value); }}
          surfaceRef={subSurface}
          drive={childDrive}
          size={size}
          // Right on an item with no submenu goes on to the next menu of a menu bar.
          onSide={onSide ? (d) => { if (d > 0) onSide(d); } : undefined}
          testID={`${lk}-${sub.value}-menu`}
        />
      ) : null}
      {extra}
    </Surface>
  );
}

/** An icon slot as large as the size's icon. */
const slot = (m: ControlMetrics) => ({ w: m.icon, h: m.icon });

/** A stable key for an element an overlay is placed against: the caller's test id, or ours. */
function useAnchorKey(testID?: string) {
  const id = useId();
  return testID ?? `kit-anchor${id.replace(/[^a-zA-Z0-9]/g, "")}`;
}

// ---------------------------------------------------------------- one gesture

/** How far a held pointer may move from its press and still be a click (points). */
const CLICK_SLOP = 4;

/**
 * Press, drag and release in one gesture, as AppKit's menus take it: the trigger's press opens
 * the menu at once; while the button is held, the menu follows the pointer as if it were over it
 * (rows light, submenus open, the safe triangle holds), and the release decides:
 *   - on an item (at any level, one without a submenu): chooses it;
 *   - on the menu but on no item (a separator, a disabled row, an item with a submenu): the menu
 *     stays open;
 *   - with the pointer within CLICK_SLOP of the press (a click), or back on the trigger: the menu
 *     stays open, to be used by the pointer or the keys;
 *   - anywhere else: the menu closes.
 * The press stays with the trigger (the renderer ends a held press when a modal opens), so the
 * menu is not modal while the button is held, and becomes modal on the release if it stays open.
 * Its moves come as the trigger's travel from the press, made window points from the trigger's
 * drawn rect (`ref`, with `measure`).
 */
function useHold(ref: { current: any }, opts: { open: () => void; close: () => void; onTrigger?: (p: Pt) => boolean; moveExtra?: (p: Pt) => void }) {
  const drive = useRef<Drive | null>(null);
  const [held, setHeld] = useState(false);
  const g = useRef<{ start: Pt; moved: boolean } | null>(null);
  const quiet = useRef(0);
  const onTrack = (e: TrackEvent) => {
    if (e.phase === "down") {
      const r = ref.current ? native.rect(ref.current) : null;
      g.current = { start: [(r ? r[0] : 0) + e.x, (r ? r[1] : 0) + e.y], moved: false };
      quiet.current = Number.POSITIVE_INFINITY;
      setHeld(true);
      opts.open();
      return;
    }
    const s = g.current;
    if (!s) return;
    const p: Pt = [s.start[0] + e.dx, s.start[1] + e.dy];
    if (Math.hypot(e.dx, e.dy) > CLICK_SLOP) s.moved = true;
    if (e.phase === "move") {
      if (!s.moved) return;
      opts.moveExtra?.(p);
      drive.current?.move(p);
      return;
    }
    g.current = null;
    setHeld(false);
    // The trigger's own press runs on this release too (inside it): it is this gesture's.
    quiet.current = Date.now() + 300;
    if (e.canceled) return opts.close();
    if (!s.moved) return;
    const r = drive.current?.up(p) ?? "none";
    if (r === "none" && !(opts.onTrigger ?? (() => inside(ref.current ? native.rect(ref.current) : null, p)))(p)) opts.close();
  };
  /** Whether a press of the trigger now is the gesture's own (and so does nothing more). */
  const ours = () => Date.now() < quiet.current;
  return { drive, held, onTrack, ours };
}

// ---------------------------------------------------------------- Menu

/** What a menu's trigger (or a menu bar's title) is given: spread on a pressable control. */
export interface MenuTriggerProps {
  onPress: () => void;
  /** Opens the menu on the press and follows the held pointer into it (useHold). */
  onTrack: (e: TrackEvent) => void;
  open: boolean;
  popup: "menu";
  testID: string;
}

export interface MenuProps {
  /** The trigger: given the props that open the menu, it renders a button with them. */
  trigger: (props: MenuTriggerProps) => ReactNode;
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
  testID?: string;
}

// Where a menu's trigger is drawn (for a held press's points): as large as the trigger.
const TriggerBox = tiwi.view`flex flex-row`;

/** A button that opens a menu of actions below it. */
export function Menu({ trigger, entries, label, onAction, align = "start", defaultOpen, defaultSubmenu, testID }: MenuProps) {
  const [open, setOpen] = useState(!!defaultOpen || !!defaultSubmenu);
  const key = useAnchorKey(testID);
  const box = useRef<any>(null);
  const hold = useHold(box, { open: () => setOpen(true), close: () => setOpen(false) });
  return (
    <>
      <TriggerBox ref={box} measure role="none">
        {trigger({ onPress: () => { if (!hold.ours()) setOpen(true); }, onTrack: hold.onTrack, open, popup: "menu", testID: key })}
      </TriggerBox>
      {open ? (
        <MenuList
          entries={entries}
          label={label}
          role="menu"
          overlay={{ anchor: key, side: "bottom", align, gap: 2, modal: !hold.held, fit: true }}
          drive={hold.drive}
          onPick={(v) => { setOpen(false); onAction(v); }}
          onClose={() => setOpen(false)}
          openSubmenu={defaultSubmenu}
          size={MENU_SIZE}
          testID={`${key}-menu`}
        />
      ) : null}
    </>
  );
}

// ---------------------------------------------------------------- MenuBar

/** One menu of a menu bar: its title and its entries. */
export interface MenuBarMenu {
  title: string;
  entries: MenuEntry[];
}

export interface MenuBarProps {
  menus: MenuBarMenu[];
  /** Renders a title: given the props that open its menu, as Menu's trigger. */
  title: (menu: MenuBarMenu, props: MenuTriggerProps) => ReactNode;
  onAction: (value: string) => void;
  /** A title's key is `${testID}-${its title in lower case}`, its menu's that and `-menu`. */
  testID: string;
  /** Previews only: this menu (by title) open. */
  defaultOpen?: string;
}

// Where a title is, for the live areas laid over the titles while a menu is open.
const TitleBox = tiwi.view`flex flex-row`;
const LiveTitle = tiwi.view`flex`;

/**
 * A row of titles, each opening its menu below it, as a menu bar: a press on a title opens its
 * menu, and a press on the title of the open menu closes it. While one is open, the pointer on
 * another title opens that title's menu at once in its place, with no press, and Left and Right
 * (when the highlighted item has no submenu to go into) move to the menu before or after,
 * wrapping at the ends, with its first item highlighted, as in AppKit. With no menu open, the
 * pointer over the titles opens nothing. The titles' look is the caller's (`title`).
 *
 * How: the open menu is modal, so the titles under it take no input; while it is open, a live
 * area the size of each title is laid over it, inside the menu's own overlay, and those areas
 * hear the pointer and the press.
 */
export function MenuBar({ menus, title, onAction, testID, defaultOpen }: MenuBarProps) {
  const at = defaultOpen ? menus.findIndex((m) => m.title === defaultOpen) : -1;
  const [open, setOpen] = useState<{ i: number; keys: boolean } | null>(at >= 0 ? { i: at, keys: false } : null);
  const refs = useRef<any[]>([]);
  const sizes = useRef<([number, number] | null)[]>([]);
  const keyOf = (i: number) => `${testID}-${menus[i].title.toLowerCase()}`;
  // Each title's size, read before a menu opens so the live areas are right in its first frame.
  const measure = () => { sizes.current = menus.map((_, i) => { const r = refs.current[i] ? native.rect(refs.current[i]) : null; return r ? [r[2], r[3]] : null; }); };
  const show = (i: number, keys: boolean) => { measure(); setOpen({ i, keys }); };
  // Open from the start (a preview): the titles are measured once they have been drawn.
  const [, redraw] = useState(0);
  useEffect(() => {
    if (!open) return;
    let tries = 0, timer: ReturnType<typeof setTimeout> | undefined;
    const tryMeasure = () => {
      measure();
      if (sizes.current.every((s) => s && s[0] > 0)) redraw((n) => n + 1);
      else if (++tries < 20) timer = setTimeout(tryMeasure, 50);
    };
    tryMeasure();
    return () => clearTimeout(timer);
  }, []);
  const step = (by: 1 | -1) => { if (open) show((open.i + by + menus.length) % menus.length, true); };
  const menu = open ? menus[open.i] : null;
  // A press on a title, held: its menu opens, and the held pointer moves to another title's menu
  // as the pointer does with the button up; a release on any title leaves the menu open.
  const titleAt = (p: Pt) => menus.findIndex((_, i) => inside(refs.current[i] ? native.rect(refs.current[i]) : null, p));
  const shown = useRef<number | null>(null);
  shown.current = open ? open.i : null;
  const pressed = useRef(0);
  const hold = useHold({ get current() { return refs.current[pressed.current]; } }, {
    open: () => show(pressed.current, false),
    close: () => setOpen(null),
    onTrigger: (p) => titleAt(p) >= 0,
    moveExtra: (p) => { const j = titleAt(p); if (j >= 0 && j !== shown.current) { shown.current = j; show(j, false); } },
  });
  return (
    <>
      {menus.map((m, i) => (
        <TitleBox key={m.title} ref={(n: any) => { refs.current[i] = n; }} measure role="none" testID={`${keyOf(i)}-at`}>
          {title(m, { onPress: () => { if (!hold.ours()) show(i, false); }, onTrack: (e) => { if (e.phase === "down") pressed.current = i; hold.onTrack(e); }, open: open?.i === i, popup: "menu", testID: keyOf(i) })}
        </TitleBox>
      ))}
      {open && menu ? (
        <MenuList
          // Another menu is a new list: its highlight and submenu start afresh.
          key={`${open.i}${open.keys ? "-keys" : ""}`}
          entries={menu.entries}
          label={menu.title}
          role="menu"
          overlay={{ anchor: keyOf(open.i), side: "bottom", align: "start", gap: 2, modal: !hold.held, fit: true }}
          drive={hold.drive}
          initial={open.keys ? menu.entries.filter(isItem).find((e) => !e.disabled)?.value ?? null : null}
          onPick={(v) => { setOpen(null); onAction(v); }}
          onClose={() => setOpen(null)}
          onSide={step}
          size={MENU_SIZE}
          testID={`${keyOf(open.i)}-menu`}
          extra={menus.map((m, j) => {
            const s = sizes.current[j];
            if (!s || !(s[0] > 0)) return null;
            return (
              <LiveTitle
                key={m.title}
                overlay={{ anchor: `${keyOf(j)}-at`, side: "bottom", align: "start", gap: -s[1], margin: 0, restore: false }}
                style={{ w: s[0], h: s[1] }}
                role="none"
                focusable={false}
                onHoverChange={(over: boolean) => { if (over && j !== open.i) show(j, false); }}
                onPress={() => (j === open.i ? setOpen(null) : show(j, false))}
                testID={`${keyOf(j)}-live`}
              />
            );
          })}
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
  /** Previews only: with this item's submenu showing. */
  defaultSubmenu?: string;
  testID?: string;
}

/** A menu that opens at the pointer on a secondary press (right-click, Control-click) over its children. */
export function ContextMenu({ entries, label, onAction, children, defaultAt, defaultSubmenu, testID }: ContextMenuProps) {
  const [at, setAt] = useState<[number, number] | null>(defaultAt ?? null);
  const key = useAnchorKey(testID && `${testID}-menu`);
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
          openSubmenu={defaultSubmenu}
          size={MENU_SIZE}
          testID={key}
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
  /** The trigger's size; the list's rows take it too. */
  size?: ControlSize;
  /** A fixed width for the trigger; by default it fits its label. */
  width?: number;
  /** Previews only: open. */
  defaultOpen?: boolean;
}

// The trigger: the base button's fill and state ladder, the chosen label, and a chevron.
const Trigger = tiwi.view`
  relative flex flex-row items-center justify-between min-w-0 corner-continuous
  text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
`;
const Value = tiwi.text`truncate`;
const Chevron = tiwi.view`flex items-center justify-center shrink-0 text-secondary`;
// Where the list goes when it opens (a zero-size point the overlay is placed against): the chosen
// row's label over the trigger's label.
const Point = tiwi.view`absolute size-0`;

/** The list starts 4.5 pt into the surface: its 0.5 pt edge and 4 pt of padding (Surface,
 *  Row above); rows and group labels are the size's height, a separator 8.5 pt. */
const LIST_PAD = 4.5;
/** From the surface's outer edge to a row's label: the 0.5 pt edge, the row's inset and side padding. */
const LABEL_INSET = 0.5 + 4 + 10;

/**
 * A pop-up button: the chosen value, and a list that opens over it, as AppKit's does. The chosen
 * row lies over the trigger, its label exactly where the trigger's is, and the list goes on above
 * and below it; its rows are the trigger's size and text. Where the window has no room above or
 * below, the list shifts to stay inside it, and the chosen row is then no longer over the trigger
 * (AppKit moves a pop-up menu onto the screen the same way; it also scrolls a list taller than
 * the screen, which ours cannot yet: docs/overlays.md).
 */
export function Select({ label, options, value, defaultValue, onChange, size: sizeGiven, width, defaultOpen, ...p }: SelectProps) {
  const forced = useForced(p.forceState);
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const [own, setOwn] = useState(defaultValue ?? value ?? "");
  const current = value ?? own;
  const [open, setOpen] = useState<{ width: number } | null>(defaultOpen ? { width: width ?? 0 } : null);
  const key = useAnchorKey(p.testID);
  const ref = useRef<any>(null);
  const items = options.filter((o): o is SelectOption => "value" in o);
  const chosen = items.find((o) => o.value === current);

  // Opening needs the trigger's width (the list is at least as wide), read before the list is
  // drawn so its first frame is the right size (D70).
  const show = () => {
    const r = ref.current ? native.rect(ref.current) : null;
    setOpen({ width: r ? r[2] : width ?? 0 });
  };
  const hold = useHold(ref, { open: () => show(), close: () => setOpen(null) });
  const pick = (v: string) => {
    setOpen(null);
    if (value === undefined) setOwn(v);
    onChange?.(v);
  };

  // The chosen row's centre on the trigger's centre (rows are the trigger's height), its label on
  // the trigger's label. Counts the rows above, separators and group labels included.
  let above = 0;
  for (const o of options) {
    if ("value" in o && o.value === current) break;
    above += "separator" in o ? 8.5 : m.height;
  }
  const at = { abs: [m.pad - LABEL_INSET, -(LIST_PAD + above)] };

  return (
    <>
      <Trigger
        ref={ref}
        measure
        style={{ ...controlStyle(m), ...(width ? { w: width } : {}) }}
        {...pressable({ ...p, label, popup: "listbox", open: !!open || forced.open, onPress: () => { if (!hold.ours()) show(); }, onTrack: hold.onTrack }, forced)}
        testID={key}
      >
        <Value style={labelStyle(m)}>{chosen?.label ?? ""}</Value>
        <Chevron><Icon icon={chevronsUpDown} size={m.icon} stroke={1.75} /></Chevron>
        <Point style={at} testID={`${key}-at`} role="none" />
      </Trigger>
      {open ? (
        <MenuList
          entries={options as MenuEntry[]}
          label={label}
          role="listbox"
          selected={current}
          initial={current || null}
          minWidth={open.width + 2 * (LABEL_INSET - m.pad)}
          overlay={{ anchor: `${key}-at`, side: "end", align: "start", gap: 0, modal: !hold.held, restore: false }}
          drive={hold.drive}
          onPick={pick}
          onClose={() => setOpen(null)}
          size={size}
          testID={`${key}-list`}
        />
      ) : null}
    </>
  );
}
