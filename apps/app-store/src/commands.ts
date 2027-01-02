import {
  Back, CloseWindow, Copy, Cut, defineShortcuts, Find, item, Paste, Quit, Redo, Reload, role, SelectAll, separator,
  SHARED_SHORTCUTS, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, ToggleSidebar, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const STORE_KEYMAP = defineShortcuts([
  Find, Reload, ToggleSidebar, Back, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit,
], {
  "edit.find": SHARED_SHORTCUTS["edit.find"],
  "view.reload": SHARED_SHORTCUTS["view.reload"],
  "view.toggleSidebar": SHARED_SHORTCUTS["view.toggleSidebar"],
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "go.back": STANDARD_ALTERNATES["go.back"],
  "edit.redo": STANDARD_ALTERNATES["edit.redo"],
});

export const STORE_MENUS: readonly MenuBarMenu[] = [
  { title: t`Software`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [
      role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator,
      item(Find),
    ],
  },
  { title: t({ context: "menu title" })`View`, items: [item(Reload), item(ToggleSidebar)] },
  { title: t({ context: "menu title" })`Go`, items: [item(Back)] },
];
