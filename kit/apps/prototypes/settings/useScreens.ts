// The screens that are connected, how large things are on each, and where they stand (T372, T985):
// the Screen page's controller. The real one asks the compositor; here the screens are made up and
// every change is kept in memory. useConnectedScreens.ts says which there are at the start.
//
// How large things are is a step, never a number to type (D208): each screen offers the few sizes it
// can draw, from larger text to more space, and starts on the one that fits its density.
import { createContext, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { Rotation, ScreenInfo } from "./screens.ts";
import { useConnectedScreens } from "./useConnectedScreens.ts";
import { beside, landing, neighbor, settled, sideOf, type Box, type Point, type Side } from "./arrangement.ts";

export interface ScreensController {
  readonly screens: readonly ScreenInfo[];
  readonly mainId: string;
  readonly boxes: readonly Box[];
  /** Where a screen would land if it were let go at a place. */
  readonly landingOf: (id: string, at: Point) => Point;
  readonly move: (id: string, at: Point) => void;
  /** Where a screen stands, as it is said: on a side of a screen that it touches. */
  readonly standsOf: (id: string) => { readonly side: Side; readonly beside: ScreenInfo };
  readonly setSide: (id: string, side: Side) => void;
  readonly setStep: (id: string, step: number) => void;
  readonly setRotation: (id: string, rotation: Rotation) => void;
  readonly setMain: (id: string) => void;
}

/** A screen in points as it stands: turned on its side, its width is its height. */
const boxOf = (s: ScreenInfo): Box => {
  const { w, h } = s.sizes[s.step]!;
  const isTurned = s.rotation % 180 !== 0;
  return { id: s.id, x: s.x, y: s.y, w: isTurned ? h : w, h: isTurned ? w : h };
};

export const useScreens = controller(function useScreens(): ScreensController {
  const connected = useConnectedScreens();
  const [screens, setScreens] = useState(connected);
  const [mainId, setMainId] = useState(connected[0]!.id);

  /** Changes one screen, then stands them all beside each other again. */
  const change = (id: string, to: (s: ScreenInfo) => ScreenInfo, first = mainId) => setScreens((was) => {
    const now = was.map((s) => (s.id === id ? to(s) : s));
    const boxes = settled(now.map(boxOf), first);
    return now.map((s, i) => ({ ...s, x: boxes[i]!.x, y: boxes[i]!.y }));
  });
  const boxes = screens.map(boxOf);
  const boxWith = (id: string) => boxes.find((b) => b.id === id)!;
  const landingOf = (id: string, at: Point) => landing({ ...boxWith(id), ...at }, boxes.filter((b) => b.id !== id));

  const neighborOf = (id: string) => neighbor(boxWith(id), boxes, boxWith(mainId));

  return {
    screens, mainId, boxes, landingOf,
    move: (id, at) => change(id, (s) => ({ ...s, ...landingOf(id, at) })),
    standsOf: (id) => {
      const other = neighborOf(id);
      return { side: sideOf(boxWith(id), other), beside: screens.find((s) => s.id === other.id)! };
    },
    setSide: (id, side) => {
      const { x, y } = beside(boxWith(id), neighborOf(id), side);
      change(id, (s) => ({ ...s, ...landingOf(id, { x, y }) }));
    },
    setStep: (id, step) => change(id, (s) => ({ ...s, step })),
    setRotation: (id, rotation) => change(id, (s) => ({ ...s, rotation })),
    setMain: (id) => {
      setMainId(id);
      change(id, (s) => s, id);
    },
  };
});

/** The window's screens, for what is drawn inside it: the tabs and the page show one state. */
export const ScreensContext = createContext<ScreensController | undefined>(undefined);
