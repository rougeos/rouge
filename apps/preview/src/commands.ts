import {
  ActualSize, CloseWindow, defineShortcuts, item, NextPage, PreviousPage, Quit, role, separator, SHARED_ALTERNATES, SHARED_SHORTCUTS,
  STANDARD_SHORTCUTS, ZoomIn, ZoomOut, ZoomToFit, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

const SHORTCUTS = {
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
  "view.zoomOut": SHARED_SHORTCUTS["view.zoomOut"],
  "view.zoomIn": SHARED_SHORTCUTS["view.zoomIn"],
  "view.actualSize": SHARED_SHORTCUTS["view.actualSize"],
  "view.zoomToFit": "Mod+9",
};
const ALTERNATES = { "view.zoomIn": SHARED_ALTERNATES["view.zoomIn"] };

export const PREVIEW_KEYMAP = defineShortcuts([PreviousPage, NextPage, ZoomOut, ZoomIn, ActualSize, ZoomToFit], SHORTCUTS, ALTERNATES);
// Claim these keys inside the focused document before its host (for example the canvas)
// handles the very same keys for its own zoom.
export const PREVIEW_KEYS = [...Object.values(SHORTCUTS), ...Object.values(ALTERNATES)];
export const PREVIEW_MENUS: readonly MenuBarMenu[] = [
  { title: t`View`, items: [item(ZoomIn), item(ZoomOut), separator, item(ActualSize), item(ZoomToFit)] },
];

// An app window also closes and quits; a viewer drawn inside another window leaves
// both to its host. The desktop's menu bar shows these menus (T2981), and has its own Quit.
export const PREVIEW_WINDOW_KEYMAP = defineShortcuts([PreviousPage, NextPage, ZoomOut, ZoomIn, ActualSize, ZoomToFit, CloseWindow, Quit], {
  ...SHORTCUTS,
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, ALTERNATES);
export const PREVIEW_WINDOW_MENUS: readonly MenuBarMenu[] = [
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
  ...PREVIEW_MENUS,
  { title: t({ context: "menu title" })`Go`, items: [item(PreviousPage), item(NextPage)] },
];
