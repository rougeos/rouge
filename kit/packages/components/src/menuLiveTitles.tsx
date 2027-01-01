// What the open menu of a group lays over the group's titles (menu-group.ts): the menu is modal, so the titles
// under it take no input, and these areas, in the menu's own overlay, hear the pointer and the press for them.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import type { MenuGroupWalk } from "./menu-group.ts";

//
// Props.
//

interface MenuLiveTitlesProps {
  readonly group: MenuGroupWalk;
  /** The member whose menu is open. */
  readonly openKey: string;
  /** A press on the open menu's own title. */
  readonly onClose: () => void;
}

//
// Style.
//

const LiveTitle = tiwi.view`
  flex
`;

//
// Component.
//

export const MenuLiveTitles: FC<MenuLiveTitlesProps> = props => {
  const { group, openKey, onClose } = props;

  return group.measured().map(({ key, width, height }) => (
    <LiveTitle
      key={key}
      overlay={{ anchor: `${key}-at`, side: "bottom", align: "start", gap: -height, margin: 0, restore: false }}
      style={{ w: width, h: height }}
      role="none"
      focusable={false}
      onHoverChange={(isOver: boolean) => {
        if (isOver && key !== openKey) {
          group.switchTo(key);
        }
      }}
      onPress={() => (key === openKey ? onClose() : group.switchTo(key))}
      testID={`${key}-live`}
    />
  ));
};
