// A menu that opens at the pointer on a secondary press, or over what was pressed (menuList.tsx has how
// every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useCallback, useEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import { isMenuItem, MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
import { RowMenuContext, type OpenMenu } from "./row-menu.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface ContextMenuProps {
  readonly label: Text;
  /** A function makes them for the rows of a table, list, sidebar or grid of icons inside (the grid's
   *  items), by their keys: every selected row for a
   *  press on one of them or for the menu key, the pressed row alone for one that is not selected (the
   *  selection stays), and `[]` for a press beside the rows. With no entries, no menu opens. Neither
   *  does one on a table's header or on a disabled row, where it is not called. A list or a function,
   *  for as long as the menu is there. */
  readonly entries: MenuEntry[] | ((rows: readonly string[]) => MenuEntry[]);
  /** Over the children and in their middle, not at the pointer: an icon's in the dock. */
  readonly side?: "top";
  /** For a key that leads to the menu, where the menu key and Shift F10 do not: each new number above 0 opens
   *  it with its first item highlighted. With `side` and a list of entries. */
  readonly openRequest?: number;
  /** Previews only: open at this point in the window. */
  readonly defaultAt?: [number, number];
  /** Previews only: with `defaultAt`, open for these rows. */
  readonly defaultRows?: readonly string[];
  /** Previews only: with this item's submenu showing. */
  readonly defaultSubmenu?: string;
  /** The area grows to fill its column, as a list's pane does (a context menu over a table). */
  readonly shouldFill?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
  /** `rows`: the ones the menu opened for, `[]` when the entries are a list. The menu closes when one of
   *  them goes or is disabled. */
  readonly onAction: (value: string, rows: readonly string[]) => void;
  readonly onOpenChange?: (isOpen: boolean) => void;
}

//
// Style.
//

const Region = tiwi.view`
  flex
  flex-col

  ${{
    fill: `
      grow
      min-h-0
    `,
  }}
`;

//
// Component.
//

/** A menu that opens at the pointer on a secondary press (right-click, Control-click) over its children. */
export const ContextMenu: FC<ContextMenuProps> = props => {
  const { label, entries, side, openRequest, defaultAt, defaultRows = [], defaultSubmenu, shouldFill, testID, children, onAction, onOpenChange } = props;
  const [asked, setAsked] = useState<OpenMenu | undefined>(defaultAt && { place: { at: defaultAt }, rows: defaultRows, list: undefined, isByKeys: false });
  const key = useAnchorKey(testID && `${testID}-menu`);
  const region = useAnchorKey(testID);
  const isForRows = typeof entries === "function";
  const now = useRef(entries);
  now.current = entries;
  const close = useCallback(() => setAsked(undefined), []);
  const show = useCallback((menu: OpenMenu) => {
    if (typeof now.current !== "function" || now.current(menu.rows).length > 0) {
      setAsked(menu);
    } else {
      menu.onNothingChosen?.();
    }
  }, []);

  // A number that stood at the mount is an old request.
  const requestAtMount = useRef(openRequest);
  useEffect(() => {
    if (openRequest && openRequest !== requestAtMount.current) {
      show({ place: { at: [0, 0] }, rows: [], list: undefined, isByKeys: true });
    }
  }, [openRequest]);

  const shown = typeof entries !== "function" ? entries : asked ? entries(asked.rows) : [];
  // Nothing is left to choose: it is closed, and does not come back with the next entries.
  const isEmpty = isForRows && shown.length === 0;
  const open = isEmpty ? undefined : asked;
  useEffect(() => {
    if (asked && isEmpty) {
      close();
    }
  }, [asked, isEmpty, close]);
  const isOpen = open !== undefined;
  // (A block: what the caller's function returns is no cleanup.)
  useEffect(() => { onOpenChange?.(isOpen); }, [isOpen]);
  // A choice runs a frame after it is made (menuList.tsx). If the menu was closed meanwhile, for a row
  // that went, nothing is done.
  const openNow = useRef(open);
  openNow.current = open;
  const rowMenu = useMemo(() => (isForRows ? { open, show, close } : undefined), [isForRows, open, show, close]);

  return (
    <Region
      $fill={shouldFill}
      onContextMenu={(p: { x: number; y: number }) => show({ place: { at: [p.x, p.y] }, rows: [], list: undefined, isByKeys: false })}
      testID={side ? region : testID}
    >
      <RowMenuContext.Provider value={rowMenu}>{children}</RowMenuContext.Provider>
      {open ? (
        <MenuList
          // A new opening is a new menu (its rows light only after the pointer moves over it).
          key={"at" in open.place ? open.place.at.join(",") : open.place.under}
          label={label}
          entries={shown}
          role="menu"
          overlay={side ? { anchor: region, side, align: "center", gap: 4, modal: true, restore: false } : "at" in open.place
            ? { at: open.place.at, side: "end", align: "start", gap: 0, modal: true, restore: false }
            : { anchor: open.place.under, side: "bottom", align: "start", gap: 2, modal: true, restore: false }}
          size={MENU_SIZE}
          initial={open.isByKeys ? shown.filter(isMenuItem).find((e) => !e.isDisabled)?.value : undefined}
          openSubmenu={defaultSubmenu}
          testID={key}
          onSwitch={(v) => onAction(v, open.rows)}
          onPick={(v) => {
            if (openNow.current === open) {
              close();
              onAction(v, open.rows);
            }
          }}
          onClose={() => {
            open.onNothingChosen?.();
            close();
          }}
        />
      ) : undefined}
    </Region>
  );
};
