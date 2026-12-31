import { command, defineShortcuts, item, NextPage, PreviousPage, separator, STANDARD_SHORTCUTS, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const ZoomOut = command("view.zoomOut", { title: t`Zoom Out` });
export const ZoomIn = command("view.zoomIn", { title: t`Zoom In` });
export const ActualSize = command("view.actualSize", { title: t`Actual Size` });
export const ZoomToFit = command("view.zoomToFit", { title: t`Zoom to Fit` });

const SHORTCUTS = {
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
  "view.zoomOut": "Mod+-",
  "view.zoomIn": "Mod++",
  "view.actualSize": "Mod+1",
  "view.zoomToFit": "Mod+0",
};
const ALTERNATES = { "view.zoomIn": "Mod+=" };

export const PREVIEW_KEYMAP = defineShortcuts([PreviousPage, NextPage, ZoomOut, ZoomIn, ActualSize, ZoomToFit], SHORTCUTS, ALTERNATES);
// Claim these keys inside the focused document before its host (for example the canvas)
// handles the very same keys for its own zoom.
export const PREVIEW_KEYS = [...Object.values(SHORTCUTS), ...Object.values(ALTERNATES)];
export const PREVIEW_MENUS: readonly MenuBarMenu[] = [
  { title: t`View`, items: [item(ZoomIn), item(ZoomOut), separator, item(ActualSize), item(ZoomToFit)] },
];
