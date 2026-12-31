// The menu of a list's rows (T1670): what a ContextMenu whose entries are made for the rows gives the
// table, list, grid of icons or sidebar inside it, and what that one does for it (in the grid a "row"
// is an item). The app writes the entries and no more: which rows a
// menu is about, where it opens and when it goes are here, for every list the same.
//
// As a Mac's lists do (D63): a secondary press on a row that is not selected is about that row alone and
// leaves the selection as it is; on a selected row, about every selected row; on the space around the
// rows, about none. A header and a disabled row open no menu. The menu key and Shift F10 are about the
// selection, and the menu opens under the keyboard's row.
//
// While a name is edited, its own row opens no menu, and a press on another one only takes the focus
// from the field, so that the app says whether the edit ends.
//
// Rows are named by their keys throughout. The core says which record was pressed, and where, so a list
// that scrolled or was sorted in the same frame cannot give another row.
import { native, type HostNode } from "@rouge-kit/react";
import { createContext, useCallback, useContext, useEffect, useId, useLayoutEffect, useReducer, useRef, type RefObject } from "react";
import { GRID_KEYS, SELECTABLE_KEYS } from "./selectable.ts";

/** Where a menu opens: at a point in the window, or under an element, by its key (`testID`). */
export type MenuPlace = { readonly at: [number, number] } | { readonly under: string };

export interface OpenMenu {
  readonly place: MenuPlace;
  /** The rows it is about, in the order shown; none for a press beside the rows. */
  readonly rows: readonly string[];
  /** The list that asked. None for a press beside the rows, and in a preview: any list inside. */
  readonly list: string | undefined;
  /** The menu key asked, and no pointer: its first item is highlighted, as in a Menu opened by Space. */
  readonly isByKeys: boolean;
  /** Told when the menu is closed with nothing chosen, or has nothing to show and does not open. */
  readonly onNothingChosen?: () => void;
}

export interface RowMenu {
  readonly open: OpenMenu | undefined;
  readonly show: (menu: OpenMenu) => void;
  readonly close: () => void;
}

/** Given by a ContextMenu whose entries are made for the rows; `undefined` under any other. */
export const RowMenuContext = createContext<RowMenu | undefined>(undefined);

/** The menu key and Shift F10, by the one name the core gives both. */
export const MENU_KEY = "ContextMenu";
/** A control's keys inside a menu for its rows. */
export const KEYS_WITH_MENU = [...SELECTABLE_KEYS, MENU_KEY];
export const GRID_KEYS_WITH_MENU = [...GRID_KEYS, MENU_KEY];
/** The menu's own, over something other than rows, whose controls keep theirs. */
export const MENU_KEYS = [MENU_KEY];

/** How long after its menu goes a list waits to hear that the keyboard is back, before it asks where
 *  the keyboard went. It hears within a frame or two. */
const BACK_WITHIN_MS = 100;

/** A secondary press that opens nothing, and that nothing around it hears. */
export const noMenu = () => {};

export interface RowMenuOptions {
  /** Every row's key in display order. */
  readonly order: readonly string[];
  readonly disabled: ReadonlySet<string>;
  readonly selected: ReadonlySet<string>;
  /** The keyboard's row. */
  readonly cursor: string | null;
  /** The key (`testID`) of the element that draws a row. */
  readonly elementOf: (row: string) => string;
  /** The list has the focus. */
  readonly isFocused: boolean;
  /** What has the list's focus: a press on a row gives it that. */
  readonly holder: RefObject<HostNode | null>;
  /** A row's name is being edited. */
  readonly isEditing?: RefObject<boolean>;
  /** Brings a row into view in the commit that opens the menu. */
  readonly keep: (row: string) => void;
  /** A menu the list asked for went away, or never opened, with nothing chosen. */
  readonly onNothingChosen?: () => void;
  /** Where a menu about no row opens from the keyboard. */
  readonly blankPlace: () => [number, number] | undefined;
}

/** A list's side of the menu; `undefined` when no menu around it is made for the rows. */
export function useRowMenu(o: RowMenuOptions) {
  const menu = useContext(RowMenuContext);
  const list = useId();
  const open = menu?.open && (menu.open.list ?? list) === list ? menu.open : undefined;

  // A menu is about rows that are here and can be acted on. One that goes, or is disabled, takes the
  // menu with it.
  const close = menu?.close;
  useEffect(() => {
    if (open && open.rows.length > 0) {
      const here = new Set(o.order);
      if (open.rows.some(row => !here.has(row) || o.disabled.has(row))) {
        close?.();
      }
    }
  }, [open, close, o.order, o.disabled]);

  // While the menu is open the list keeps the look it had: the menu is the list's, whether or not it
  // takes the focus, which the system's own does not.
  const had = useRef(o.isFocused);
  if (!open) {
    had.current = o.isFocused;
  }
  // The menu goes before the list hears that the keyboard is back: the look it had under the menu
  // stays until then (T2863), or until the keyboard is found to be somewhere else.
  const kept = useRef(false);
  if (open) {
    kept.current = had.current || open.list === list;
  } else if (o.isFocused) {
    kept.current = false;
  }
  const isFocused = kept.current || o.isFocused;
  const [, redraw] = useReducer((turn: number) => turn + 1, 0);
  const isOpen = open !== undefined;
  useLayoutEffect(() => {
    if (isOpen || !kept.current) {
      return undefined;
    }
    // Not asked at once: `focusPlace` reads the frame on screen, which on a Mac is still the one with
    // the menu.
    const late = setTimeout(() => {
      if (o.holder.current) {
        void native.focusPlace(o.holder.current).then(place => {
          if (!place) {
            kept.current = false;
            redraw();
          }
        });
      }
    }, BACK_WITHIN_MS);
    return () => clearTimeout(late);
  }, [isOpen]);

  // A template row's handlers are captured once: they reach the current state through this.
  const focus = () => {
    if (o.holder.current) {
      native.focus(o.holder.current);
    }
  };
  const press = (row: string, at: { readonly x: number; readonly y: number }) => {
    // The other button's press leaves the field, and the app says whether the edit ends.
    if (o.isEditing?.current) {
      focus();
      return;
    }
    if (o.disabled.has(row)) {
      o.onNothingChosen?.();
      return;
    }
    const isSelected = o.selected.has(row);
    // As the other button's press does. It also leaves no other focus ring beside the outline.
    focus();
    menu?.show({
      place: { at: [at.x, at.y] },
      rows: isSelected ? o.order.filter(key => o.selected.has(key)) : [row],
      list,
      isByKeys: false,
      onNothingChosen: o.onNothingChosen,
    });
  };
  const live = useRef(press);
  live.current = press;
  const onPress = useCallback((row: string, at: { readonly x: number; readonly y: number }) => live.current(row, at), []);

  if (!menu) {
    return undefined;
  }
  const only = open?.rows.length === 1 ? open.rows[0] : undefined;
  return {
    isOpen,
    /** The one row it is about. */
    only,
    /** The one row it is about, when the selection does not say so: the list outlines it. */
    outlined: only !== undefined && !o.selected.has(only) ? only : undefined,
    isFocused,
    onPress,
    /** The menu key: about the selection. */
    openForSelection: () => {
      const rows = o.order.filter(key => o.selected.has(key));
      const under = o.cursor !== null && o.selected.has(o.cursor) ? o.cursor : rows[0];
      if (under !== undefined) {
        o.keep(under);
        menu.show({ place: { under: o.elementOf(under) }, rows, list, isByKeys: true, onNothingChosen: o.onNothingChosen });
        return;
      }
      const at = o.blankPlace();
      if (at) {
        menu.show({ place: { at }, rows: [], list, isByKeys: true });
      }
    },
  };
}
