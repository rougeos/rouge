// The bar's keys (T2219), and those of a question for an administrator, whose buttons are its bar (T2380). The
// compositor has the keyboard and says which key was pressed once Tab has gone from the field to the bar: Tab
// and the arrows go from stop to stop, Return presses one, and past the last the keys are the field's again. A
// menu that is open has them all.
import { useLayoutEffect, useRef, useState } from "react";
import type { LockBarKeys } from "@rouge-kit/lock-look";
import { controller } from "@rouge-kit/react";
import { leaveBar, sayMenu, watchKeys, type LockKey } from "./lockLine.ts";

//
// Types.
//

/** An item that the keys come to, by its `testID`; one with no `onPress` opens its menu. */
export interface BarStop {
  readonly id: string;
  readonly onPress?: () => void;
}

export interface BarKeysController {
  readonly keys: LockBarKeys;
  /** The item whose menu is open. */
  readonly menu: string | undefined;
  /** The value of the entry that is marked in it. */
  readonly highlight: string | undefined;
}

//
// Constants.
//

const MENU_KEYS = { up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight", tab: "Tab", backtab: "Tab", return: "Enter" } as const satisfies Partial<Record<LockKey, string>>;

//
// Controller.
//

/** `stops`: in the order Tab takes them. `isAsking`: a question on the screen has the keys. `room`: the `testID` of
 *  the element that has all of them in it. */
export const useBarKeys = controller(function useBarKeys(stops: readonly BarStop[], isAsking: boolean, room: string): BarKeysController {
  const [stop, setStop] = useState<string>();
  const [request, setRequest] = useState<LockBarKeys["request"]>();
  const [menu, setMenu] = useState<string>();
  const [highlight, setHighlight] = useState<string>();
  const menuKeys: LockBarKeys["menuKeys"] = useRef(null);
  // The menu that is open. Return closes it by itself, with something chosen or not, and once it has blinked.
  const open = useRef<{ readonly id: string; hadReturn: boolean }>(undefined);
  const latest = useRef({ stops, stop, isAsking });
  latest.current = { stops, stop, isAsking };

  // In place as the bar is drawn.
  useLayoutEffect(() => {
    const goTo = (id: string | undefined) => {
      latest.current.stop = id;
      setStop(id);
    };
    const toggle = (id: string) => setRequest(was => ({ stop: id, number: (was?.number ?? 0) + 1 }));
    return watchKeys(key => {
      const { stops: all, stop: at, isAsking: isElsewhere } = latest.current;
      const menu = open.current;
      if (key === "barClosed") {
        return goTo(undefined);
      }
      if (key === "menuClosed") {
        if (menu && !menu.hadReturn) {
          toggle(menu.id);
        }
        return;
      }
      if (isElsewhere) {
        return;
      }
      if (menu) {
        menu.hadReturn ||= key === "return";
        menuKeys.current?.({ key: MENU_KEYS[key] });
        return;
      }
      const is = all.findIndex(s => s.id === at);
      if (key === "return") {
        const pressed = all[is];
        if (pressed?.onPress) {
          pressed.onPress();
        } else if (pressed) {
          toggle(pressed.id);
        }
        return;
      }
      if (key === "up" || key === "down") {
        return;
      }
      const isBack = key === "backtab" || key === "left";
      const next = is >= 0 ? all[is + (isBack ? -1 : 1)] : isBack ? all.at(-1) : all[0];
      goTo(next?.id);
      if (next === undefined) {
        leaveBar();
      }
    });
  }, []);

  const onOpenChange = (id: string, isOpen: boolean) => {
    open.current = isOpen ? { id, hadReturn: false } : undefined;
    setMenu(isOpen ? id : undefined);
    sayMenu(isOpen);
    // (The one that opens has marked its entry before this is told.)
    if (!isOpen) {
      setHighlight(undefined);
    }
  };

  // An item that goes takes its open menu with it, which says so itself, and the keys that were on it are the
  // field's again.
  const isStopGone = stop !== undefined && !stops.some(s => s.id === stop);
  useLayoutEffect(() => {
    if (isStopGone) {
      setStop(undefined);
      leaveBar();
    }
  }, [isStopGone]);

  return { keys: { stop, request, menuKeys, room, onOpenChange, onHighlight: setHighlight }, menu, highlight };
});
