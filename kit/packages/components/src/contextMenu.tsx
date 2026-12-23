// A menu that opens at the pointer on a secondary press (menuList.tsx has how every menu behaves).
import { tiwi } from "@rouge-kit/style";
import { useState, type FC, type ReactNode } from "react";
import { LeftBehind } from "./leftBehind.tsx";
import { MENU_SIZE, type MenuEntry } from "./menu-entry.ts";
import { useAnchorKey } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface ContextMenuProps {
  readonly label: Text;
  readonly entries: MenuEntry[];
  /** Previews only: open at this point in the window. */
  readonly defaultAt?: [number, number];
  /** Previews only: with this item's submenu showing. */
  readonly defaultSubmenu?: string;
  /** The area grows to fill its column, as a list's pane does (a context menu over a table). */
  readonly shouldFill?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
  readonly onAction: (value: string) => void;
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
  const { label, entries, defaultAt, defaultSubmenu, shouldFill, testID, children, onAction } = props;
  const [at, setAt] = useState<[number, number] | undefined>(defaultAt);
  const key = useAnchorKey(testID && `${testID}-menu`);
  return (
    <Region $fill={shouldFill} onContextMenu={(p: { x: number; y: number }) => setAt([p.x, p.y])} testID={testID}>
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
      <LeftBehind isOpen={!!at} />
    </Region>
  );
};
