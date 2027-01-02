// Cosmos's keys and menus (T3165). A page that has the keyboard takes every key but Quit's
// (kit/docs/web-view.md), so the others reach the window only from the rest of it; the menus work
// from anywhere.
import {
  Back, CloseWindow, command, defineShortcuts, Forward, item, Quit, Reload, role, SHARED_SHORTCUTS,
  STANDARD_SHORTCUTS, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const OpenLocation = command("file.openLocation", { title: t`Open Location…` });
export const Stop = command("view.stop", { title: t`Stop` });

export const COSMOS_KEYMAP = defineShortcuts([OpenLocation, CloseWindow, Back, Forward, Reload, Stop, Quit], {
  "file.openLocation": "Mod+L",
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
  "view.reload": SHARED_SHORTCUTS["view.reload"],
  "view.stop": "Mod+.",
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
});

export const COSMOS_MENUS: readonly MenuBarMenu[] = [
  { title: t`Cosmos`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [item(OpenLocation), role("close")] },
  { title: t({ context: "menu title" })`View`, items: [item(Reload, { title: t`Reload Page` }), item(Stop)] },
  { title: t({ context: "menu title" })`History`, items: [item(Back), item(Forward)] },
];
