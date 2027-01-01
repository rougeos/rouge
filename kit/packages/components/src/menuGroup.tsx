// Menus that follow the pointer among themselves (T3007): the left end of the desktop's menu bar, where the
// system menu is a Menu and the app's menus are a MenuBar.
//
// While one of them is open, by a press or by the keys, the pointer on another's trigger or title opens that
// one at once, as between the titles of one MenuBar, and a press held on one goes to the others too. Nothing
// outside the group takes part: its menus are opened by a press. A Menu or a MenuBar inside takes its place by
// itself. It draws nothing. Apart from MenuRow (menuRow.tsx), which says where the arrow keys go.
import type { FC, ReactNode } from "react";
import { MenuGroupContext, useNewMenuGroup } from "./menu-group.ts";

//
// Props.
//

export interface MenuGroupProps {
  /** The controls the menus open from, and whatever stands between them. */
  readonly children: ReactNode;
}

//
// Component.
//

export const MenuGroup: FC<MenuGroupProps> = props => {
  const { children } = props;
  const group = useNewMenuGroup();

  return <MenuGroupContext.Provider value={group}>{children}</MenuGroupContext.Provider>;
};
