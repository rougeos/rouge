// The screens that are connected, how large things are on each, and where they stand (T372, T985):
// the Screen page's controller. The real one asks the compositor; here the screens are made up and
// every change is kept in memory. `useConnectedScreens` says which there are at the start, for the
// canvas entries that fake one, two or three.
//
// How large things are is a step, never a number to type (D208): each screen offers the few sizes it
// can draw, from larger text to more space, and starts on the one that fits its density.
import { createContext, useState } from "react";
import { controller } from "@rouge-kit/react";
import { beside, landing, neighbor, settled, sideOf, type Box, type Point, type Side } from "./arrangement.ts";

export type Rotation = 0 | 90 | 180 | 270;

export interface ScreenInfo {
  readonly id: string;
  readonly name: string;
  readonly kind: "laptop" | "monitor";
  /** The screen in points at each size it offers, from larger text to more space. */
  readonly sizes: readonly { readonly w: number; readonly h: number }[];
  readonly defaultStep: number;
  readonly step: number;
  readonly rotation: Rotation;
  readonly x: number;
  readonly y: number;
}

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

const BUILT_IN: ScreenInfo = {
  id: "built-in", name: "Built-in Screen", kind: "laptop", defaultStep: 2, step: 2, rotation: 0, x: 0, y: 0,
  sizes: [{ w: 1210, h: 786 }, { w: 1344, h: 873 }, { w: 1512, h: 982 }, { w: 1728, h: 1122 }, { w: 2016, h: 1309 }],
};
const DESK: ScreenInfo = {
  id: "desk", name: "27-inch Monitor", kind: "monitor", defaultStep: 2, step: 2, rotation: 0, x: 1512, y: -229,
  sizes: [{ w: 1920, h: 1080 }, { w: 2194, h: 1234 }, { w: 2560, h: 1440 }, { w: 3072, h: 1728 }, { w: 3840, h: 2160 }],
};
const SIDE: ScreenInfo = {
  id: "side", name: "24-inch Monitor", kind: "monitor", defaultStep: 2, step: 2, rotation: 90, x: 4072, y: -469,
  sizes: [{ w: 1280, h: 800 }, { w: 1536, h: 960 }, { w: 1920, h: 1200 }],
};

export const ONE_SCREEN: readonly ScreenInfo[] = [BUILT_IN];
export const TWO_SCREENS: readonly ScreenInfo[] = [BUILT_IN, DESK];
export const THREE_SCREENS: readonly ScreenInfo[] = [BUILT_IN, DESK, SIDE];

/** A screen in points as it stands: turned on its side, its width is its height. */
const boxOf = (s: ScreenInfo): Box => {
  const { w, h } = s.sizes[s.step]!;
  const isTurned = s.rotation % 180 !== 0;
  return { id: s.id, x: s.x, y: s.y, w: isTurned ? h : w, h: isTurned ? w : h };
};

export const useConnectedScreens = controller(function useConnectedScreens(): readonly ScreenInfo[] {
  return ONE_SCREEN;
});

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
