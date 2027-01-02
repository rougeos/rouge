// What a list and a table share: the selection (selection.ts) kept with its anchor and cursor,
// the keys, type-select, keeping the cursor's row in view, and the focus flag that picks the
// selection's look. The rows are a template list's (the core builds them); this is the part
// that runs on a press or a key, never per row while scrolling.
//
// A choice that grows or shrinks is said to a screen reader on Linux (T2623): Orca keeps its place on a row
// that stays chosen and says nothing, also when it gets the keys (heard with 50.3, T2635): nothing of Shift
// with an arrow, Shift or Command with a press, or Select All. VoiceOver says it itself. A plain arrow or press
// that goes to another row is left to the reader, which says that row.
//
// Two more that it says nothing of (heard with 50.3, T2644), and that are said here: the first arrow in a list or a
// table with nothing chosen, where it chooses the row the reader already stands on; and how many are chosen as the
// keyboard comes to a list, a table or a grid with several chosen.
import { plural, t } from "@rouge-kit/intl";
import { native, passKey, type FocusEvent, type HostNode, type KeyDownEvent, type KeyPress, type ScrollPlace } from "@rouge-kit/react";
import { useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";
import { EMPTY, hold, isSame, key, press, prune, take, tell, typeSelect, type Mods, type Rows, type SelectionMode, type SelectionState } from "./selection.ts";

const TYPEAHEAD_MS = 1000;

/** What type-select starts from, and goes back to when an arrow or a press moves the selection. */
const NOTHING_TYPED = { text: "", at: 0 };

export interface SelectableOptions {
  /** Every row's key in display order. */
  order: readonly string[];
  disabled: ReadonlySet<string>;
  /** A row's text for type-select. */
  text: (key: string) => string;
  rowHeight: number;
  /** The list has rows that are not `rowHeight` high (headings), which are not in `order`: where a
   *  row stands is the core's to say, so Home, End and a press ask it to show a place or a row,
   *  and no offset is worked out from `rowHeight`. Not with `grid`. */
  isUneven?: boolean;
  /** The rows' inset above the first and below the last (a content inset), in points: the
   *  keyboard's move to the first or the last row shows the list's start or end, the inset with
   *  it, and End scrolls past the last row by it. 0 by default. */
  inset?: number;
  /** The rows fade toward both ends (`scroll-fade`): a row under the fade is not in view, and the
   *  first and last rows take the list to its very end. */
  isFaded?: boolean;
  /** Items side by side, in a grid: how many stand in a line now, which only a key asks, and whether
   *  a line reads from the right. `rowHeight` is then a line's. */
  grid?: { readonly columns: RefObject<number>; readonly isRtl: boolean };
  /** With no row chosen the keyboard stands on the first one that can be (T2571): where the ring is
   *  drawn on a row. */
  hasFirstSpot?: boolean;
  mode: SelectionMode;
  selected?: readonly string[];
  defaultSelected?: readonly string[];
  /** `isFinal` is false for the changes of a sweep that is still going: one more call, with it
   *  true, ends the sweep, whether or not the keys changed since. */
  onSelectionChange?: (keys: string[], isFinal: boolean) => void;
}

/** The keys a list or a table takes while it has the focus. `Mod+a` is Select All (a chord is claimed only when named so: every other one goes on to the window's commands); `*` any character (type-select).
 *  Space, which `*` leaves out, is named because the renderer drops one that the focused element does
 *  not take: while a name is being typed it is a part of the name, else it is handed on to the
 *  window's commands (Quick Look). */
export const SELECTABLE_KEYS = ["ArrowDown", "ArrowUp", "Home", "End", "PageUp", "PageDown", "Mod+a", "*", " "];
/** The keys a grid takes. */
export const GRID_KEYS = [...SELECTABLE_KEYS, "ArrowLeft", "ArrowRight"];

/**
 * Keeps a row in view after the keyboard moved to it, in the frame that draws the move: `keep(k)`
 * notes the row, and the layout effect of the commit that changes the selection asks the list to
 * show it (`show` with `visible`: the smallest move), so the selection's records and the scroll
 * travel in one batch. Never a frame with the selected row outside the list. `place` shows another
 * place for it instead (the list's start for its first row, past a content inset).
 */
export function useKeepInView(listRef: RefObject<HostNode | null>) {
  const pending = useRef<ScrollPlace | null>(null);
  const [, bump] = useState(0);
  useLayoutEffect(() => {
    const p = pending.current;
    pending.current = null;
    if (p != null && listRef.current) native.show(listRef.current, p);
  });
  return (k: string | null, place?: ScrollPlace) => {
    if (k == null) return;
    pending.current = place ?? { visible: k };
    // A commit even when the selection does not change (the row is already selected).
    bump((x) => x + 1);
  };
}

export function useSelectable(o: SelectableOptions) {
  const rows: Rows = useMemo(() => ({ order: o.order, disabled: o.disabled }), [o.order, o.disabled]);
  const [kept, setKept] = useState(() => hold(o.selected ?? o.defaultSelected ?? []));
  // Controlled: the app's keys, with the anchor and cursor kept here. They follow a change that
  // is the app's own, in the render that brings it (selection.ts, `take`).
  const held = o.selected ? take(kept, o.selected) : kept;
  if (held !== kept) setKept(held);
  // The same keys in another array are the same selection, so that a render that changes nothing
  // prepares no row again.
  const given = useRef<Set<string> | undefined>(undefined);
  if (o.selected?.length !== given.current?.size || !o.selected?.every((k) => given.current?.has(k))) {
    given.current = o.selected && new Set(o.selected);
  }
  const keys = given.current;
  const own = held.state;
  const st: SelectionState = useMemo(() => prune(keys ? { ...own, selected: keys } : own, rows), [own, keys, rows]);
  const [focused, setFocused] = useState(false);
  const listRef = useRef<HostNode>(null);
  const bodyRef = useRef<HostNode>(null);
  const wrapRef = useRef<HostNode>(null);
  const keepRow = useKeepInView(listRef);
  // With an inset, the first and last rows are kept in view with it: the list's start or end.
  const columns = () => o.grid?.columns.current ?? 1;
  const lines = () => Math.ceil(o.order.length / columns());
  const keep = (k: string | null) => {
    const line = k == null ? -1 : Math.floor(o.order.indexOf(k) / columns());
    const hasEnds = !!o.inset || !!o.isFaded;
    keepRow(k, hasEnds && line === 0 ? "start" : hasEnds && line === lines() - 1 ? "end" : undefined);
  };

  // With nothing chosen and no cursor, the keyboard is on the first row that can be chosen.
  const first = o.hasFirstSpot && st.cursor === null && st.selected.size === 0 ? o.order.find((k) => !o.disabled.has(k)) ?? null : null;
  const countWords = (chosen: number) => t.string`${plural(chosen, { _0: "Nothing chosen", one: "# chosen", other: "# chosen" })}`;
  const arrive = (e: FocusEvent) => {
    if (!e.isFromKeyboard) return;
    if (first !== null) keep(first);
    if (process.platform !== "darwin" && st.selected.size > 1 && wrapRef.current) native.say(wrapRef.current, countWords(st.selected.size));
  };

  // Said once the choice is drawn: one an app refuses, or has not taken yet, is not told as made.
  const unsaid = useRef<{ readonly keys: readonly string[]; readonly words: string }>(undefined);
  useLayoutEffect(() => {
    const u = unsaid.current;
    if (u && wrapRef.current && isSame(u.keys, [...st.selected])) {
      unsaid.current = undefined;
      native.say(wrapRef.current, u.words);
    }
  });
  /** `isExtending`: Shift, Command or Select All, which add to a choice and take from it. `isStanding`: the row
   *  chosen is the one the reader stands on already, so it says nothing of it. */
  const note = (keys: readonly string[], chosenNext: ReadonlySet<string>, isExtending: boolean, isStanding: boolean) => {
    const added = keys.filter((k) => !st.selected.has(k));
    const removed = [...st.selected].filter((k) => !chosenNext.has(k));
    const isAnother = !isExtending && keys.length === 1 && added.length === 1;
    unsaid.current = undefined;
    if (process.platform === "darwin" || added.length + removed.length === 0) return;
    if (!isStanding && (o.mode !== "multiple" || isAnother)) return;
    const count = countWords(keys.length);
    // Of the row it stands on, the reader has said the name.
    const one = !isStanding && added.length + removed.length === 1 && keys.length > 0 ? added[0] ?? removed[0] : undefined;
    const name = one === undefined ? "" : o.text(one);
    const words = one === undefined ? count : added.length === 1 ? t.string`${name} added, ${count}` : t.string`${name} removed, ${count}`;
    unsaid.current = { keys, words };
  };

  const commit = (next: SelectionState, isExtending = false, isStanding = false) => {
    const keys = o.order.filter((k) => next.selected.has(k));
    note(keys, next.selected, isExtending, isStanding);
    // An app that answers late still shows the selection before: it hears of a move back to it.
    const isKnown = isSame(keys, [...st.selected]) && isSame(keys, held.told.at(-1) ?? keys);
    const told = isKnown ? undefined : keys;
    // A selection the app holds is recorded only after the app heard of it: one it refuses, by
    // throwing, leaves the anchor and the cursor with the selection that still stands. A list's own
    // selection moves whatever the handler does.
    if (!o.selected) setKept((h) => tell(h, next, undefined));
    if (told) o.onSelectionChange?.(told, true);
    if (o.selected) setKept((h) => tell(h, next, told));
  };

  /** The list's viewport: its height and how far it is scrolled. */
  const viewport = async () => {
    const list = listRef.current;
    if (!list || !bodyRef.current) return null;
    const [r, s] = await Promise.all([native.rect(bodyRef.current), native.scroll(list)]);
    return r && s ? { h: r[3], y: s[1], list } : null;
  };
  // Home, End and the Page keys scroll and leave the selection, as AppKit's table view.
  const scroll = async (to: "top" | "end" | "up" | "down") => {
    if (o.isUneven && listRef.current && (to === "top" || to === "end")) {
      native.show(listRef.current, to === "top" ? "start" : "end");
      return;
    }
    const v = await viewport();
    if (!v) return;
    // The core holds a scroll to the list's end; a list of even rows knows it without asking.
    const max = o.isUneven ? Number.MAX_SAFE_INTEGER : Math.max(0, lines() * o.rowHeight + 2 * (o.inset ?? 0) - v.h);
    const y = to === "top" ? 0 : to === "end" ? max : Math.min(max, Math.max(0, v.y + (to === "down" ? 1 : -1) * (v.h - o.rowHeight)));
    native.scrollTo(v.list, 0, y);
  };

  const typed = useRef(NOTHING_TYPED);
  /** On to the window's commands: whether one ran. */
  const pass = (e: KeyDownEvent) =>
    passKey({ key: e.key, shift: e.shift, cmd: e.cmd, alt: e.alt, ctrl: e.ctrl, repeat: e.repeat }, listRef.current);
  const chooseFirst = (k: string) => {
    commit({ selected: new Set([k]), anchor: k, cursor: k });
    keep(k);
  };
  /** Return chooses that row too, where no default button took it (T3071); a held one does not. */
  const onUnusedKey = (e: KeyPress) => {
    if (first === null || e.key !== "Enter" || e.cmd || e.ctrl) return false;
    if (!e.repeat) chooseFirst(first);
    return true;
  };
  const onKey = (e: KeyDownEvent) => {
    const mods: Mods = { shift: e.shift, cmd: e.cmd, alt: e.alt };
    // A space that does not go on a typed name chooses the row the keyboard came to.
    if (first !== null && e.key === " " && Date.now() - typed.current.at >= TYPEAHEAD_MS) return chooseFirst(first);
    switch (e.key) {
      case "Home": return void scroll("top");
      case "End": return void scroll("end");
      // The window's first: a document shown over the list turns its pages (Quick Look).
      case "PageUp": return void (pass(e) || scroll("up"));
      case "PageDown": return void (pass(e) || scroll("down"));
      case "ArrowLeft":
      case "ArrowRight":
      case "ArrowDown":
      case "ArrowUp": {
        typed.current = NOTHING_TYPED;
        const name = !o.grid?.isRtl ? e.key : e.key === "ArrowLeft" ? "ArrowRight" : e.key === "ArrowRight" ? "ArrowLeft" : e.key;
        const next = key(st, rows, name, mods, o.mode, columns());
        // With nothing chosen the reader is on a list's or a table's first row; in a grid it is on none.
        if (next) { commit(next, mods.shift, !o.grid && st.cursor === null && st.selected.size === 0 && next.cursor === o.order[0]); keep(next.cursor); }
        return;
      }
    }
    if (e.key === "a" && e.cmd) {
      const next = key(st, rows, "SelectAll", mods, o.mode);
      if (next) commit(next, true);
      return;
    }
    if (e.key.length !== 1 || e.cmd || e.ctrl) return;
    const now = Date.now();
    const before = now - typed.current.at < TYPEAHEAD_MS ? typed.current.text : "";
    if (e.key === " " && !before) {
      pass(e);
      return;
    }
    const text = before + e.key.toLowerCase();
    typed.current = { text, at: now };
    const k = typeSelect(rows, o.text, st.cursor, text);
    if (k != null) { commit({ selected: new Set([k]), anchor: k, cursor: k }); keep(k); }
  };

  // A pressed row of which a part is out of view is brought in, with the room the keys keep (T1953).
  // One wholly in view leaves the list where it is, also close to an edge. In a grid it is the item.
  // Where the rows fade, the renderer says what is clear of the fade, and moves nothing for a row
  // that is (T372).
  const showPressed = async (k: string) => {
    if (o.isFaded) return keep(k);
    const v = await viewport();
    if (!v) return;
    if (o.isUneven) {
      native.show(v.list, { visible: k });
      return;
    }
    const top = (o.inset ?? 0) + Math.floor(o.order.indexOf(k) / columns()) * o.rowHeight - v.y;
    if (top < -0.5 || top + o.rowHeight > v.h + 0.5) native.show(v.list, { visible: k });
  };

  // A press on a row (pointer: with its modifiers); the list takes the focus, as AppKit's does.
  const pressRow = (k: string, mods: Mods) => {
    typed.current = NOTHING_TYPED;
    commit(press(st, rows, k, mods, o.mode), mods.shift || mods.cmd);
    if (wrapRef.current) native.focus(wrapRef.current);
    void showPressed(k);
  };
  // A press on a grid's empty ground: nothing stays selected, as in the Finder, unless Shift or
  // Command is held. The grid has the focus all the same: the core gives it on the press.
  const pressEmpty = (mods: Mods) => {
    typed.current = NOTHING_TYPED;
    if (!mods.shift && !mods.cmd) commit(EMPTY);
  };
  // One change of a sweep (useSweep.ts). `told` is what the app heard last from this sweep, undefined
  // before the first; returns what it has heard after this one. The last call (`isFinal`) tells the
  // app once more if it heard anything, and says the count to a screen reader.
  const sweep = (next: SelectionState, before: SelectionState, told: readonly string[] | undefined, isFinal: boolean) => {
    const keys = o.order.filter((k) => next.selected.has(k));
    const isNew = !isSame(keys, told ?? o.order.filter((k) => before.selected.has(k)));
    // A pointer that moved over nothing new draws no item again.
    if (!isFinal && !isNew && told !== undefined && next.anchor === st.anchor && next.cursor === st.cursor) return told;
    const isTold = isFinal ? isNew || told !== undefined : isNew;
    if (isFinal && process.platform !== "darwin" && !isSame(keys, [...before.selected])) {
      unsaid.current = { keys, words: countWords(keys.length) };
    }
    if (!o.selected) setKept((h) => tell(h, next, undefined));
    if (isTold) o.onSelectionChange?.(keys, isFinal);
    if (o.selected) setKept((h) => tell(h, next, isTold ? keys : undefined));
    return isTold ? keys : told;
  };

  // The template's handlers are captured once; they reach the current state through this.
  const live = useRef(pressRow);
  live.current = pressRow;

  return {
    state: st, first, spot: first ?? st.cursor, arrive, focused, setFocused, listRef, bodyRef, wrapRef, onKey, onUnusedKey, live, commit, keep, pressEmpty, sweep,
  };
}

/**
 * Where a selected row sits in a run of selected rows, so a run draws as one shape with its
 * corners at its ends (AppKit's inset table merges adjacent selected rows the same way).
 */
export function runPosition(order: readonly string[], selected: ReadonlySet<string>, i: number): "one" | "top" | "mid" | "bot" {
  const up = i > 0 && selected.has(order[i - 1]!);
  const down = i < order.length - 1 && selected.has(order[i + 1]!);
  return up && down ? "mid" : up ? "bot" : down ? "top" : "one";
}
