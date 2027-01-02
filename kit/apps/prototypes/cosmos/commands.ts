// The browser's commands and their keys, which are Ardia's where the system has none of its own.
import { Back, command, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_SHORTCUTS } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const OpenLocation = command("page.location", { title: t`Open Location` });
export const Reload = command("page.reload", { title: t`Reload` });
export const StopLoading = command("page.stop", { title: t`Stop` });
export const SavedPageAgain = command("page.saved", { title: t`Back to Saved Page` });
export const ToggleBookmark = command("page.bookmark", { title: t`Bookmark This Page` });
export const ToggleSidebar = command("view.toggleSidebar", { title: t`Show Sidebar` });
export const TogglePin = command("tab.pin", { title: t`Pin Tab` });
export const NewTab = command("tab.new", { title: t`New Tab` });
export const CloseTab = command("tab.close", { title: t`Close Tab` });
export const ReopenTab = command("tab.reopen", { title: t`Reopen Closed Tab` });
export const PreviousTab = command("tab.previous", { title: t`Previous Tab` });
export const NextTab = command("tab.next", { title: t`Next Tab` });
// The arrows go the way the tabs lie, and across it to the other profiles: which is which, the layout
// says. (A keymap for each layout in the app; here the layout changes under one window.)
export const ArrowLeft = command("arrow.left", { title: t`Left` });
export const ArrowRight = command("arrow.right", { title: t`Right` });
export const ArrowUp = command("arrow.up", { title: t`Up` });
export const ArrowDown = command("arrow.down", { title: t`Down` });

export const KEYMAP = defineShortcuts(
  [
    Back, Forward, OpenLocation, Reload, StopLoading, SavedPageAgain, ToggleBookmark, TogglePin, NewTab, CloseTab, ReopenTab,
    ToggleSidebar,
    PreviousTab, NextTab, ArrowLeft, ArrowRight, ArrowUp, ArrowDown,
  ],
  {
    "go.back": STANDARD_SHORTCUTS["go.back"],
    "go.forward": STANDARD_SHORTCUTS["go.forward"],
    "page.location": "Mod+L",
    "page.reload": "Mod+R",
    "page.stop": "Mod+.",
    "page.saved": "Mod+Return",
    "page.bookmark": "Mod+D",
    "tab.pin": "Mod+Alt+Shift+D",
    "view.toggleSidebar": "Mod+S",
    "tab.new": "Mod+T",
    "tab.close": "Mod+W",
    "tab.reopen": "Mod+Shift+T",
    "tab.previous": "Ctrl+Shift+Tab",
    "tab.next": "Ctrl+Tab",
    "arrow.left": "Mod+Alt+Left",
    "arrow.right": "Mod+Alt+Right",
    "arrow.up": "Mod+Alt+Up",
    "arrow.down": "Mod+Alt+Down",
  },
  {
    "go.back": STANDARD_ALTERNATES["go.back"], "go.forward": STANDARD_ALTERNATES["go.forward"],
    "tab.previous": "Mod+Shift+[", "tab.next": "Mod+Shift+]",
  },
);
