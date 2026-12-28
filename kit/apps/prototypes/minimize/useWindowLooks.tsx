// The pictures of this page's windows (T1941): made once, one after another, and again only for a window
// whose size has changed, which keeps its old ones until the new ones are there.
import { useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { StageContext } from "@rouge-kit/canvas";
import { controller } from "@rouge-kit/react";
import type { DockWindow } from "../dock/useDockDesktop.ts";
import type { Wallpaper } from "../materials/wallpaper-tint.ts";
import type { Rect } from "./way.ts";
import { makeGround, makeWindowLook, release, type Ground, type WindowLook } from "./window-looks.tsx";

//
// Types.
//

export interface WindowLooks {
  /** The size it was made at: `size` in one string. */
  readonly key: string;
  readonly active: WindowLook;
  readonly inactive: WindowLook;
}

interface WindowLooksAsk {
  readonly wallpaper: Wallpaper;
  readonly windows: readonly DockWindow[];
  readonly placeOf: (window: DockWindow) => Rect;
  readonly draw: (window: DockWindow, place: Rect, isActive: boolean) => ReactNode;
}

interface WindowLooksState {
  readonly ground: Ground | undefined;
  readonly looks: Readonly<Record<string, WindowLooks>>;
}

//
// Hook.
//

export const useWindowLooks = controller(function useWindowLooks(ask: WindowLooksAsk): WindowLooksState {
  const { wallpaper, windows, placeOf, draw } = ask;
  const stage = useContext(StageContext);
  const [state, setState] = useState<WindowLooksState>({ ground: undefined, looks: {} });
  const { ground, looks } = state;
  const isOpen = useRef(true);
  const held = useRef(state);
  held.current = state;

  useEffect(() => {
    isOpen.current = true;
    void makeGround(wallpaper).then(made => {
      if (isOpen.current) {
        setState(s => ({ ...s, ground: made }));
      }
    });
    return () => {
      isOpen.current = false;
      Object.values(held.current.looks).forEach(({ active, inactive }) => { release(active); release(inactive); });
    };
  }, []);

  const keyOf = (w: DockWindow) => `${placeOf(w).w}x${placeOf(w).h}`;
  const next = ground && windows.find(w => looks[w.id]?.key !== keyOf(w));
  const nextKey = next && `${next.id} ${keyOf(next)}`;
  useEffect(() => {
    if (!ground || !next) {
      return;
    }
    let isWanted = true;
    const place = placeOf(next), key = keyOf(next);
    // Off screen nothing around a tree is there: the page's made-up data goes with it.
    const make = (isActive: boolean) => makeWindowLook(<StageContext.Provider value={stage}>{draw(next, place, isActive)}</StageContext.Provider>, place, ground);
    void (async () => {
      const active = await make(true), inactive = await make(false);
      if (!isWanted) {
        release(active);
        release(inactive);
        return;
      }
      const before = held.current.looks[next.id];
      setState(s => ({ ...s, looks: { ...s.looks, [next.id]: { key, active, inactive } } }));
      if (before) {
        release(before.active);
        release(before.inactive);
      }
    })();
    return () => { isWanted = false; };
  }, [nextKey, ground == null]);

  return state;
});
