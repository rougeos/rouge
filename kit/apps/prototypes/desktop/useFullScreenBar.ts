// When the menu bar comes down over an app in full screen and when it goes (T1639, a preview; the
// rules are on the page menu-bar-over-full-screen.md). Everything is in the screen's own points.
import { useEffect, useRef, useState } from "react";
import { addKeyListener, controller } from "@rouge-kit/react";

//
// Types.
//

export type FullScreenApp = "film" | "library" | "game";

/** Where the pointer was last: on the top row, on the bar, or anywhere else. */
type Zone = "top" | "bar" | "app";

export interface FullScreenBarOptions {
  readonly app: FullScreenApp;
  /** How long the pointer rests on the top row before the bar comes, in milliseconds. */
  readonly waitMs: number;
}

//
// Constants.
//

/** The top row: this many points from the screen's top, and anything above it. */
const TOP_ROWS = 2;
const BAR_H = 28;
const SCREEN_W = 1440;
/** How long after the pointer has left the bar it goes. */
const LINGER_MS = 300;

//
// Hook.
//

export const useFullScreenBar = controller(function useFullScreenBar(options: FullScreenBarOptions) {
  const { app, waitMs } = options;
  const [isFullScreen, setIsFullScreen] = useState(true);
  const [isShown, setIsShown] = useState(false);
  const zone = useRef<Zone>("app");
  const shown = useRef(false);
  const isHeld = useRef(false);
  const openMenus = useRef(new Set<string>());
  /** Counts the key's presses since the bar was last away: each opens the first menu. */
  const [openRequest, setOpenRequest] = useState(0);
  /** Counts the times the scene is to have the keyboard back. */
  const [handBack, setHandBack] = useState(0);
  /** The key opened the menus: when the last one closes, the bar goes. */
  const isByKey = useRef(false);
  const coming = useRef<ReturnType<typeof setTimeout>>(undefined);
  const going = useRef<ReturnType<typeof setTimeout>>(undefined);

  const stopComing = () => {
    clearTimeout(coming.current);
    coming.current = undefined;
  };
  const stopGoing = () => {
    clearTimeout(going.current);
    going.current = undefined;
  };
  const show = () => {
    stopComing();
    stopGoing();
    shown.current = true;
    setIsShown(true);
  };
  const hide = () => {
    stopComing();
    stopGoing();
    shown.current = false;
    isByKey.current = false;
    setIsShown(false);
    setOpenRequest(0);
  };
  // A game holds the pointer: a bar that a pointer did not leave goes only at a press in the game.
  const goLater = () => {
    if (shown.current && app !== "game" && openMenus.current.size === 0) {
      stopGoing();
      going.current = setTimeout(hide, LINGER_MS);
    }
  };

  const move = (x: number, y: number) => {
    const next: Zone = x < 0 || x >= SCREEN_W ? "app" : y <= TOP_ROWS ? "top" : y < BAR_H && shown.current ? "bar" : "app";
    const was = zone.current;
    zone.current = next;
    if (next !== "app") {
      stopGoing();
    }
    if (next !== "top") {
      stopComing();
    }
    if (next === "app" && was !== "app") {
      goLater();
    }
    // Only an arrival counts: a drag that ends on the top row brings nothing.
    if (next === "top" && was !== "top" && !shown.current && !isHeld.current && app !== "game") {
      if (waitMs === 0) {
        show();
      } else {
        coming.current = setTimeout(show, waitMs);
      }
    }
  };
  /** A button went down in the app, or came up again. */
  const hold = (isDown: boolean) => {
    isHeld.current = isDown;
    if (isDown) {
      stopComing();
      if (openMenus.current.size === 0) {
        hide();
      }
    }
  };
  const menu = (title: string, isOpen: boolean) => {
    if (isOpen) {
      openMenus.current.add(title);
      stopGoing();
      return;
    }
    openMenus.current.delete(title);
    if (isByKey.current) {
      // Left and Right close one menu as they open the next: ask again once both are told.
      stopGoing();
      going.current = setTimeout(() => {
        if (openMenus.current.size === 0) {
          hide();
          setHandBack((n) => n + 1);
        }
      }, 0);
    } else if (zone.current === "app") {
      goLater();
    }
  };
  const leaveFullScreen = () => {
    hide();
    setIsFullScreen(false);
  };
  const enterFullScreen = () => {
    zone.current = "app";
    setIsFullScreen(true);
  };

  // Another app under the bar starts with the bar away.
  useEffect(() => {
    hide();
    zone.current = "app";
  }, [app]);
  useEffect(() => () => {
    stopComing();
    stopGoing();
  }, []);
  // Control and the comma or the period stand for the key that will lead to the bar (T1790), in every scene.
  useEffect(() => addKeyListener((k) => {
    if ((k.key === "," || k.key === ".") && k.ctrl && !k.repeat) {
      show();
      isByKey.current = true;
      setOpenRequest((n) => n + 1);
    }
  }), []);

  return { isFullScreen, isShown, openRequest, handBack, move, hold, menu, leaveFullScreen, enterFullScreen };
});
