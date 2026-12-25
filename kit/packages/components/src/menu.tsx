// A button that opens a menu of actions below it (menuList.tsx has how every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useRef, useState, type FC, type ReactNode } from "react";
import { MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey, useHold } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
import { PressableContext } from "./usePressable.ts";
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
  readonly testID?: string;
  /** The trigger: a pressable control (a Button, an IconButton, or a control that calls
   *  usePressable), which takes the press that opens the menu, its open state and its key from
   *  the menu by itself (PressableContext). */
  readonly trigger: ReactNode;
  readonly onAction: (value: string) => void;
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
  const { label, entries, align = "start", isInitiallyOpen, defaultSubmenu, testID, trigger, onAction } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen || !!defaultSubmenu);
  const key = useAnchorKey(testID);
  const box = useRef<any>(null);
  const hold = useHold(box, { open: () => setIsOpen(true), close: () => setIsOpen(false) });
  return (
    <>
      <TriggerBox ref={box} measure role="none">
        <PressableContext.Provider value={{ isOpen, popup: "menu", testID: key, onPress: () => { if (!hold.isOurs()) setIsOpen(true); }, onTrack: hold.onTrack }}>
          {trigger}
        </PressableContext.Provider>
      </TriggerBox>
      {isOpen ? (
        <MenuList
          label={label}
          entries={entries}
          role="menu"
          overlay={{ anchor: key, side: "bottom", align, gap: 2, modal: !hold.isHeld, fit: true }}
          size={MENU_SIZE}
          openSubmenu={defaultSubmenu}
          openedAt={hold.openedAt}
          drive={hold.drive}
          testID={`${key}-menu`}
          onPick={(v) => { setIsOpen(false); onAction(v); }}
          onClose={() => setIsOpen(false)}
        />
      ) : undefined}
    </>
  );
};
