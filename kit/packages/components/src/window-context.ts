// What a window frame (windowFrame.tsx) tells what is inside it, and what a desktop that draws
// its windows itself tells the frames inside it: the window's layout, whether a list is in the
// unified layout's rounded card, the canvas's previews of the unified layout's tone, and the bar's
// measures (the toolbar inset, barMetrics).
import type { TrackEvent } from "@rouge-kit/react";
import { createContext, useContext } from "react";

/** `divided`: a line under the bar, the content on the window's own background. `unified`: one
 *  background behind the bar and an app's sidebar, no line, the content on a rounded card
 *  (`WindowContent`). */
export type WindowLayout = "divided" | "unified";

/** Previews only, for the canvas's comparison of the unified layout's tone: the window's
 *  background on `surface-3` instead of the chrome tone, or the card without its hairline. */
export type WindowChromePreview = "surface-3" | "no-card-line";

/** What a desktop that draws its windows itself (the canvas's desktop example; a window
 *  manager's own windows are moved by the window manager) gives the frames inside it: a
 *  material to paint the unified layout's background with (a style: a translucent fill over a
 *  backdrop blur), in place of the chrome tone, and the title bar's pointer press, followed
 *  until release, to move the window by. Nothing by default. */
export interface WindowChrome {
  readonly material?: Record<string, unknown>;
  readonly onBarTrack?: (e: TrackEvent) => void;
}

/** The window's corner radius in points: the `rounded-window` token (design/theme.css,
 *  `--radius-window`), which a frame draws with, told to the platform where it rounds an app's
 *  window itself (`windowRadius`). test/window-radius.test.mjs keeps the two equal. */
export const WINDOW_RADIUS = 18;

/** The toolbar inset: the space above and below a toolbar's controls, between its last control
 *  and the window's end edge, and round the unified layout's card (`me-2 mb-2`, windowContent.tsx). */
export const TOOLBAR_INSET = 8;

/** The unified layout's card radius in points: the `rounded-window-card` token (design/theme.css,
 *  `--radius-window-card`), the window radius less the toolbar inset, never under 8. */
export const WINDOW_CARD_RADIUS = Math.max(8, WINDOW_RADIUS - TOOLBAR_INSET);

/** How far a `corner-continuous` corner runs along each edge, in radii: its curve meets the
 *  straight side 1.25 r from the corner (design/tokens.md, "Continuous corners"). */
export const CONTINUOUS_CORNER_SPAN = 1.25;

/** The bar of a window whose toolbar controls are `controlHeight` tall: its height (above the
 *  divided layout's line), and the window lights' centre from the top and from the start edge. */
export function barMetrics(controlHeight: number) {
  const height = controlHeight + 2 * TOOLBAR_INSET;
  return { height, lightCentre: height / 2 };
}

export const WindowChromeContext = createContext<WindowChrome>({});
export const WindowLayoutContext = createContext<WindowLayout>("divided");
export const WindowChromePreviewContext = createContext<WindowChromePreview | undefined>(undefined);
export const WindowCardContext = createContext(false);

/** The layout of the window this is in (`divided` outside any). An app's sidebar draws its own
 *  background and edge only when divided. */
export function useWindowLayout(): WindowLayout {
  return useContext(WindowLayoutContext);
}

/** Whether this is inside the unified layout's rounded card: a list that may reach the card's
 *  corners keeps its scroll bar clear of them at the ends that meet them (4.5 pt for the card's
 *  10 px corner, docs/scrolling.md, "The corner's clearance"; the table, under its header, at its
 *  bottom only: `scroll-bar-inset-b-[4.5px]`). */
export function useInWindowCard(): boolean {
  return useContext(WindowCardContext);
}
