// A button that opens a menu of actions below it (menuList.tsx has how every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { isMenuItem, MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { MenuGroupContext } from "./menu-group.ts";
import { useAnchorKey, useHold } from "./menu-hold.ts";
import { useMenuRowStop } from "./menu-row.ts";
import { MenuList } from "./menuList.tsx";
import { MenuLiveTitles } from "./menuLiveTitles.tsx";
import { PressableContext } from "./usePressable.ts";
import type { KeyDownEvent } from "@rouge-kit/react";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface MenuProps {
  /** The popup's accessible name (usually the trigger's). */
  readonly label: Text;
  readonly entries: MenuEntry[];
  /** Along the trigger's bottom edge: its start (default), centre or end. On a Mac the system's
   *  menu always opens at the start. */
  readonly align?: "start" | "center" | "end";
  /** The least width of the menu, in points: for one whose rows come and go as it is open (networks,
   *  devices), so that it does not change its width with them. Of this list alone, not of its
   *  submenus. Never less than a menu's own least (160). */
  readonly minWidth?: number;
  /** The key (test id) of an element that the menu opens over, in its middle, and not below its trigger:
   *  an icon's place in the dock. */
  readonly over?: string;
  /** The key (test id) of an element that the menu opens under in the trigger's stead: the shape a trigger
   *  draws, where the trigger takes presses past it (an item of a bar). Focus still returns to the trigger. */
  readonly anchor?: string;
  /** False while its entries are on their way, where they are asked for only as it opens: it is drawn once
   *  they are here, whole and at its size. The trigger is drawn open at once. Never for longer than a person
   *  takes for "at once" (100 ms): the app gives up then, and has it drawn without them. */
  readonly isReady?: boolean;
  /** Previews only: open. */
  readonly isInitiallyOpen?: boolean;
  /** Previews only: open, with this item's submenu showing. */
  readonly defaultSubmenu?: string;
  /** Previews only: with Option held. */
  readonly isInitiallyOptionHeld?: boolean;
  /** For a key that leads to the menu: each new number above 0 opens it with its first item
   *  highlighted, or closes it when it is open. */
  readonly openRequest?: number;
  /** For a surface that never has the keyboard (the locked screen): where the open menu puts its key
   *  handler. The keys come from there alone. */
  readonly keysTo?: { current: ((e: Pick<KeyDownEvent, "key">) => void) | null };
  /** On such a surface: the keys are on the trigger. */
  readonly hasKeys?: boolean;
  /** The key (test id) of an element of the surface that the open menu stays inside. It is then drawn in the
   *  surface, never in one of its own, which the locked screen's display server refuses. */
  readonly within?: string;
  readonly testID?: string;
  /** The trigger: a pressable control (a Button, an IconButton, or a control that calls
   *  usePressable), which takes the press that opens the menu, its open state and its key from
   *  the menu by itself (PressableContext). */
  readonly trigger: ReactNode;
  readonly onAction: (value: string) => void;
  /** Told true as the menu opens, and false as it closes, also when it goes from the screen while
   *  open: for what an app does only while its entries are seen. */
  readonly onOpenChange?: (isOpen: boolean) => void;
  /** Told the value of the entry that is marked: for a surface whose screen reader hears no focus, and says
   *  it in its own words. */
  readonly onHighlight?: (value: string | undefined) => void;
}

//
// Style.
//

// Where a menu's trigger is drawn (for a held press's points): as large as the trigger.
const TriggerBox = tiwi.view`
  flex
  flex-row
`;

//
// Component.
//

/** A button that opens a menu of actions below it. */
export const Menu: FC<MenuProps> = props => {
  const { label, entries, align = "start", minWidth, over, anchor, isReady = true, isInitiallyOpen, defaultSubmenu, isInitiallyOptionHeld, openRequest, keysTo, hasKeys, within, testID, trigger, onAction, onOpenChange, onHighlight } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen || !!defaultSubmenu);
  // The item chosen as the menu opens: the first that can be, when it was no pointer that opened it.
  const [initial, setInitial] = useState<string>();
  const [place, setPlace] = useState<Text>();
  const key = useAnchorKey(testID);
  const box = useRef<any>(null);
  const tell = useRef(onOpenChange);
  tell.current = onOpenChange;
  useEffect(() => {
    if (!isOpen) return;
    tell.current?.(true);
    return () => tell.current?.(false);
  }, [isOpen]);
  const row = useMenuRowStop(box, { open: () => openByKey(), close: () => setIsOpen(false) });
  const grouped = useContext(MenuGroupContext);
  const group = grouped?.walk;
  const open = (first: string | undefined) => {
    group?.measure();
    setInitial(first);
    setPlace(row?.place());
    setIsOpen(true);
  };
  const openNow = useRef(open);
  openNow.current = open;
  const owner = useRef({});
  useEffect(() => group?.add({ key, owner: owner.current, node: () => box.current, open: () => openNow.current(undefined), close: () => setIsOpen(false) }), [group, key]);
  const hold = useHold(box, {
    open: () => { if (group) group.shown.current = key; open(undefined); },
    close: () => (group ? group.closeAll() : setIsOpen(false)),
    isOnTrigger: group?.isOnMember,
    moveExtra: group?.follow,
  }, grouped && { drive: grouped.walk.drive, isHeld: grouped.isHeld, setIsHeld: grouped.setIsHeld });
  const openByKey = () => {
    const first = entries.filter(isMenuItem).find((i) => !i.isDisabled);
    // Not a slider in a row of menus, which the arrows go along (menuRow.tsx).
    open(row && first?.level !== undefined ? undefined : first?.value);
  };
  // A press that no pointer gesture owns: Space, or assistive technology.
  const onPress = () => {
    if (!hold.isOurs()) openByKey();
  };
  // A number that stood at the mount is an old request.
  const requestAtMount = useRef(openRequest);
  useEffect(() => {
    if (!openRequest || openRequest === requestAtMount.current) return;
    if (isOpen) setIsOpen(false);
    else openByKey();
  }, [openRequest]);
  return (
    <>
      <TriggerBox ref={box} measure role="none" testID={`${key}-at`}>
        <PressableContext.Provider value={{ isOpen, popup: "menu", testID: key, hasKeys, onPress, onTrack: hold.onTrack }}>
          {trigger}
        </PressableContext.Provider>
      </TriggerBox>
      {isOpen && isReady ? (
        <MenuList
          label={label}
          description={place}
          entries={entries}
          role="menu"
          minWidth={minWidth}
          overlay={over
            ? { anchor: over, side: "top", align: "center", gap: 4, modal: !hold.isHeld, fit: true, within }
            : { anchor: anchor ?? key, opener: anchor === undefined ? undefined : key, side: "bottom", align, gap: 2, modal: !hold.isHeld, fit: true, within }}
          size={MENU_SIZE}
          initial={initial}
          openSubmenu={defaultSubmenu}
          isOptionHeld={isInitiallyOptionHeld}
          keysTo={keysTo}
          hasKeys={!!keysTo}
          drive={hold.drive}
          testID={`${key}-menu`}
          extra={group ? <MenuLiveTitles group={group} openKey={key} onClose={() => setIsOpen(false)} /> : undefined}
          onPick={(v) => { setIsOpen(false); onAction(v); }}
          onSwitch={onAction}
          onHighlight={onHighlight}
          onClose={() => setIsOpen(false)}
          onSide={row?.step}
        />
      ) : undefined}
    </>
  );
};
