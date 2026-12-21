// A button that opens a menu of actions below it (menuList.tsx has how every menu behaves).
import type { TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useRef, useState, type FC, type ReactNode } from "react";
import { MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey, useHold } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
import { PressableContext } from "./pressable.ts";

//
// Props.
//

/** What a menu bar's title is given: spread on a pressable control. Its names are those of the
 *  pressable control's props (pressable.ts, PressableProps). A menu gives its trigger the same
 *  through PressableContext instead. */
export interface MenuTriggerProps {
  readonly isOpen: boolean;
  readonly popup: "menu";
  readonly testID: string;
  readonly onPress: () => void;
  /** Opens the menu on the press and follows the held pointer into it (useHold). */
  readonly onTrack: (e: TrackEvent) => void;
}

export interface MenuProps {
  /** The popup's accessible name (usually the trigger's). */
  readonly label: string;
  readonly entries: MenuEntry[];
  /** Along the trigger's bottom edge: its start (default), centre or end. */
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
          drive={hold.drive}
          testID={`${key}-menu`}
          onPick={(v) => { setIsOpen(false); onAction(v); }}
          onClose={() => setIsOpen(false)}
        />
      ) : undefined}
    </>
  );
};
