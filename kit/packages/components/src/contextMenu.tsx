// A menu that opens at the pointer on a secondary press (menuList.tsx has how every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useState, type FC, type ReactNode } from "react";
import { MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";

//
// Props.
//

export interface ContextMenuProps {
  readonly label: string;
  readonly entries: MenuEntry[];
  /** Previews only: open at this point in the window. */
  readonly defaultAt?: [number, number];
  /** Previews only: with this item's submenu showing. */
  readonly defaultSubmenu?: string;
  readonly testID?: string;
  readonly children: ReactNode;
  readonly onAction: (value: string) => void;
}

//
// Style.
//

const Area = tiwi.view`
  flex
  flex-col
`;

//
// Component.
//

/** A menu that opens at the pointer on a secondary press (right-click, Control-click) over its children. */
export const ContextMenu: FC<ContextMenuProps> = props => {
  const { label, entries, defaultAt, defaultSubmenu, testID, children, onAction } = props;
  const [at, setAt] = useState<[number, number] | undefined>(defaultAt);
  const key = useAnchorKey(testID && `${testID}-menu`);
  return (
    <Area onContextMenu={(p: { x: number; y: number }) => setAt([p.x, p.y])} testID={testID}>
      {children}
      {at ? (
        <MenuList
          // A new opening is a new menu (its rows light only after the pointer moves over it).
          key={at.join(",")}
          label={label}
          entries={entries}
          role="menu"
          overlay={{ at, side: "end", align: "start", gap: 0, modal: true, restore: false }}
          size={MENU_SIZE}
          openSubmenu={defaultSubmenu}
          testID={key}
          onPick={(v) => { setAt(undefined); onAction(v); }}
          onClose={() => setAt(undefined)}
        />
      ) : undefined}
    </Area>
  );
};
