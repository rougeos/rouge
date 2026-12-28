// A menu bar: a row of titles, each opening its menu below it (menuList.tsx has how every menu
// behaves).
import { native } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { isMenuItem, MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { isInside, useHold, type Pt } from "./menu-hold.ts";
import { MenuRowContext, menuRowWalk, placeText, type MenuRowStop } from "./menu-row.ts";
import { MenuList } from "./menuList.tsx";
import { PressableContext } from "./usePressable.ts";
import { sourceOf, type Text } from "@rouge-kit/intl";

//
// Types.
//

/** One menu of a menu bar: its title and its entries. */
export interface MenuBarMenu {
  readonly title: Text;
  readonly entries: MenuEntry[];
}

//
// Props.
//

export interface MenuBarProps {
  readonly menus: MenuBarMenu[];
  /** Previews only: this menu (by title) open. */
  readonly defaultOpen?: string;
  /** A title's key is `${testID}-${its title in lower case}`, its menu's that and `-menu`. */
  readonly testID: string;
  /** Renders a title: a pressable control, which takes the press that opens its menu, its open
   *  state and its key from the menu bar by itself, as Menu's trigger. */
  readonly title: (menu: MenuBarMenu) => ReactNode;
  readonly onAction: (value: string) => void;
}

//
// Style.
//

// Where a title is, for the live areas laid over the titles while a menu is open.
const TitleBox = tiwi.view`
  flex
  flex-row
`;

const LiveTitle = tiwi.view`
  flex
`;

//
// Component.
//

/**
 * A row of titles, each opening its menu below it, as a menu bar: a press on a title opens its
 * menu, and a press on the title of the open menu closes it. While one is open, the pointer on
 * another title opens that title's menu at once in its place, with no press, and Left and Right
 * (when the highlighted item has no submenu to go into) move to the menu before or after,
 * wrapping at the ends, with its first item highlighted, as in AppKit. In a row with other menus
 * (menuRow.tsx) they go on to those from its ends. With no menu open, the
 * pointer over the titles opens nothing. The titles' look is the caller's (`title`).
 *
 * How: the open menu is modal, so the titles under it take no input; while it is open, a live
 * area the size of each title is laid over it, inside the menu's own overlay, and those areas
 * hear the pointer and the press.
 */
export const MenuBar: FC<MenuBarProps> = props => {
  const { menus, defaultOpen, testID, title, onAction } = props;
  const at = defaultOpen ? menus.findIndex((m) => sourceOf(m.title) === defaultOpen) : -1;
  const [open, setOpen] = useState<{ i: number; isByKeys: boolean } | null>(at >= 0 ? { i: at, isByKeys: false } : null);
  const refs = useRef<any[]>([]);
  const sizes = useRef<([number, number] | null)[]>([]);
  const keyOf = (i: number) => `${testID}-${sourceOf(menus[i].title).toLowerCase()}`;
  // Each title's size, read before a menu opens so the live areas are right in its first frame.
  const measure = () => { sizes.current = menus.map((_, i) => { const r = refs.current[i] ? native.rect(refs.current[i]) : null; return r ? [r[2], r[3]] : null; }); };
  const show = (i: number, isByKeys: boolean) => { measure(); setOpen({ i, isByKeys }); };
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
  const row = useContext(MenuRowContext);
  const [ownWalk] = useState(() => menuRowWalk(native.rect));
  const walk = row ?? ownWalk;
  const showNow = useRef(show);
  showNow.current = show;
  const stops = useRef<MenuRowStop[]>([]);
  useEffect(() => {
    stops.current = menus.map((_, i) => ({ node: () => refs.current[i], open: () => showNow.current(i, true), close: () => setOpen(null) }));
    const ways = stops.current.map(walk.add);
    return () => ways.forEach((takeOut) => takeOut());
  }, [walk, menus.length]);
  const step = (by: 1 | -1, isHeld: boolean) => { if (open && !(row && isHeld)) walk.step(stops.current[open.i], by); };
  const menu = open ? menus[open.i] : null;
  // A press on a title, held: its menu opens, and the held pointer moves to another title's menu
  // as the pointer does with the button up; a release on any title leaves the menu open.
  const titleAt = (p: Pt) => menus.findIndex((_, i) => isInside(refs.current[i] ? native.rect(refs.current[i]) : null, p));
  const shown = useRef<number | null>(null);
  shown.current = open ? open.i : null;
  const pressed = useRef(0);
  const hold = useHold({ get current() { return refs.current[pressed.current]; } }, {
    open: () => show(pressed.current, false),
    close: () => setOpen(null),
    isOnTrigger: (p) => titleAt(p) >= 0,
    moveExtra: (p) => { const j = titleAt(p); if (j >= 0 && j !== shown.current) { shown.current = j; show(j, false); } },
  });
  return (
    <>
      {menus.map((m, i) => (
        <TitleBox key={sourceOf(m.title)} ref={(n: any) => { refs.current[i] = n; }} measure role="none" testID={`${keyOf(i)}-at`}>
          <PressableContext.Provider value={{ isOpen: open?.i === i, popup: "menu", testID: keyOf(i), onPress: () => { if (!hold.isOurs()) show(i, false); }, onTrack: (e) => { if (e.phase === "down") pressed.current = i; hold.onTrack(e); } }}>
            {title(m)}
          </PressableContext.Provider>
        </TitleBox>
      ))}
      {open && menu ? (
        <MenuList
          // Another menu is a new list: its highlight and submenu start afresh.
          key={`${open.i}${open.isByKeys ? "-keys" : ""}`}
          label={menu.title}
          description={row && placeText(row.placeOf(stops.current[open.i]))}
          entries={menu.entries}
          role="menu"
          overlay={{ anchor: keyOf(open.i), side: "bottom", align: "start", gap: 2, modal: !hold.isHeld, fit: true }}
          initial={open.isByKeys ? menu.entries.filter(isMenuItem).find((e) => !e.isDisabled)?.value : undefined}
          size={MENU_SIZE}
          drive={hold.drive}
          testID={`${keyOf(open.i)}-menu`}
          extra={menus.map((m, j) => {
            const s = sizes.current[j];
            if (!s || !(s[0] > 0)) return undefined;
            return (
              <LiveTitle
                key={sourceOf(m.title)}
                overlay={{ anchor: `${keyOf(j)}-at`, side: "bottom", align: "start", gap: -s[1], margin: 0, restore: false }}
                style={{ w: s[0], h: s[1] }}
                role="none"
                focusable={false}
                onHoverChange={(isOver: boolean) => { if (isOver && j !== open.i) show(j, false); }}
                onPress={() => (j === open.i ? setOpen(null) : show(j, false))}
                testID={`${keyOf(j)}-live`}
              />
            );
          })}
          onPick={(v) => { setOpen(null); onAction(v); }}
          onSwitch={onAction}
          onClose={() => setOpen(null)}
          onSide={step}
        />
      ) : undefined}
    </>
  );
};
