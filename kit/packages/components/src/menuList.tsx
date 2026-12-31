// The list every menu, context menu, menu bar menu and select opens (menu.tsx, contextMenu.tsx,
// menuBar.tsx, select.tsx): one list-like popup in the window's overlay layer (components.md,
// sections 10 to 12; docs/overlays.md).
//
// The popup appears complete and in place in the frame after the press that opens it (D70), and
// leaves with the standard exit (D229; the owner, 2026-12-23, T291: "For dropdowns and menus:
// instant entrance, and standard exit."). It is gone for the pointer, the keys and assistive tools
// in the frame after it closes: only its picture fades. A menu that another one replaces goes at
// once (the layer's rule, docs/overlays.md). Items highlight under the pointer and with
// the keyboard (the one list-like place where the pointer changes anything); keys as on the Mac:
// Up and Down move, Home and End jump, typing a label's first letters moves to it, Return and
// Space choose, Escape (Control-Escape too, the key that opens the desktop's menu), Tab and a press
// outside close. Focus goes into the popup when it opens
// and back to the trigger when it closes. A chosen row blinks while its menu leaves (T1592, the
// owner: "One blink, 100ms, when the menu leaves."): from then the menu takes nothing, the choice
// runs as soon as that is drawn, and the row is unlit for 50 ms and lit for 50 while the menu's
// picture stays, then leaves by the standard exit.
//
// A menu longer than the room it has scrolls (docs/overlays.md, "A menu longer than its room"). An
// end with more shows a mark in a strip a row high, in place of the rows there, and the menu
// scrolls on while the pointer rests there; a press or a release on a strip chooses nothing. The wheel scrolls it, and
// every key that moves the highlight brings its row into view, clear of the strips. The core owns
// the position; what is here only asks it (`endStrips`).
//
// Submenus, as AppKit's menus behave (measured in the macOS test VM, an NSMenu driven by
// synthetic pointer and key events; build/comp/vm/subprobe.swift):
//   - An item with a submenu opens it 200 ms after it is highlighted, by the pointer (resting or
//     still moving: AppKit opened it 207 to 215 ms after the pointer arrived, either way) or by
//     the arrow keys. A press on it, Right (the end direction), Return or Space open it at once
//     with its first item highlighted and the keys in it.
//   - The submenu's first row lines up with its item; it lies 4 pt over the menu's end edge
//     (SUBMENU_GAP) and flips to the start edge where the window has no room. (AppKit lays it
//     5 pt over the edge, measured. The owner asked for a point of space between the two on
//     2026-12-18, T125, and replaced it with an overlap of 4 on 2026-12-21, T337.)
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
//
// A row's parts, from its start (the owner settled them in the canvas's Dropdowns page,
// 2026-12-21, T337, and the spaces since, T454): the padding of a control of the size at each side
// (8 pt in a menu), as its corner is that control's, so that a menu's row and a select are one
// shape; an icon of the size's icon (14 pt in a menu) and 8 pt to the label, on every row of a menu where any row has an icon (a row without one keeps the space,
// so the labels line up); the label; a shortcut, lighter; and one end column, 12 pt after the
// shortcut, that holds a check or a submenu's chevron. The end column is kept only on a row that
// can be checked or has a submenu, so every other row's shortcut runs to the row's end padding,
// as a check and a chevron do. A row that can be checked draws no shortcut (the owner: "the case
// with checkmark + shorcuts doesn't look good. I don't think we should support both for now."):
// its key still works, being its command's.
//
// A slider's row (`level`) is our slider across the row, after the icons' space where the menu has
// icons, at least 200 wide. It is reached by the arrows and lit, as a switch's row is; the
// pointer does not light it.
//
// A switch's row (`isSwitchedOn`) is a heading with our switch at its end, as the Wi-Fi menu of a
// Mac has. A press, Space or Return turns it, and the menu stays open: what it lists may change
// under it. The keys reach it and light it; the pointer does not light it, since it is no action.
//
// Where the system shows the app's menus (macOS: docs/proposals/system-menus.md), the
// list draws nothing: it asks for the system's menu once, as its entries are then, and that
// menu's answer is its onPick or onClose. Not in a preview, nor for a menu bar's menus.
import { formatShortcut } from "@rouge-kit/commands";
import { check, chevronDown, chevronRight, chevronUp } from "@rouge-kit/icons";
import { native, SurfaceContext, useIsCommandLogo, type AdjustEvent, type KeyDownEvent, type OverlaySpec, type SystemMenuEntry } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useContext, useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { AppIcon } from "./appIcon.tsx";
import { isDrawnIcon } from "./drawn-icons.ts";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import { Icon, IconContext } from "./icon.tsx";
import { headingsOf, isMenuItem, SCROLL_SPEED, SUBMENU_GAP, SUBMENU_GRACE_MS, SUBMENU_OPEN_MS, APEX_STEP, type MenuEntry, type MenuItem } from "./menu-entry.ts";
import { isInside, useAnchorKey, type MenuDrive, type Pt } from "./menu-hold.ts";
import { useInPreview } from "./preview.tsx";
import { labelStyle, useMetrics, type ControlSize } from "./scale.ts";
import { Slider } from "./slider.tsx";
import { Switch } from "./switch.tsx";
import { useDrawnIcons } from "./useDrawnIcons.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

const TYPEAHEAD_MS = 1000;

/** A row from the surface's edge at each side (Row's mx-1). */
const ROW_MARGIN = 4;
/** The stroke of a menu's icons, in units of their 24 unit grid. */
const ICON_STROKE = 1.75;
/** The system's menu is no narrower than ours (Surface's min-w-40). */
const MIN_WIDTH = 160;
/** A step of Left and Right on a slider's row. */
const LEVEL_STEP = 0.05;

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

const systemIcon = ({ icon }: MenuItem) => (icon && !isDrawnIcon(icon) ? icon : undefined);

/** The entries as the system's menu takes them. */
function systemEntries(entries: MenuEntry[], isOn: (e: MenuItem) => boolean): SystemMenuEntry[] {
  return entries.filter((e) => !isMenuItem(e) || e.level === undefined).map((e) => {
    if ("separator" in e) return { separator: true };
    if ("group" in e) return { group: e.group };
    if (e.submenu) return { label: String(e.label), icon: systemIcon(e), isDisabled: e.isDisabled, entries: systemEntries(e.submenu, isOn) };
    return { value: e.value, label: String(e.label), icon: systemIcon(e), shortcut: e.shortcut, isDisabled: e.isDisabled, isChecked: e.isSwitchedOn ?? isOn(e), isDestructive: e.isDestructive };
  });
}

//
// Props.
//

export interface MenuListProps {
  /** The popup's accessible name. */
  readonly label: Text;
  /** Said after its name: its place in a row of menus. */
  readonly description?: Text;
  readonly entries: MenuEntry[];
  readonly role: "menu" | "listbox";
  readonly overlay: OverlaySpec;
  /** A select's: the key of its trigger, over which the system's menu opens (`overlay` is placed
   *  against a point worked out from our own rows). */
  readonly control?: string;
  /** The item highlighted when it opens. */
  readonly initial?: string;
  /** Where its rows are scrolled to when it opens (a select's chosen row over its trigger); without
   *  it, to the highlighted item. */
  readonly initialScroll?: number;
  /** A list box's chosen value: its row shows the check. */
  readonly selected?: string;
  readonly minWidth?: number;
  /** The rows' size; a submenu takes its menu's. */
  readonly size: ControlSize;
  /** Previews only: this item's submenu shows. */
  readonly openSubmenu?: string;
  /** Option is held: a submenu's, as its menu hears it, and previews'. */
  readonly isOptionHeld?: boolean;
  /** More in the popup's overlay (a menu bar's live titles). */
  readonly extra?: ReactNode;
  /** The surface, for the menu above to read where it is. */
  readonly surfaceRef?: { current: any };
  /** A submenu: where it puts its key handler for the menu above, which keeps the focus and
   *  passes the keys on while the submenu has them. */
  readonly keysTo?: { current: ((e: Pick<KeyDownEvent, "key">) => void) | null };
  /** A submenu's: the keys act on it, or on a submenu of its own. A screen reader follows its row. */
  readonly hasKeys?: boolean;
  /** Where it puts its handle for a held press (useHold): the press's moves and its release. */
  readonly drive?: { current: MenuDrive | null };
  readonly testID?: string;
  readonly onPick: (value: string) => void;
  /** A switch's row was turned; the menu stays. Where a switch can be listed. */
  readonly onSwitch?: (value: string) => void;
  /** Told the value of the row that is marked. */
  readonly onHighlight?: (value: string | undefined) => void;
  readonly onClose: () => void;
  /** A submenu: Left gives the keys back to the menu it came from. */
  readonly onBack?: () => void;
  /** A submenu: a row was chosen in it, or below it; the menus above leave with it. */
  readonly onLeaving?: (value: string) => void;
  /** A submenu: the pointer came into it. */
  readonly onPointerInside?: () => void;
  /** In a menu bar or a row of menus: Left or Right that the menu does not use moves to the menu before or
   *  after. */
  readonly onSide?: (dir: 1 | -1) => void;
}

//
// Style.
//

// The material (bg-material over backdrop-material, T061), a hairline, radius 12, the soft short shadow (shadow-menu: the
// Shadows entry's candidate C in light), 4 pt above and below the rows. It takes the keys. The
// highlighted row shows where they are, so it draws no ring (focus.ts, NO_FOCUS_RING): without the
// class the renderer's own went around the whole menu.
const Surface = tiwi.view`
  flex
  flex-col
  outline-none
  py-1
  min-w-40
  rounded-xl
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  exit-standard

  ${{
    chosen: "exit-delay-100",
  }}
`;

// The chosen row's highlight again, unseen for the first half of its blink; under the row's label.
const Blink = tiwi.view`
  absolute
  inset-0
  corner-continuous
  bg-fill-2
  loop-blink
`;

// The room the menu keeps above and below its rows (`py-1`).
const EDGE = 4;

// The rows and the strips over their ends: as long as the rows, or as the menu's room.
const Frame = tiwi.view`
  relative
  flex
  flex-col
  shrink
  min-h-0
`;

// The rows' column, which scrolls when the menu has no room for all of them.
const Rows = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
`;

// An end with more: the mark in the strip's room, over the rows that go on under it, masked out by
// the backend (`endStrips`). Both come in with the offset alone, over a row's height, and the
// pointer goes through the mark, to the menu that decides (`stripAt`).
const Strip = tiwi.view`
  absolute
  start-0
  end-0
  flex
  items-center
  justify-center
  text-secondary
  opacity-0

  ${{
    end: {
      top: "-top-1",
      bottom: "-bottom-1",
    },
  }}
`;

// Rows as tall as a control of the menu's size (MENU_SIZE: regular, 24 pt; a select's list takes
// its trigger's size), with its text size and line; inset 4 pt from the surface, with the side
// padding and the corner of a control of that size (scale.ts). At 24 pt the 16 pt line has 4 pt
// above and below.
const Row = tiwi.view`
  flex
  flex-row
  items-center
  mx-1
  corner-continuous
  text-primary
  highlighted:bg-fill-2
  disabled:opacity-disabled

  ${{
    tone: {
      normal: "",
      danger: "text-danger",
      // A disabled line that warns: not faded as what cannot be used.
      warning: "disabled:opacity-100",
    },
  }}
`;

// The label keeps its own width; the spacer after it takes what is left (a growing label would
// count for nothing in the popup's width, which is its rows' widest).
const Label = tiwi.text`
  shrink-0

  ${{
    heading: "font-semibold",
  }}
`;

const Spacer = tiwi.view`
  grow
`;

// The labels of a row with an alternate, one over the other: the one not shown gives its width alone.
const Labels = tiwi.view`
  flex
  flex-col
  shrink-0
`;

const UnseenLabel = tiwi.view`
  flex
  flex-col
  h-0
  overflow-hidden
  opacity-0
`;

// The switch stands as far from its label as a check does from a shortcut.
const SwitchSlot = tiwi.view`
  flex
  ms-3
  shrink-0
`;

const SliderSlot = tiwi.view`
  grow
  min-w-[200px]
`;

// A shortcut is lighter than its label: the second gray (T862, D250; a third, lighter one from
// T125 to then, which could not be read).
const Shortcut = tiwi.text`
  ms-8
  shrink-0
  text-secondary-material
`;

// What a row says of the thing it names, as faint as a shortcut.
const Detail = tiwi.text`
  ms-8
  shrink-0
  text-secondary-material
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
        text-secondary-material
      `,
    },
  }}
`;

// As far in as a row's label.
const Separator = tiwi.view`
  h-[0.5px]
  my-1
  bg-line-1
`;

// A group label is as tall as a row: its line 1 pt below the middle (4 and 2 pt at 24), so it
// sits nearer the rows it names.
const GroupLabel = tiwi.text`
  text-secondary-material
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
    label, description, entries, role, overlay, control, initial, initialScroll, selected, minWidth, size, openSubmenu, extra, surfaceRef, keysTo, hasKeys = false, drive, testID,
    onPick, onSwitch, onHighlight, onClose, onBack, onLeaving, onPointerInside, onSide, isOptionHeld = false,
  } = props;
  // Heard by the list that has the keys, and passed on to its submenus.
  const [isAltDown, setIsAltDown] = useState(false);
  const isOption = isOptionHeld || isAltDown;
  // The rows' shortcuts are written in the person's key.
  useIsCommandLogo();
  const m = useMetrics(size);
  const groupPad = (m.height - m.line) / 2;
  const text = { size: m.text, lh: m.line };
  // Where a row's label stands from the surface: a separator and a group's label line up with it.
  const labelInset = ROW_MARGIN + m.pad;
  // An icon slot as large as the size's icon.
  const slotStyle = { w: m.icon, h: m.icon };
  const items = entries.filter(isMenuItem);
  const enabled = items.filter((i) => !i.isDisabled);
  const isSwitch = (e: MenuItem | undefined) => e?.isSwitchedOn !== undefined;
  const isSlider = (e: MenuItem | undefined) => e?.level !== undefined;
  // A row that is a control of its own: no press chooses it, and the pointer does not light it.
  const isControl = (e: MenuItem | undefined) => isSwitch(e) || isSlider(e);
  const setLevel = (e: MenuItem, level: number) => {
    const next = Math.min(1, Math.max(0, Math.round(level * 100) / 100));
    if (!chosenNow.current && !e.isDisabled && next !== e.level) e.onLevel?.(next);
  };
  const headings = headingsOf(entries);
  // What stands under a switch, up to the next separator, speaks for it: without an icon of its own
  // it begins at the switch's label, not at the column of the other rows'.
  const notes = new Set<string>();
  let isUnderSwitch = false;
  for (const e of entries) {
    if (!isMenuItem(e)) isUnderSwitch = false;
    else if (isSwitch(e)) isUnderSwitch = true;
    else if (isUnderSwitch && !e.icon && !e.app) notes.add(e.value);
  }
  const own = useRef<any>(null);
  const [hi, setHi] = useState<string | null>(initial ?? openSubmenu ?? null);
  // The same, for the keys: two can come before React has drawn the first (an arrow, and Return).
  const hiNow = useRef(hi);
  const light = (v: string | null) => { console.error(`T2975 ${Date.now()} light ${v}`); hiNow.current = v; setHi(v); };
  useEffect(() => onHighlight?.(hi ?? undefined), [hi]);
  const [sub, setSub] = useState<{ value: string; hasKeys: boolean } | null>(openSubmenu ? { value: openSubmenu, hasKeys: false } : null);
  // The same, for the pointer and the keys: a timer opens and closes a submenu, and the pointer can
  // reach another row before React has drawn that.
  const openSubNow = useRef(sub);
  const showSub = (next: typeof sub) => { openSubNow.current = next; setSub(next); };
  const typed = useRef({ text: "", at: 0 });
  const hasIcons = items.some((i) => i.icon || i.app);
  // Its tile, as an app's icon, is a little larger than a sign: the drawing fills less of its box.
  const drawnSize = m.icon + 2;
  const drawnOf = useDrawnIcons(drawnSize);
  const isPreview = useInPreview();
  const lk = useAnchorKey(testID);
  const subSurface = useRef<any>(null);
  // The keys stay with the top menu's focused list; while a submenu has them (opened by the
  // keys, or the pointer went into it) they are passed on to it.
  const childKeys = useRef<((e: Pick<KeyDownEvent, "key">) => void) | null>(null);
  const [areKeysInSub, setAreKeysInSub] = useState(false);
  // Timers and the pointer's way toward an open submenu: the triangle's apex, the apex before it
  // (to judge the move that brought the pointer onto another row), and the row (or none: a
  // disabled row) waiting to take the highlight while the pointer is on its way.
  const timers = useRef({
    open: null as ReturnType<typeof setTimeout> | null, grace: null as ReturnType<typeof setTimeout> | null,
    pending: undefined as string | null | undefined, apex: null as Pt | null, back: null as Pt | null,
  });
  useEffect(() => () => { if (timers.current.open) clearTimeout(timers.current.open); if (timers.current.grace) clearTimeout(timers.current.grace); }, []);

  // The system's menu, if it shows ours. What it answers goes to the handlers of the last render.
  const isSystem = !isPreview && !openSubmenu && !keysTo && !onSide && native.hasSystemMenus();
  const surface = useContext(SurfaceContext);
  const answer = useRef({ onPick, onClose });
  answer.current = { onPick, onClose };
  useEffect(() => {
    if (!isSystem) return;
    const place = overlay.at ? { at: overlay.at } : { anchor: control ?? overlay.anchor };
    const isOn = (e: MenuItem) => (role === "listbox" ? e.value === selected : !!e.isChecked);
    const look = { minWidth: role === "menu" ? Math.max(MIN_WIDTH, minWidth ?? 0) : undefined, gap: overlay.gap, iconSize: m.icon, iconStroke: ICON_STROKE };
    const menu = { ...place, ...look, entries: systemEntries(entries, isOn), selected };
    return native.openSystemMenu(menu, (v) => (v === undefined ? answer.current.onClose() : answer.current.onPick(v)), surface);
  }, []);

  // A chosen row blinks while the menu leaves: the choice runs once that is drawn, and until then
  // the menu takes nothing more.
  const [chosen, setChosen] = useState<string>();
  const [isLeaving, setIsLeaving] = useState(false);
  const chosenNow = useRef<string>(undefined);
  const close = () => { if (!chosenNow.current) onClose(); };
  const leave = (v: string) => {
    chosenNow.current = v;
    clearOpen();
    clearGrace();
    scrollOn(0);
    setIsLeaving(true);
    onLeaving?.(v);
  };
  // What the row shows is what a press on it chooses, and what it goes on showing while it blinks.
  const [isChosenAlternate, setIsChosenAlternate] = useState(false);
  const alternateOf = (e: MenuItem) => ((chosen === e.value ? isChosenAlternate : isOption) ? e.alternate : undefined);
  const shownLabel = (e: MenuItem) => alternateOf(e)?.label ?? e.label;
  const pick = (v: string) => {
    if (chosenNow.current) return;
    const item = itemOf(v);
    const alternate = item && alternateOf(item);
    const value = alternate?.value ?? v;
    if (isPreview || !own.current) return onPick(value);
    leave(v);
    light(v);
    setChosen(v);
    setIsChosenAlternate(!!alternate);
    native.afterDrawn(own.current, () => answer.current.onPick(value));
  };

  const turn = (v: string) => { if (!chosenNow.current) onSwitch?.(v); };

  // The scroll area of the rows, where the pointer is, and the way the menu is scrolling under it
  // (-1 up, 1 down, 0 not).
  const list = useRef<any>(null);
  const pointer = useRef<Pt | null>(null);
  const restingDir = useRef(0);
  // The strip at `p`: only at an end whose mark is at least half there, which is half a row from
  // the end (the mark fades in over a row, by what the core says is hidden). Before that the row
  // showing there is the pointer's. A scroll already on its way goes on to the end itself, or a
  // fling stopped just short of it would leave the list there.
  const stripAt = (p: Pt | null) => {
    if (!p || !own.current || !list.current) return 0;
    const view = native.rect(list.current);
    if (!view || !isInside(native.rect(own.current), p)) return 0;
    const dir = p[1] < view[1] + m.height ? -1 : p[1] >= view[1] + view[3] - m.height ? 1 : 0;
    if (!dir) return 0;
    const hidden = native.value(`${lk}-rows.${dir < 0 ? "above" : "below"}`) ?? 0;
    return hidden > (restingDir.current === dir ? 0 : m.height / 2) ? dir : 0;
  };
  // A pointer's press on a strip lands on the row hidden under it, which the pointer then rests
  // on: a press a screen reader makes on any other row chooses it.
  const isPressOnStrip = (v: string) => !!stripAt(pointer.current) && !!rows.current[v] && isInside(native.rect(rows.current[v]), pointer.current!);
  const scrollOn = (dir: number) => {
    if (dir === restingDir.current) return;
    restingDir.current = dir;
    if (list.current) native.fling(list.current, dir * SCROLL_SPEED);
  };
  // A row the keys moved to comes into view; the pointer's never does.
  const bringIn = (v: string) => {
    restingDir.current = 0;
    // What the scroll puts under a resting pointer is not pointed at until the pointer moves.
    hasMoved.current = false;
    if (rows.current[v]) native.reveal(rows.current[v]);
  };
  useLayoutEffect(() => {
    if (initialScroll === undefined && initial !== undefined) bringIn(initial);
  }, []);
  const onScroll = () => {
    console.error(`T2975 ${Date.now()} scroll above=${native.value(`${lk}-rows.above`)} rest=${restingDir.current} hi=${hiNow.current}`);
    const dir = stripAt(pointer.current);
    const hasStopped = !dir && restingDir.current !== 0;
    scrollOn(dir);
    // The end reached under a resting pointer: the row there is the pointer's again.
    if (hasStopped) { const e = pointer.current ? rowAt(pointer.current) : undefined; if (e) hoverAny(e, true); }
    // A submenu whose row is no longer in view closes.
    const open = openSubNow.current && rows.current[openSubNow.current.value];
    const r = open ? native.rect(open) : null, view = native.rect(list.current);
    if (r && view && (r[1] + r[3] / 2 < view[1] || r[1] + r[3] / 2 > view[1] + view[3])) { showSub(null); setAreKeysInSub(false); }
  };

  const itemOf = (v: string | null) => (v == null ? undefined : items.find((i) => i.value === v));
  const clearOpen = () => { if (timers.current.open) clearTimeout(timers.current.open); timers.current.open = null; };
  const clearGrace = () => { if (timers.current.grace) clearTimeout(timers.current.grace); timers.current.grace = null; };
  // The row waiting on the way to the submenu takes the highlight once the pointer has stopped
  // for SUBMENU_GRACE_MS (restarted by every move judged inside the triangle).
  const startGrace = () => {
    clearGrace();
    timers.current.grace = setTimeout(() => { timers.current.grace = null; const v = timers.current.pending; if (v !== undefined) highlight(v); }, SUBMENU_GRACE_MS);
  };
  const openSub = (v: string, hasKeys: boolean) => {
    clearOpen();
    clearGrace();
    setAreKeysInSub(hasKeys);
    light(v);
    showSub({ value: v, hasKeys });
  };
  // Highlight an item (the pointer or the keys): another item's submenu closes at once, this
  // one's opens after the delay.
  const highlight = (v: string | null) => {
    clearGrace();
    clearOpen();
    timers.current.pending = undefined;
    light(v);
    if (openSubNow.current && openSubNow.current.value !== v) { showSub(null); setAreKeysInSub(false); }
    const it = itemOf(v);
    if (v && it?.submenu && !it.isDisabled && openSubNow.current?.value !== v) timers.current.open = setTimeout(() => openSub(v, false), SUBMENU_OPEN_MS);
  };
  // A row lights under the pointer only once the pointer has moved over the menu (AppKit): a
  // menu that opens under a resting pointer (a submenu, or one opened from the keyboard) draws
  // no row lit in its first frame and none the frame after; the first move lights the row it
  // is over. The row the pointer rests on meanwhile is kept for that move.
  const hasMoved = useRef(false);
  const resting = useRef<string | null>(null);
  const onRowHover = (v: string, isOver: boolean) => {
    console.error(`T2975 ${Date.now()} row ${v} over=${isOver} at=${pointer.current} strip=${stripAt(pointer.current)} moved=${hasMoved.current} rest=${restingDir.current}`);
    if (chosenNow.current) return;
    if (isOver && stripAt(pointer.current)) return;
    if (!hasMoved.current) {
      resting.current = isOver ? v : resting.current === v ? null : resting.current;
      return;
    }
    hoverRow(v, isOver);
  };
  const onMove = (at: { x: number; y: number }) => {
    console.error(`T2975 ${Date.now()} move ${at.x},${at.y} rest=${restingDir.current} hi=${hiNow.current}`);
    if (chosenNow.current) return;
    // Rows scrolled under a pointer that has not moved leave the highlight where the keys put it.
    if (!hasMoved.current && pointer.current?.[0] === at.x && pointer.current[1] === at.y) return;
    pointer.current = [at.x, at.y];
    const dir = stripAt(pointer.current);
    scrollOn(dir);
    if (dir) {
      hasMoved.current = true;
      highlight(null);
      return;
    }
    if (!hasMoved.current) {
      hasMoved.current = true;
      if (resting.current) hoverRow(resting.current, true);
    }
    onPointer(at);
  };
  // The pointer over a row (`v`; null for a disabled one). With a submenu open and the pointer
  // on its way there, the row waits; otherwise it takes the highlight at once.
  const enterRow = (v: string | null) => {
    if (openSubNow.current && openSubNow.current.value !== v) {
      // The move that brought the pointer here, if it was long enough to judge (a jump), and
      // otherwise the moves that follow.
      const r = subRect(), a = timers.current.back, p = timers.current.apex;
      if (timers.current.pending === undefined && r && a && p && far(a, p) && !towardRect(a, p, r)) { highlight(v); return; }
      timers.current.pending = v;
      if (!timers.current.grace) startGrace();
      return;
    }
    highlight(v);
  };
  const hoverRow = (v: string, isOver: boolean) => {
    if (!isOver) {
      if (openSubNow.current) {
        // The open submenu's item stays highlighted; a row the pointer leaves no longer waits.
        if (timers.current.pending === v) { timers.current.pending = undefined; clearGrace(); }
        return;
      }
      clearOpen();
      if (hiNow.current === v) light(null);
      return;
    }
    setAreKeysInSub(false);
    onPointerInside?.();
    if (openSubNow.current?.value === v) { timers.current.pending = undefined; clearGrace(); return; }
    enterRow(v);
  };
  const onDisabledHover = (v: string, isOver: boolean) => {
    if (!hasMoved.current || chosenNow.current) return;
    if (isOver) enterRow(null);
    else if (openSubNow.current && timers.current.pending === null) { timers.current.pending = undefined; clearGrace(); }
  };
  // Every move over the menu: the safe triangle toward an open submenu (see the top of the file).
  const subRect = () => (openSubNow.current && subSurface.current ? native.rect(subSurface.current) : null);
  const onPointer = ({ x, y }: { x: number; y: number }) => {
    const p: Pt = [x, y];
    const r = subRect();
    if (!r || !timers.current.apex || timers.current.pending === undefined) {
      // No submenu, or the pointer has not yet gone over another row: the apex follows it.
      timers.current.back = timers.current.apex;
      timers.current.apex = p;
      return;
    }
    if (x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]) return; // in the submenu
    const a = timers.current.apex;
    if (!far(a, p)) return;
    if (towardRect(a, p, r)) {
      timers.current.apex = p;
      startGrace();
    } else {
      highlight(timers.current.pending);
    }
  };

  const move = (by: number) => {
    if (!enabled.length) return;
    const hi = hiNow.current;
    const at = enabled.findIndex((i) => i.value === hi);
    const next = at < 0 ? (by > 0 ? 0 : enabled.length - 1) : Math.min(enabled.length - 1, Math.max(0, at + by));
    highlight(enabled[next].value);
    bringIn(enabled[next].value);
  };
  const show = (v: string) => { highlight(v); bringIn(v); };
  const onKey = (e: Pick<KeyDownEvent, "key">) => {
    if (chosenNow.current) return;
    if (openSubNow.current && areKeysInSub && childKeys.current) return childKeys.current(e);
    const hi = hiNow.current;
    const it = itemOf(hi);
    switch (e.key) {
      case "ArrowDown": return move(1);
      case "ArrowUp": return move(-1);
      case "Home": return enabled.length && show(enabled[0].value);
      case "End": return enabled.length && show(enabled[enabled.length - 1].value);
      // The end and start directions: right and left while text runs left to right (Q86).
      case "ArrowRight":
        if (it && isSlider(it)) return setLevel(it, it.level! + LEVEL_STEP);
        if (hi && it?.submenu && !it.isDisabled) openSub(hi, true);
        else onSide?.(1);
        return;
      case "ArrowLeft":
        if (it && isSlider(it)) return setLevel(it, it.level! - LEVEL_STEP);
        return onBack ? onBack() : onSide?.(-1);
      case "Enter":
      case " ":
        if (hi && it?.submenu && !it.isDisabled) return openSub(hi, true);
        if (hi && isSwitch(it) && !it?.isDisabled) return turn(hi);
        if (isSlider(it)) return;
        // On macOS no key is held while the choice waits, and none may be lost to a picture: no blink.
        if (hi && enabled.some((i) => i.value === hi)) process.platform === "darwin" ? onPick(alternateOf(it!)?.value ?? hi) : pick(hi);
        else close();
        return;
      case "Escape":
      case "Tab":
        return close();
    }
    // Typing selects: the next enabled item whose label starts with what was typed within a second.
    const now = Date.now();
    const ty = typed.current;
    ty.text = now - ty.at < TYPEAHEAD_MS ? ty.text + e.key.toLowerCase() : e.key.toLowerCase();
    ty.at = now;
    const at = enabled.findIndex((i) => i.value === hi);
    const order = [...enabled.slice(at + (ty.text.length === 1 ? 1 : 0)), ...enabled.slice(0, at + (ty.text.length === 1 ? 1 : 0))];
    const found = order.find((i) => String(shownLabel(i)).toLowerCase().startsWith(ty.text));
    if (found) show(found.value);
  };

  if (keysTo) keysTo.current = onKey;

  // A held press (useHold): its moves go through the same hover and triangle as the pointer's
  // own, the row under it found from the rows' drawn rects; then on to an open submenu.
  const rows = useRef<Record<string, any>>({});
  const under = useRef<string | null>(null);
  const childDrive = useRef<MenuDrive | null>(null);
  // Only what is drawn: a row scrolled past the list's view is not under the pointer.
  const rowAt = (p: Pt) => (isInside(list.current ? native.rect(list.current) : null, p) ? items.find((e) => isInside(rows.current[e.value] ? native.rect(rows.current[e.value]) : null, p)) : undefined);
  const hoverAny = (e: MenuItem, isOver: boolean) => (e.isDisabled || isControl(e) ? onDisabledHover(e.value, isOver) : onRowHover(e.value, isOver));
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
        if (isSystem) return "inside";
        const isOnStrip = stripAt(p) !== 0;
        scrollOn(0);
        if (isOnStrip) return "inside";
        const r = childDrive.current?.up(p) ?? "none";
        if (r !== "none") return r;
        if (!isInside(own.current ? native.rect(own.current) : null, p)) return "none";
        const e = rowAt(p);
        if (e && !e.isDisabled && isSwitch(e)) { turn(e.value); return "inside"; }
        if (isSlider(e)) return "inside";
        if (e && !e.isDisabled && !e.submenu) { pick(e.value); return "chose"; }
        return "inside";
      },
      isSystem,
    };
  }
  // Cleared when this list goes, unless a list that replaced it has already put its own.
  useEffect(() => () => { if (drive && drive.current === mine.current) drive.current = null; }, []);
  const subItem = sub ? itemOf(sub.value) : undefined;
  if (isSystem) return undefined;
  return (
    <Surface
      ref={(n: any) => { own.current = n; if (surfaceRef) surfaceRef.current = n; }}
      measure
      $chosen={isLeaving}
      overlay={isPreview ? { ...overlay, modal: false } : overlay}
      onDismiss={overlay.modal ? close : undefined}
      onPointerMove={onMove}
      onAltKey={keysTo ? undefined : setIsAltDown}
      onHoverChange={(isOver: boolean) => { if (!isOver) { pointer.current = null; scrollOn(0); } }}
      role={role}
      aria-label={label}
      aria-description={description}
      testID={testID}
      focusable={!keysTo}
      aria-activedescendant={hi !== null && !itemOf(hi)?.isDisabled ? `${lk}-${hi}` : undefined}
      keys={keysTo ? undefined : ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End", "Enter", " ", "Escape", "Ctrl+Escape", "Mod+Escape", "Tab", "*"]}
      onKeyDown={keysTo ? undefined : onKey}
      style={minWidth ? { min_w: minWidth } : undefined}
    >
      {/* The rows sit in the menu itself: with a group between, VoiceOver's press does not reach
          them (T535). */}
      <Frame role="none">
      <Rows role="none" ref={list} measure scrollBar={false} scrollValue={`${lk}-rows`} endStrips={m.height} initialScroll={initialScroll === undefined ? undefined : { offset: initialScroll }} onScroll={onScroll} testID={`${lk}-rows`}>
        <IconContext.Provider value={{ size: m.icon, stroke: ICON_STROKE }}>
          {entries.map((e, k) => {
            if ("separator" in e) return <Separator key={`s${k}`} role="separator" style={{ ml: labelInset, mr: labelInset }} />;
            // Not told by itself: each of its rows is described by it, so that a reader who comes to
            // a row by an arrow or a letter hears it too (T1912).
            if ("group" in e) return <GroupLabel key={`g${k}`} role="none" style={{ ...text, pl: labelInset, pr: labelInset, pt: groupPad + 1, pb: groupPad - 1 }}>{e.group}</GroupLabel>;
            const isOn = role === "listbox" ? e.value === selected : !!e.isChecked;
            const isCheckable = role === "listbox" || e.isChecked !== undefined;
            const alternate = alternateOf(e);
            const isDestructive = alternate ? alternate.isDestructive : e.isDestructive;
            const percent = Math.round((e.level ?? 0) * 100);
            return (
              <Row
                key={e.value}
                $tone={e.isWarning ? "warning" : isDestructive ? "danger" : "normal"}
                role={isSlider(e) ? "slider" : isSwitch(e) ? "switch" : role === "menu" ? "menuitem" : "option"}
                range={isSlider(e) ? { v: e.level!, min: 0, max: 1, step: LEVEL_STEP, text: t.string`${percent}%` } : undefined}
                onAdjust={isSlider(e) ? (a: AdjustEvent) => setLevel(e, a.limit ? (a.limit === "min" ? 0 : 1) : a.value ?? e.level! + (a.step ?? 0) * LEVEL_STEP) : undefined}
                aria-label={shownLabel(e)}
                aria-description={e.description ?? e.detail ?? headings.get(e.value)}
                aria-selected={role === "listbox" ? isOn : undefined}
                aria-checked={e.isSwitchedOn ?? (role === "menu" && e.isChecked !== undefined ? isOn : undefined)}
                aria-haspopup={e.submenu ? "menu" : undefined}
                aria-expanded={e.submenu ? sub?.value === e.value : undefined}
                highlighted={hi === e.value && !e.isDisabled && chosen !== e.value}
                readerFocus={hasKeys && !areKeysInSub && hi === e.value && !e.isDisabled}
                disabled={e.isDisabled}
                focusable={false}
                onHoverChange={(isOver: boolean) => hoverAny(e, isOver)}
                onPress={e.isDisabled || isSlider(e) ? undefined : () => { if (!isPressOnStrip(e.value)) isSwitch(e) ? turn(e.value) : e.submenu ? openSub(e.value, false) : pick(e.value); }}
                testID={`${lk}-${e.value}`}
                ref={(n: any) => { rows.current[e.value] = n; }}
                measure
                style={{ ...text, h: m.height, pl: m.pad, pr: m.pad, radius: m.radius }}
              >
                {chosen === e.value ? <Blink role="none" testID={`${lk}-${e.value}-blink`} style={{ radius: m.radius }} /> : undefined}
                {hasIcons && !isSwitch(e) && !notes.has(e.value) ? <Slot $at="lead" style={slotStyle}>{e.app ? <AppIcon icon={e.app.file} size={m.icon + 4} /> : !e.icon ? undefined : isDrawnIcon(e.icon) ? <DrawnIconPicture picture={drawnOf(e.icon, false)} size={drawnSize} windows="all" testID={`${lk}-${e.value}-drawing`} /> : <Icon icon={e.icon} />}</Slot> : undefined}
                {isSlider(e) ? (
                  <SliderSlot role="none">
                    <Slider label={e.label} value={e.level} isDrawnInRow isSwipeable isDisabled={e.isDisabled} testID={`${lk}-${e.value}-slider`} onChange={(level) => setLevel(e, level)} />
                  </SliderSlot>
                ) : (
                  <>
                    <Labels role="none">
                      <Label $heading={isSwitch(e)} style={labelStyle(m)} testID={`${lk}-${e.value}-label`}>{shownLabel(e)}</Label>
                      {e.alternate ? <UnseenLabel role="none"><Label style={labelStyle(m)}>{alternate ? e.label : e.alternate.label}</Label></UnseenLabel> : undefined}
                    </Labels>
                    <Spacer />
                  </>
                )}
                {e.detail ? <Detail style={labelStyle(m)}>{e.detail}</Detail> : undefined}
                {e.shortcut && !isCheckable ? <Shortcut>{formatShortcut(e.shortcut)}</Shortcut> : undefined}
                {/* A row that opens a submenu and is checked has both, the check first. */}
                {e.submenu && isOn ? <Slot $at="trail" style={slotStyle} testID={`${lk}-${e.value}-on`} role="none"><Icon icon={check} /></Slot> : undefined}
                {isCheckable || e.submenu ? <Slot $at="trail" style={slotStyle} testID={`${lk}-${e.value}-end`} role="none">{e.submenu ? <Icon icon={chevronRight} /> : isOn ? <Icon icon={check} /> : undefined}</Slot> : undefined}
                {isSwitch(e) ? <SwitchSlot role="none"><Switch isDrawnOnly isChecked={e.isSwitchedOn} testID={`${lk}-${e.value}-switch`} /></SwitchSlot> : undefined}
                {e.submenu ? <SubAnchor style={{ abs: [-4.5, -4.5, -4.5, null] }} testID={`${lk}-${e.value}-at`} role="none" /> : undefined}
              </Row>
            );
          })}
        </IconContext.Provider>
      </Rows>
      <Strip $end="top" inert role="none" style={{ h: m.height + EDGE }} bind={[{ p: "opacity", src: `${lk}-rows.above`, i: [0, m.height], o: [0, 1] }]} testID={`${lk}-more-above`}>
        <Icon icon={chevronUp} size={m.icon} stroke={ICON_STROKE} />
      </Strip>
      <Strip $end="bottom" inert role="none" style={{ h: m.height + EDGE }} bind={[{ p: "opacity", src: `${lk}-rows.below`, i: [0, m.height], o: [0, 1] }]} testID={`${lk}-more-below`}>
        <Icon icon={chevronDown} size={m.icon} stroke={ICON_STROKE} />
      </Strip>
      </Frame>
      {sub && subItem?.submenu ? (
        <MenuList
          key={`${sub.value}${sub.hasKeys ? "-keys" : ""}`}
          entries={subItem.submenu}
          label={subItem.label}
          role="menu"
          overlay={{ anchor: `${lk}-${sub.value}-at`, side: "end", align: "start", gap: SUBMENU_GAP, fit: true, restore: false }}
          initial={sub.hasKeys ? subItem.submenu.filter(isMenuItem).find((i) => !i.isDisabled)?.value : undefined}
          keysTo={childKeys}
          hasKeys={areKeysInSub && (hasKeys || !keysTo)}
          onPick={onPick}
          onSwitch={onSwitch}
          onClose={onClose}
          onBack={() => { setAreKeysInSub(false); showSub(null); }}
          onLeaving={leave}
          onPointerInside={() => { clearGrace(); clearOpen(); timers.current.pending = undefined; setAreKeysInSub(true); light(sub.value); }}
          surfaceRef={subSurface}
          drive={childDrive}
          size={size}
          // Right on an item with no submenu goes on to the next menu of a menu bar.
          onSide={onSide ? (d) => { if (d > 0) onSide(d); } : undefined}
          isOptionHeld={isOption}
          testID={`${lk}-${sub.value}-menu`}
        />
      ) : undefined}
      {extra}
    </Surface>
  );
};
