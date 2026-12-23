import { createContext } from "react";

/** Whether the panels over a screen blur what is behind them. A whole screen that zooms in or out
 *  turns it off for the length of its move (T310): it is then drawn once and that drawing is what
 *  moves, which a frosted panel anywhere in it prevents. */
export const Frost = createContext(true);

/** Whether the renderer's own zoom can play a move: a scale from 0.9 to 1.1 and a blur of 1 to 12
 *  points. */
export const isZoomable = (scale: number, blur: number): boolean => scale >= 0.9 && scale <= 1.1 && blur > 0 && blur <= 12;

/** A size in percent, for a style's `enter` and `exit` (`scale-110`, `zoom-94`). */
export const percent = (scale: number): number => Math.round(scale * 100);
