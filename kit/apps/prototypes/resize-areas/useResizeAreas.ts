// The resize areas entry's window manager (T448; kit/docs/app-structure.md): what the compositor
// holds and the entry stands in for, the values in force (as `set_grips` sets them), whether the
// areas are tinted, and the windows' places and order; and the changes to each. The components
// keep the pointer: where it is, what a press started, the drag.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { DEFAULT_GRIPS, type Grips, type Rect } from "./grips.ts";
import { START_ORDER, START_PLACES, type WindowId } from "./windows.ts";

export interface ResizeAreasController {
  readonly grips: Grips;
  /** The corners' areas have their square tips, as the compositor's have (cornerTips.ts). */
  readonly hasTips: boolean;
  readonly isShown: boolean;
  readonly places: Readonly<Record<WindowId, Rect>>;
  /** Back to front: the last is in front. */
  readonly order: readonly WindowId[];
  readonly setGrips: (grips: Grips) => void;
  readonly setHasTips: (hasTips: boolean) => void;
  /** The values, and the tips, back to what the compositor does. */
  readonly reset: () => void;
  readonly setIsShown: (isShown: boolean) => void;
  readonly place: (id: WindowId, rect: Rect) => void;
  /** Brings a window to the front, as a press on it does. */
  readonly raise: (id: WindowId) => void;
}

export const useResizeAreas = controller(function useResizeAreas(): ResizeAreasController {
  const [grips, setGrips] = useState<Grips>(DEFAULT_GRIPS);
  const [hasTips, setHasTips] = useState(true);
  const [isShown, setIsShown] = useState(false);
  const [places, setPlaces] = useState<Readonly<Record<WindowId, Rect>>>(START_PLACES);
  const [order, setOrder] = useState<readonly WindowId[]>(START_ORDER);
  const reset = () => {
    setGrips(DEFAULT_GRIPS);
    setHasTips(true);
  };
  const place = (id: WindowId, rect: Rect) => setPlaces((p) => ({ ...p, [id]: rect }));
  const raise = (id: WindowId) => setOrder((o) => (o[o.length - 1] === id ? o : [...o.filter((w) => w !== id), id]));
  return { grips, hasTips, isShown, places, order, setGrips, setHasTips, reset, setIsShown, place, raise };
});
