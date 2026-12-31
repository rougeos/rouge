// Menus side by side that one key walks along (T1790): the desktop's menu bar, where the system menu, the
// status items' menus and the clock each open from a control of their own.
//
// While one of them is open, Left and Right close it and open the next, where the open menu does not use
// them itself (menu-row.ts). A Menu or a MenuBar inside takes its place by itself; what opens something else
// takes one with useMenuRowStop. It draws nothing and changes nothing of a menu outside of it.
//
// A menu the keys come to has its first row chosen. One whose first row is a slider has none: Left and
// Right would move the slider, and the walk would end there. Down chooses the slider, and from then on
// they move it.
import { native } from "@rouge-kit/react";
import { useState, type FC, type ReactNode } from "react";
import { MenuRowContext, menuRowWalk } from "./menu-row.ts";

//
// Props.
//

export interface MenuRowProps {
  /** The controls the menus open from, and whatever stands between them. */
  readonly children: ReactNode;
}

//
// Component.
//

export const MenuRow: FC<MenuRowProps> = props => {
  const { children } = props;
  const [walk] = useState(() => menuRowWalk(native.rect));

  return <MenuRowContext.Provider value={walk}>{children}</MenuRowContext.Provider>;
};
