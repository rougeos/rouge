// What a window frame (windowFrame.tsx) tells what is inside it, and what a desktop that draws
// its windows itself tells the frames inside it: the window's layout, whether a list is in the
// unified layout's rounded card, whether the window is the app's own, the canvas's previews of the
// unified layout's tone, and the bar's measures (the toolbar inset, barMetrics).
import type { HostNode } from "@rouge-kit/react";
import { createContext, useContext, type ReactNode, type RefObject } from "react";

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
 *  backdrop blur), in place of the chrome tone, and a ref that the frame fills with its title
 *  bar, the handle to drag the window by (`Draggable`). For an app that draws its own frame and
 *  takes no such props, also whether its window is the front one and what its close and minimize
 *  controls do; what the frame itself is given wins. Nothing by default. */
export interface WindowChrome {
  readonly material?: Record<string, unknown>;
  readonly barRef?: RefObject<HostNode | null>;
  readonly isActive?: boolean;
  readonly onClose?: () => void;
  readonly onMinimize?: () => void;
}

/** The window's corner radius in points: the `rounded-window` token (design/theme.css,
 *  `--radius-window`), which a frame draws with, told to the platform where it rounds an app's
 *  window itself (`windowRadius`). test/window-radius.test.mjs keeps the two equal. */
export const WINDOW_RADIUS = 18;

/** The toolbar inset: the space above and below a toolbar's controls, between its last control
 *  and the window's end edge, and round the unified layout's card (`me-2 mb-2`, windowContent.tsx). */
export const TOOLBAR_INSET = 8;

/** A bar with a title and no toolbar, by its size: its height, in points. `short` is the desktop's
 *  own, over the window of an app that has no frame of ours (owner, 2026-12-28, T828: "Go for 32."). */
export const TITLE_BAR_HEIGHT = { regular: 38, short: 32 } as const;
export type TitleBarSize = keyof typeof TITLE_BAR_HEIGHT;

/** The window's three lights, in points: how wide one is, from one's start to the next one's, and
 *  what is free between the last one and the title. The first is as far from the bar's start as
 *  from its top. The desktop's compositor places its buttons by the same numbers
 *  (desktop/compositor/src/decorations.rs; test/window-outline.test.mjs keeps them equal). */
export const WINDOW_LIGHT = 12;
export const WINDOW_LIGHT_STEP = 20;
export const TITLE_GAP = 12;

/** What the lights take more of the bar than its other end keeps free (WindowTitleRow's
 *  `balance`). */
export const TITLE_BALANCE = 2 * WINDOW_LIGHT_STEP + WINDOW_LIGHT + TITLE_GAP;

/** The bar of a window whose toolbar controls are `controlHeight` tall: its height (above the
 *  divided layout's line), and the window lights' centre from the top and from the start edge. */
export function barMetrics(controlHeight: number) {
  const height = controlHeight + 2 * TOOLBAR_INSET;
  return { height, lightCentre: height / 2 };
}

/** What a frame with a header (WindowFrame's `header`) hands it to lay out: the window's controls,
 *  or their room in an app's own window, and the end of the bar they stand at. */
export interface WindowControlsSlot {
  readonly at: "start" | "end";
  readonly element: ReactNode;
}

export const WindowControlsContext = createContext<WindowControlsSlot | undefined>(undefined);
export const WindowChromeContext = createContext<WindowChrome>({});
export const WindowLayoutContext = createContext<WindowLayout>("divided");
export const WindowChromePreviewContext = createContext<WindowChromePreview | undefined>(undefined);
export const WindowCardContext = createContext(false);
/** No pane is shown before the content, so the unified layout's card is inset at its start too: a
 *  split view says it (splitView.tsx), or the app (`WindowContent`'s `isAlone`). */
export const WindowAloneContext = createContext(false);
/** In a split view's sidebar: the pane keeps its last 10 pt free for its divider (splitView.tsx), so
 *  a list that is the sidebar leaves out its own space there, and only its scroller goes on over it,
 *  for its bar. */
export const PaneMarginContext = createContext(false);
/** Whether the frame around is the app's own window (`isAppWindow`), not a drawn one. */
export const AppWindowContext = createContext(false);

/** The layout of the window this is in (`divided` outside any). An app's sidebar draws its own
 *  background and edge only when divided. */
export function useWindowLayout(): WindowLayout {
  return useContext(WindowLayoutContext);
}

/** Whether this is inside the unified layout's rounded card. A list there needs nothing for the
 *  card's corners: its scroll bar finds them (docs/scrolling.md, "Corners of a frame"). */
export function useInWindowCard(): boolean {
  return useContext(WindowCardContext);
}
