import type { FC } from "react";
import {
  CloseWindow, CommandWindow, Copy, defineShortcuts, item, Paste, Quit, role, SelectAll,
  separator, submenu, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import {
  ClearHistory, Close, EDIT_ITEMS, EDIT_TITLE, NewSession, NewTab, Refresh, SelectPaneAbove, SelectPaneBelow,
  SelectPaneLeft, SelectPaneRight, SHOW_TABS, ShowNextTab, ShowPreviousTab, SplitBelow, SplitRight,
} from "./commands.ts";
import type { Layout } from "./layout.ts";
import type { Service } from "./useSessions.ts";
import type { WindowState } from "./windowState.ts";
import { Workspace } from "./workspace.tsx";

//
// Constants.
//

// TerminalView handles Control-C (copy or interrupt) and Control-V itself. Keep plain
// Control-A, W, Q, T and N available to the foreground program as well.
// Copy and Paste name the keys the view takes (kit/crates/core/src/terminal/keys.rs), which the
// window then does not hear: these entries act only where the keyboard is not in a shell.
// With Control, splitting and the tabs' digits have no key: the keys would be the program's.
// Command-W closes one step at a time (T3156), once a press. Where the shortcuts are with Control,
// its only free key with W stays Close Window's.
// Command with an arrow goes from pane to pane and on to the tab beside, with Shift from tab to tab
// (T3158). With Control, the arrows are all the program's.
const KEYMAP = defineShortcuts([
  Close, CloseWindow, Quit, Copy, Paste, SelectAll, ClearHistory, NewTab, NewSession, Refresh, ShowPreviousTab, ShowNextTab,
  SelectPaneAbove, SelectPaneBelow, SelectPaneLeft, SelectPaneRight, SplitRight, SplitBelow, ...SHOW_TABS,
], {
  "file.close": { default: "none", mac: { key: "W", modifiers: ["mod"], doesRepeat: false } },
  "window.close": "Mod+Shift+W",
  "app.quit": { default: "Mod+Shift+Q", mac: "Mod+Q" },
  "file.newTab": { default: "Mod+Shift+T", mac: "Mod+T" },
  "file.newSession": { default: "Mod+Shift+N", mac: "Mod+N" },
  "file.refresh": "none",
  "edit.copy": { default: { key: "C", modifiers: ["mod", "shift"], doesRepeat: false }, mac: { key: "C", modifiers: ["mod"], doesRepeat: false } },
  "edit.paste": { default: { key: "V", modifiers: ["mod", "shift"], doesRepeat: false }, mac: { key: "V", modifiers: ["mod"], doesRepeat: false } },
  "file.splitRight": { default: "none", mac: { key: "D", modifiers: ["mod"], doesRepeat: false } },
  "file.splitBelow": { default: "none", mac: { key: "D", modifiers: ["mod", "shift"], doesRepeat: false } },
  "window.showTab1": { default: "none", mac: "Mod+1" },
  "window.showTab2": { default: "none", mac: "Mod+2" },
  "window.showTab3": { default: "none", mac: "Mod+3" },
  "window.showTab4": { default: "none", mac: "Mod+4" },
  "window.showTab5": { default: "none", mac: "Mod+5" },
  "window.showTab6": { default: "none", mac: "Mod+6" },
  "window.showTab7": { default: "none", mac: "Mod+7" },
  "window.showTab8": { default: "none", mac: "Mod+8" },
  "window.showTab9": { default: "none", mac: "Mod+9" },
  "edit.selectAll": { default: "none", mac: "Mod+A" },
  "edit.clearHistory": "none",
  "window.showPreviousTab": { default: "none", mac: "Mod+Shift+Left" },
  "window.showNextTab": { default: "none", mac: "Mod+Shift+Right" },
  "view.selectPaneAbove": { default: "none", mac: "Mod+Up" },
  "view.selectPaneBelow": { default: "none", mac: "Mod+Down" },
  "view.selectPaneLeft": { default: "none", mac: "Mod+Left" },
  "view.selectPaneRight": { default: "none", mac: "Mod+Right" },
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Terminal`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [item(NewSession), item(NewTab), item(SplitRight), item(SplitBelow), item(Refresh), separator, item(Close), role("close")] },
  { title: EDIT_TITLE, items: EDIT_ITEMS },
  {
    title: t({ context: "menu title" })`Window`,
    items: [
      submenu(t`Select Pane`, [item(SelectPaneAbove), item(SelectPaneBelow), item(SelectPaneLeft), item(SelectPaneRight)]),
      separator, item(ShowPreviousTab), item(ShowNextTab),
      separator, ...SHOW_TABS.map(command => item(command)),
    ],
  },
];

//
// Props.
//

interface TerminalProps {
  readonly service?: Service;
  readonly saved?: WindowState;
  readonly defaultLayout?: Layout;
  readonly isInitiallyOpen?: boolean;
}

//
// Component.
//

export const Terminal: FC<TerminalProps> = props => {
  const { service, saved, defaultLayout, isInitiallyOpen } = props;
  const registry = useCommandRegistry(KEYMAP, service ? MENUS : undefined);
  const workspace = (
    <CommandWindow registry={registry} isActive={!!service}>
      <Workspace service={service} saved={saved} defaultLayout={defaultLayout} isInitiallyOpen={isInitiallyOpen} />
    </CommandWindow>
  );
  return service ? (
    <Window title={t`Terminal`} initialSize={saved?.size} onResizeEnd={saved?.keep} onClose={() => {}}>
      {workspace}
    </Window>
  ) : workspace;
};
