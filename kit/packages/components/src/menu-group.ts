// Menus that follow the pointer among themselves (menuGroup.tsx), as the titles of one MenuBar do: while one
// is open, the pointer on another's opens that one in its place, also with the button held since the press.
//
// A member is one thing that opens a menu, a Menu or a title of a MenuBar. The open menu lays a live area over
// every member (menuLiveTitles.tsx), since it is modal and what is under it takes no input. One pointer held
// since a press drives whichever menu of the group is open, so the handle to the menu is the group's.
import { native, type HostNode } from "@rouge-kit/react";
import { createContext, useState } from "react";
import { isInside, type MenuDrive, type Pt } from "./menu-hold.ts";

//
// Types.
//

export interface MenuGroupMember {
  /** What it is known by. The element it takes in the row has the test id `${key}-at`. */
  readonly key: string;
  /** The component it is of: between two of one component, that one alone changes. */
  readonly owner: object;
  /** That element, with `measure`. */
  readonly node: () => HostNode | null;
  /** The pointer came to it: its menu opens with nothing chosen. */
  readonly open: () => void;
  readonly close: () => void;
}

export interface MenuGroupWalk {
  /** Returns the way to take it out again. */
  readonly add: (member: MenuGroupMember) => () => void;
  /** The members, with the size each had at the last `measure`. */
  readonly measured: () => readonly { readonly key: string; readonly width: number; readonly height: number }[];
  /** Reads the members' sizes, before a menu opens, so that the live areas are right in its first frame. */
  readonly measure: () => void;
  /** Closes the menu that is open and opens this one's. */
  readonly switchTo: (key: string) => void;
  readonly closeAll: () => void;
  readonly isOnMember: (p: Pt) => boolean;
  /** A held pointer at `p`: on another member than the open one, that one's menu opens. */
  readonly follow: (p: Pt) => void;
  /** The member whose menu a held pointer opened last. */
  readonly shown: { current: string | undefined };
  readonly drive: { current: MenuDrive | null };
}

export interface MenuGroupState {
  readonly walk: MenuGroupWalk;
  /** A press on a member is held: no menu of the group is modal meanwhile. */
  readonly isHeld: boolean;
  readonly setIsHeld: (isHeld: boolean) => void;
}

//
// The group.
//

function menuGroupWalk(): MenuGroupWalk {
  const members = new Map<string, MenuGroupMember>();
  const sizes = new Map<string, readonly [number, number]>();
  const rectOf = (member: MenuGroupMember) => {
    const node = member.node();
    return node ? native.rect(node) : null;
  };
  const at = (p: Pt) => [...members.values()].find(member => isInside(rectOf(member), p))?.key;
  const shown: MenuGroupWalk["shown"] = { current: undefined };
  const switchTo = (key: string) => {
    const next = members.get(key);
    if (next) {
      [...members.values()].filter(member => member.owner !== next.owner).forEach(member => member.close());
      shown.current = key;
      next.open();
    }
  };

  return {
    add: member => {
      members.set(member.key, member);
      return () => {
        if (members.get(member.key) === member) {
          members.delete(member.key);
        }
      };
    },
    measured: () => [...members.keys()].flatMap(key => {
      const size = sizes.get(key);
      return size ? [{ key, width: size[0], height: size[1] }] : [];
    }),
    measure: () => {
      sizes.clear();
      [...members.values()].forEach(member => {
        const rect = rectOf(member);
        if (rect && rect[2] > 0) {
          sizes.set(member.key, [rect[2], rect[3]]);
        }
      });
    },
    switchTo,
    closeAll: () => [...members.values()].forEach(member => member.close()),
    isOnMember: p => at(p) !== undefined,
    follow: p => {
      const key = at(p);
      if (key !== undefined && key !== shown.current) {
        switchTo(key);
      }
    },
    shown,
    drive: { current: null },
  };
}

export const MenuGroupContext = createContext<MenuGroupState | undefined>(undefined);

/** A group of one's own: MenuGroup's, and a MenuBar's that stands in none. */
export function useNewMenuGroup(): MenuGroupState {
  const [walk] = useState(menuGroupWalk);
  const [isHeld, setIsHeld] = useState(false);
  return { walk, isHeld, setIsHeld };
}
