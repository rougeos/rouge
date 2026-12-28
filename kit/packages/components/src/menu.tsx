// A button that opens a menu of actions below it (menuList.tsx has how every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { isMenuItem, MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey, useHold } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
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
  /** Previews only: open. */
  readonly isInitiallyOpen?: boolean;
  /** Previews only: open, with this item's submenu showing. */
  readonly defaultSubmenu?: string;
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
  const { label, entries, align = "start", isInitiallyOpen, defaultSubmenu, openRequest, keysTo, hasKeys, within, testID, trigger, onAction, onOpenChange } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen || !!defaultSubmenu);
  // The item chosen as the menu opens: the first that can be, when it was no pointer that opened it.
  const [initial, setInitial] = useState<string>();
  const key = useAnchorKey(testID);
  const box = useRef<any>(null);
  const tell = useRef(onOpenChange);
  tell.current = onOpenChange;
  useEffect(() => {
    if (!isOpen) return;
    tell.current?.(true);
    return () => tell.current?.(false);
  }, [isOpen]);
  const hold = useHold(box, { open: () => { setInitial(undefined); setIsOpen(true); }, close: () => setIsOpen(false) });
  const openByKey = () => {
    setInitial(entries.filter(isMenuItem).find((i) => !i.isDisabled)?.value);
    setIsOpen(true);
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
      <TriggerBox ref={box} measure role="none">
        <PressableContext.Provider value={{ isOpen, popup: "menu", testID: key, hasKeys, onPress, onTrack: hold.onTrack }}>
          {trigger}
        </PressableContext.Provider>
      </TriggerBox>
      {isOpen ? (
        <MenuList
          label={label}
          entries={entries}
          role="menu"
          overlay={{ anchor: key, side: "bottom", align, gap: 2, modal: !hold.isHeld, fit: true, within }}
          size={MENU_SIZE}
          initial={initial}
          openSubmenu={defaultSubmenu}
          keysTo={keysTo}
          hasKeys={!!keysTo}
          drive={hold.drive}
          testID={`${key}-menu`}
          onPick={(v) => { setIsOpen(false); onAction(v); }}
          onSwitch={onAction}
          onClose={() => setIsOpen(false)}
        />
      ) : undefined}
    </>
  );
};
