// The list every menu, context menu, menu bar menu and select opens (menu.tsx, contextMenu.tsx,
// menuBar.tsx, select.tsx): one list-like popup in the window's overlay layer (components.md,
// sections 10 to 12; docs/overlays.md).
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
import { formatShortcut } from "@rouge-kit/commands";
import { check, chevronRight } from "@rouge-kit/icons";
import { native, type KeyDownEvent, type OverlaySpec } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { Icon, IconContext } from "./icon.tsx";
import { isMenuItem, SUBMENU_GAP, SUBMENU_GRACE_MS, SUBMENU_OPEN_MS, APEX_STEP, type MenuEntry, type MenuItem } from "./menu-entry.ts";
import { isInside, useAnchorKey, type MenuDrive, type Pt } from "./menu-hold.ts";
import { MenuRowTuningContext } from "./menu-row-tuning.ts";
import { useInPreview } from "./preview.tsx";
import { labelStyle, useMetrics, type ControlSize } from "./scale.ts";

//
// Constants.
//

const TYPEAHEAD_MS = 1000;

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

//
// Props.
//

export interface MenuListProps {
  /** The popup's accessible name. */
  readonly label: string;
  readonly entries: MenuEntry[];
  readonly role: "menu" | "listbox";
  readonly overlay: OverlaySpec;
  /** The item highlighted when it opens. */
  readonly initial?: string;
  /** A list box's chosen value: its row shows the check. */
  readonly selected?: string;
  readonly minWidth?: number;
  /** The rows' size; a submenu takes its menu's. */
  readonly size: ControlSize;
  /** Previews only: this item's submenu shows. */
  readonly openSubmenu?: string;
  /** More in the popup's overlay (a menu bar's live titles). */
  readonly extra?: ReactNode;
  /** The surface, for the menu above to read where it is. */
  readonly surfaceRef?: { current: any };
  /** A submenu: where it puts its key handler for the menu above, which keeps the focus and
   *  passes the keys on while the submenu has them. */
  readonly keysTo?: { current: ((e: KeyDownEvent) => void) | null };
  /** Where it puts its handle for a held press (useHold): the press's moves and its release. */
  readonly drive?: { current: MenuDrive | null };
  readonly testID?: string;
  readonly onPick: (value: string) => void;
  readonly onClose: () => void;
  /** A submenu: Left gives the keys back to the menu it came from. */
  readonly onBack?: () => void;
  /** A submenu: the pointer came into it. */
  readonly onPointerInside?: () => void;
  /** In a menu bar: Left or Right that the menu does not use moves to the menu before or after. */
  readonly onSide?: (dir: 1 | -1) => void;
}

//
// Style.
//

// frosted-2 over the popup blur, a hairline, radius 12, the soft short shadow (shadow-menu: the
// Shadows entry's candidate C in light), 4 pt above and below the rows.
const Surface = tiwi.view`
  flex
  flex-col
  py-1
  min-w-40
  rounded-xl
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

// The rows' column, which takes the keys.
const Rows = tiwi.view`
  flex
  flex-col
`;

// Rows as tall as a control of the menu's size (MENU_SIZE: regular, 24 pt; a select's list takes
// its trigger's size), with its text size and line; inset 4 pt from the surface, 10 pt sides;
// radius 8 (the surface's 12 less the 4 pt inset, so the corners are concentric). At 24 pt the
// 16 pt line has 4 pt above and below.
const Row = tiwi.view`
  flex
  flex-row
  items-center
  mx-1
  ps-2.5
  pe-2.5
  rounded-lg
  corner-continuous
  text-primary
  highlighted:bg-fill-2
  disabled:opacity-disabled

  ${{
    tone: {
      normal: "",
      danger: "text-danger",
    },
  }}
`;

// The label keeps its own width; the spacer after it takes what is left (a growing label would
// count for nothing in the popup's width, which is its rows' widest).
const Label = tiwi.text`
  shrink-0
`;

const Spacer = tiwi.view`
  grow
`;

// A shortcut is lighter than its label (tertiary; the owner, 2026-12-18, T125).
const Shortcut = tiwi.text`
  ms-8
  shrink-0
  text-tertiary
`;

const Slot = tiwi.view`
  flex
  items-center
  justify-center
  size-3.5
  shrink-0

  ${{
    at: {
      lead: "me-2",
      trail: `
        ms-3
        text-secondary
      `,
    },
  }}
`;

const Separator = tiwi.view`
  h-[0.5px]
  mx-3.5
  my-1
  bg-line-1
`;

// A group label is as tall as a row: its line 1 pt below the middle (4 and 2 pt at 24), so it
// sits nearer the rows it names.
const GroupLabel = tiwi.text`
  ps-3.5
  pe-3.5
  text-tertiary
`;

// What a submenu is placed against: a zero-height line along its item's top, 4.5 pt above it and
// as wide as the surface (the row's 4 pt inset and the 0.5 pt edge each side), so the submenu
// opens past the surface's end edge (or, flipped, its start edge) with its first row on the item.
const SubAnchor = tiwi.view`
  absolute
  h-0
`;

//
// Component.
//

/** The popup: a modal overlay with the rows, the highlight, the keys and any submenu. */
export const MenuList: FC<MenuListProps> = props => {
  const {
    label, entries, role, overlay, initial, selected, minWidth, size, openSubmenu, extra, surfaceRef, keysTo, drive, testID,
    onPick, onClose, onBack, onPointerInside, onSide,
  } = props;
  const m = useMetrics(size);
  const groupPad = (m.height - m.line) / 2;
  const text = { size: m.text, lh: m.line };
  // An icon slot as large as the size's icon.
  const slotStyle = { w: m.icon, h: m.icon };
  // T337's round: what the Dropdowns page has changed (nothing, everywhere else).
  const tune = useContext(MenuRowTuningContext);
  const leadSide = tune.icon ?? m.icon;
  const leadStyle = { w: leadSide, h: leadSide, ...(tune.gap !== undefined ? { mr: tune.gap } : {}) };
  const checkStyle = tune.check !== undefined ? { ...slotStyle, w: tune.check } : slotStyle;
  const rowStyle = { ...text, h: m.height, ...(tune.inset !== undefined ? { pl: tune.inset } : {}) };
  const isLabelAligned = tune.isLabelAligned ?? true;
  const hasOneEnd = tune.hasOneEnd ?? false;
  // A group label and a separator start where a row's content does (the row's 4 pt inset and its padding).
  const groupInset = tune.inset !== undefined ? { pl: 4 + tune.inset } : {};
  const separatorInset = tune.inset !== undefined ? { ml: 4 + tune.inset } : undefined;
  const items = entries.filter(isMenuItem);
  const enabled = items.filter((i) => !i.isDisabled);
  const [hi, setHi] = useState<string | null>(initial ?? openSubmenu ?? null);
  const [sub, setSub] = useState<{ value: string; hasKeys: boolean } | null>(openSubmenu ? { value: openSubmenu, hasKeys: false } : null);
  const typed = useRef({ text: "", at: 0 });
  const hasIcons = items.some((i) => i.icon);
  const hasChecks = role === "listbox" || items.some((i) => i.isChecked !== undefined);
  const hasSubmenus = items.some((i) => i.submenu);
  const isPreview = useInPreview();
  const lk = useAnchorKey(testID);
  const subSurface = useRef<any>(null);
  // The keys stay with the top menu's focused list; while a submenu has them (opened by the
  // keys, or the pointer went into it) they are passed on to it.
  const childKeys = useRef<((e: KeyDownEvent) => void) | null>(null);
  const areKeysInSub = useRef(false);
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
  const openSub = (v: string, hasKeys: boolean) => {
    clearOpen();
    clearGrace();
    areKeysInSub.current = hasKeys;
    setHi(v);
    setSub({ value: v, hasKeys });
  };
  // Highlight an item (the pointer or the keys): another item's submenu closes at once, this
  // one's opens after the delay.
  const highlight = (v: string | null) => {
    clearGrace();
    clearOpen();
    t.current.pending = undefined;
    setHi(v);
    if (sub && sub.value !== v) { setSub(null); areKeysInSub.current = false; }
    const it = itemOf(v);
    if (v && it?.submenu && !it.isDisabled && sub?.value !== v) t.current.open = setTimeout(() => openSub(v, false), SUBMENU_OPEN_MS);
  };
  // A row lights under the pointer only once the pointer has moved over the menu (AppKit): a
  // menu that opens under a resting pointer (a submenu, or one opened from the keyboard) draws
  // no row lit in its first frame and none the frame after; the first move lights the row it
  // is over. The row the pointer rests on meanwhile is kept for that move.
  const hasMoved = useRef(false);
  const resting = useRef<string | null>(null);
  const onRowHover = (v: string, isOver: boolean) => {
    if (!hasMoved.current) {
      resting.current = isOver ? v : resting.current === v ? null : resting.current;
      return;
    }
    hoverRow(v, isOver);
  };
  const onMove = (at: { x: number; y: number }) => {
    if (!hasMoved.current) {
      hasMoved.current = true;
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
  const hoverRow = (v: string, isOver: boolean) => {
    if (!isOver) {
      if (sub) {
        // The open submenu's item stays highlighted; a row the pointer leaves no longer waits.
        if (t.current.pending === v) { t.current.pending = undefined; clearGrace(); }
        return;
      }
      clearOpen();
      setHi((h) => (h === v ? null : h));
      return;
    }
    areKeysInSub.current = false;
    onPointerInside?.();
    if (sub && sub.value === v) { t.current.pending = undefined; clearGrace(); return; }
    enterRow(v);
  };
  const onDisabledHover = (v: string, isOver: boolean) => {
    if (!hasMoved.current) return;
    if (isOver) enterRow(null);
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
    if (sub && areKeysInSub.current && childKeys.current) return childKeys.current(e);
    const it = itemOf(hi);
    switch (e.key) {
      case "ArrowDown": return move(1);
      case "ArrowUp": return move(-1);
      case "Home": return enabled.length && highlight(enabled[0].value);
      case "End": return enabled.length && highlight(enabled[enabled.length - 1].value);
      // The end and start directions: right and left while text runs left to right (Q86).
      case "ArrowRight":
        if (hi && it?.submenu && !it.isDisabled) openSub(hi, true);
        else onSide?.(1);
        return;
      case "ArrowLeft":
        return onBack ? onBack() : onSide?.(-1);
      case "Enter":
      case " ":
        if (hi && it?.submenu && !it.isDisabled) return openSub(hi, true);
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
  const childDrive = useRef<MenuDrive | null>(null);
  const rowAt = (p: Pt) => (isInside(own.current ? native.rect(own.current) : null, p) ? items.find((e) => isInside(rows.current[e.value] ? native.rect(rows.current[e.value]) : null, p)) : undefined);
  const hoverAny = (e: MenuItem, isOver: boolean) => (e.isDisabled ? onDisabledHover(e.value, isOver) : onRowHover(e.value, isOver));
  const mine = useRef<MenuDrive | null>(null);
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
        if (!isInside(own.current ? native.rect(own.current) : null, p)) return "none";
        const e = rowAt(p);
        if (e && !e.isDisabled && !e.submenu) { onPick(e.value); return "chose"; }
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
      overlay={isPreview ? { ...overlay, modal: false } : overlay}
      onDismiss={overlay.modal ? onClose : undefined}
      onPointerMove={onMove}
      role={role}
      aria-label={label}
      testID={testID}
      style={minWidth ? { min_w: minWidth } : undefined}
    >
      <Rows
        focusable={!keysTo}
        keys={keysTo ? undefined : ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End", "Enter", " ", "Escape", "Tab", "*"]}
        onKeyDown={keysTo ? undefined : onKey}
      >
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {entries.map((e, k) => {
            if ("separator" in e) return <Separator key={`s${k}`} role="separator" style={separatorInset} />;
            if ("group" in e) return <GroupLabel key={`g${k}`} role="none" style={{ ...text, pt: groupPad + 1, pb: groupPad - 1, ...groupInset }}>{e.group}</GroupLabel>;
            const isOn = role === "listbox" ? e.value === selected : !!e.isChecked;
            return (
              <Row
                key={e.value}
                $tone={e.isDestructive ? "danger" : "normal"}
                role={role === "menu" ? "menuitem" : "option"}
                aria-label={e.label}
                aria-selected={role === "listbox" ? isOn : undefined}
                aria-checked={role === "menu" && e.isChecked !== undefined ? isOn : undefined}
                aria-haspopup={e.submenu ? "menu" : undefined}
                aria-expanded={e.submenu ? sub?.value === e.value : undefined}
                highlighted={hi === e.value && !e.isDisabled}
                disabled={e.isDisabled}
                focusable={false}
                onHoverChange={(isOver: boolean) => { if (!e.isDisabled) onRowHover(e.value, isOver); else onDisabledHover(e.value, isOver); }}
                onPress={e.isDisabled ? undefined : () => (e.submenu ? openSub(e.value, false) : onPick(e.value))}
                testID={`${lk}-${e.value}`}
                ref={(n: any) => { rows.current[e.value] = n; }}
                measure
                style={rowStyle}
              >
                {hasIcons && (e.icon || isLabelAligned) ? <Slot $at="lead" style={leadStyle}>{e.icon ? <Icon icon={e.icon} size={tune.icon} /> : undefined}</Slot> : undefined}
                <Label style={labelStyle(m)}>{e.label}</Label>
                <Spacer />
                {e.shortcut ? <Shortcut>{formatShortcut(e.shortcut)}</Shortcut> : undefined}
                {hasOneEnd ? (
                  // The round's way: one end column, only on a row that can be checked or has a
                  // submenu; any other row's shortcut runs to the edge.
                  role === "listbox" || e.isChecked !== undefined || e.submenu ? (
                    <Slot $at="trail" style={hasChecks ? checkStyle : slotStyle}>{e.submenu ? <Icon icon={chevronRight} /> : isOn ? <Icon icon={check} /> : undefined}</Slot>
                  ) : undefined
                ) : (
                  <>
                    {hasChecks ? <Slot $at="trail" style={checkStyle}>{isOn ? <Icon icon={check} /> : undefined}</Slot> : undefined}
                    {hasSubmenus ? <Slot $at="trail" style={slotStyle}>{e.submenu ? <Icon icon={chevronRight} /> : undefined}</Slot> : undefined}
                  </>
                )}
                {e.submenu ? <SubAnchor style={{ abs: [-4.5, -4.5 + (tune.submenuShift ?? 0), -4.5, null] }} testID={`${lk}-${e.value}-at`} role="none" /> : undefined}
              </Row>
            );
          })}
        </IconContext.Provider>
      </Rows>
      {sub && subItem?.submenu ? (
        <MenuList
          key={`${sub.value}${sub.hasKeys ? "-keys" : ""}`}
          entries={subItem.submenu}
          label={subItem.label}
          role="menu"
          overlay={{ anchor: `${lk}-${sub.value}-at`, side: "end", align: "start", gap: tune.submenuGap ?? SUBMENU_GAP, fit: true, restore: false }}
          initial={sub.hasKeys ? subItem.submenu.filter(isMenuItem).find((i) => !i.isDisabled)?.value : undefined}
          keysTo={childKeys}
          onPick={onPick}
          onClose={onClose}
          onBack={() => { areKeysInSub.current = false; setSub(null); }}
          onPointerInside={() => { clearGrace(); clearOpen(); t.current.pending = undefined; areKeysInSub.current = true; setHi(sub.value); }}
          surfaceRef={subSurface}
          drive={childDrive}
          size={size}
          // Right on an item with no submenu goes on to the next menu of a menu bar.
          onSide={onSide ? (d) => { if (d > 0) onSide(d); } : undefined}
          testID={`${lk}-${sub.value}-menu`}
        />
      ) : undefined}
      {extra}
    </Surface>
  );
};
