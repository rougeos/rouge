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
  /** What it is known by, where titles are no names: those of another program can be the same twice. Without one
   *  it is known by its title, in lower case. */
  readonly id?: string;
  readonly title: Text;
  /** Undefined while they are on their way, where they are asked for only as the menu opens (`onOpenChange`): it is
   *  drawn once they are here, whole and at its size. Its title is drawn open at once, and the menu that was open
   *  before stays until then and takes no choice. Never for longer than a person takes for "at once" (100 ms):
   *  the app has something else drawn then. */
  readonly entries: MenuEntry[] | undefined;
}

//
// Props.
//

export interface MenuBarProps {
  readonly menus: MenuBarMenu[];
  /** Previews only: this menu (by title) open. */
  readonly defaultOpen?: string;
  /** A title's key is `${testID}-${its menu's id}`, its menu's that and `-menu`. */
  readonly testID: string;
  /** Renders a title: a pressable control, which takes the press that opens its menu, its open
   *  state and its key from the menu bar by itself, as Menu's trigger. */
  readonly title: (menu: MenuBarMenu) => ReactNode;
  /** As Menu's `anchor`, from a title's key: the element its menu opens under, where the title takes presses
   *  past its shape. */
  readonly anchorOf?: (key: string) => string;
  /** For a key that leads to the menus, as Menu's: each new number above 0 opens the first with its
   *  first item highlighted, or closes the one that is open. */
  readonly openRequest?: number;
  /** Nothing of it can be used now, as of a program that does not answer: the titles take no press, a menu
   *  that is open closes, and Left and Right of the row pass them by. The titles' look is the caller's. */
  readonly isDisabled?: boolean;
  readonly onAction: (value: string) => void;
  /** Told the id of the menu that opens, and undefined as none is open any more, also when the bar goes from the
   *  screen: for what an app does only while a menu's entries are seen. */
  readonly onOpenChange?: (id: string | undefined) => void;
}

/** The menu that is open. */
interface Open {
  readonly id: string;
  readonly isByKeys: boolean;
}

const idOf = ({ id, title }: MenuBarMenu): string => id ?? sourceOf(title).toLowerCase();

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
  const { menus, defaultOpen, testID, title, anchorOf, openRequest, isDisabled, onAction, onOpenChange } = props;
  const first = defaultOpen ? menus.find((m) => sourceOf(m.title) === defaultOpen) : undefined;
  const [wanted, setOpen] = useState<Open | undefined>(first && { id: idOf(first), isByKeys: false });
  // One that went from the bar while it was open is not open.
  const menu = wanted && !isDisabled ? menus.find((m) => idOf(m) === wanted.id) : undefined;
  const open = menu && wanted;
  useEffect(() => { if (wanted && !menu) setOpen(undefined); }, [wanted, !menu]);
  const refs = useRef(new Map<string, any>());
  const sizes = useRef(new Map<string, readonly [number, number]>());
  const keyOf = (id: string) => `${testID}-${id}`;
  const rectOf = (id: string) => { const node = refs.current.get(id); return node ? native.rect(node) : null; };
  // Each title's size, read before a menu opens so the live areas are right in its first frame.
  const measure = () => {
    sizes.current.clear();
    for (const m of menus) { const r = rectOf(idOf(m)); if (r && r[2] > 0) sizes.current.set(idOf(m), [r[2], r[3]]); }
  };
  const show = (id: string, isByKeys: boolean) => { measure(); setOpen({ id, isByKeys }); };
  // Open from the start (a preview): the titles are measured once they have been drawn.
  const [, redraw] = useState(0);
  useEffect(() => {
    if (!open) return;
    let tries = 0, timer: ReturnType<typeof setTimeout> | undefined;
    const tryMeasure = () => {
      measure();
      if (sizes.current.size === menus.length) redraw((n) => n + 1);
      else if (++tries < 20) timer = setTimeout(tryMeasure, 50);
    };
    tryMeasure();
    return () => clearTimeout(timer);
  }, []);
  // A number that stood at the mount is an old request.
  const requestAtMount = useRef(openRequest);
  useEffect(() => {
    if (!openRequest || openRequest === requestAtMount.current) return;
    if (open) setOpen(undefined);
    else if (menus[0] && !isDisabled) show(idOf(menus[0]), true);
  }, [openRequest]);
  const tell = useRef(onOpenChange);
  tell.current = onOpenChange;
  const hasTold = useRef(false);
  useEffect(() => {
    if (open || hasTold.current) tell.current?.(open?.id);
    hasTold.current = !!open;
  }, [open?.id]);
  useEffect(() => () => { if (hasTold.current) tell.current?.(undefined); }, []);
  const row = useContext(MenuRowContext);
  const [ownWalk] = useState(() => menuRowWalk(native.rect));
  const walk = row ?? ownWalk;
  const showNow = useRef(show);
  showNow.current = show;
  const stops = useRef(new Map<string, MenuRowStop>());
  const ids = menus.map(idOf);
  useEffect(() => {
    stops.current = new Map((isDisabled ? [] : ids).map((id) => [id, { node: () => refs.current.get(id) ?? null, open: () => showNow.current(id, true), close: () => setOpen(undefined) }]));
    const ways = [...stops.current.values()].map(walk.add);
    return () => ways.forEach((takeOut) => takeOut());
  }, [walk, JSON.stringify(ids), isDisabled]);
  const step = (by: 1 | -1) => { const stop = open && stops.current.get(open.id); if (stop) walk.step(stop, by); };
  // The menu that is drawn: the open one, and until its entries are here the one that was drawn before it.
  const drawnBefore = useRef<{ readonly open: Open; readonly menu: MenuBarMenu; readonly entries: MenuEntry[] }>(undefined);
  drawnBefore.current = !open ? undefined : menu?.entries ? { open, menu, entries: menu.entries } : drawnBefore.current;
  const drawn = drawnBefore.current;
  const isWaiting = drawn?.open.id !== open?.id;
  // A press on a title, held: its menu opens, and the held pointer moves to another title's menu
  // as the pointer does with the button up; a release on any title leaves the menu open.
  const titleAt = (p: Pt) => ids.find((id) => isInside(rectOf(id), p));
  const shown = useRef<string>(undefined);
  shown.current = open?.id;
  const pressed = useRef(ids[0]);
  const hold = useHold({ get current() { return refs.current.get(pressed.current); } }, {
    open: () => show(pressed.current, false),
    close: () => setOpen(undefined),
    isOnTrigger: (p) => titleAt(p) !== undefined,
    moveExtra: (p) => { const id = titleAt(p); if (id !== undefined && id !== shown.current) { shown.current = id; show(id, false); } },
  });
  const placeOf = (id: string) => { const stop = stops.current.get(id); return row && stop && placeText(row.placeOf(stop)); };
  return (
    <>
      {menus.map((m) => {
        const id = idOf(m);
        return (
          <TitleBox key={id} ref={(n: any) => { if (n) refs.current.set(id, n); else refs.current.delete(id); }} measure role="none" testID={`${keyOf(id)}-at`}>
            <PressableContext.Provider value={{ isOpen: open?.id === id, popup: "menu", testID: keyOf(id), isDisabled, onPress: () => { if (!hold.isOurs()) show(id, false); }, onTrack: (e) => { if (e.phase === "down") pressed.current = id; hold.onTrack(e); } }}>
              {title(m)}
            </PressableContext.Provider>
          </TitleBox>
        );
      })}
      {open && drawn ? (
        <MenuList
          // Another menu is a new list: its highlight and submenu start afresh.
          key={`${drawn.open.id}${drawn.open.isByKeys ? "-keys" : ""}`}
          label={drawn.menu.title}
          description={placeOf(drawn.open.id)}
          entries={drawn.entries}
          role="menu"
          overlay={{ anchor: anchorOf?.(keyOf(drawn.open.id)) ?? keyOf(drawn.open.id), opener: anchorOf === undefined ? undefined : keyOf(drawn.open.id), side: "bottom", align: "start", gap: 2, modal: !hold.isHeld, fit: true }}
          initial={drawn.open.isByKeys ? drawn.entries.filter(isMenuItem).find((e) => !e.isDisabled)?.value : undefined}
          size={MENU_SIZE}
          drive={hold.drive}
          testID={`${keyOf(drawn.open.id)}-menu`}
          extra={menus.map((m) => {
            const id = idOf(m);
            const size = sizes.current.get(id);
            if (!size) return undefined;
            return (
              <LiveTitle
                key={id}
                overlay={{ anchor: `${keyOf(id)}-at`, side: "bottom", align: "start", gap: -size[1], margin: 0, restore: false }}
                style={{ w: size[0], h: size[1] }}
                role="none"
                focusable={false}
                onHoverChange={(isOver: boolean) => { if (isOver && id !== open.id) show(id, false); }}
                onPress={() => (id === open.id ? setOpen(undefined) : show(id, false))}
                testID={`${keyOf(id)}-live`}
              />
            );
          })}
          onPick={(v) => { if (!isWaiting) { setOpen(undefined); onAction(v); } }}
          onSwitch={(v) => { if (!isWaiting) onAction(v); }}
          onClose={() => setOpen(undefined)}
          onSide={step}
        />
      ) : undefined}
    </>
  );
};
