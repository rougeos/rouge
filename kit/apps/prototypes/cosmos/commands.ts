// The browser's commands and their keys, which are Ardia's where the system has none of its own.
import { Back, command, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_SHORTCUTS } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const OpenLocation = command("page.location", { title: t`Open Location` });
export const Reload = command("page.reload", { title: t`Reload` });
export const SavedPageAgain = command("page.saved", { title: t`Back to Saved Page` });
export const ToggleBookmark = command("page.bookmark", { title: t`Bookmark This Page` });
export const TogglePin = command("tab.pin", { title: t`Pin Tab` });
export const NewTab = command("tab.new", { title: t`New Tab` });
export const CloseTab = command("tab.close", { title: t`Close Tab` });
export const ReopenTab = command("tab.reopen", { title: t`Reopen Closed Tab` });
export const PreviousProfile = command("profile.previous", { title: t`Previous Profile` });
export const NextProfile = command("profile.next", { title: t`Next Profile` });
export const ShowBookmarksBar = command("view.bookmarksBar", { title: t`Show Bookmarks Bar` });

export const KEYMAP = defineShortcuts(
  [Back, Forward, OpenLocation, Reload, SavedPageAgain, ToggleBookmark, TogglePin, NewTab, CloseTab, ReopenTab, PreviousProfile, NextProfile, ShowBookmarksBar],
  {
    "go.back": STANDARD_SHORTCUTS["go.back"],
    "go.forward": STANDARD_SHORTCUTS["go.forward"],
    "page.location": "Mod+L",
    "page.reload": "Mod+R",
    "page.saved": "Mod+Return",
    "page.bookmark": "Mod+D",
    "tab.pin": "Mod+Alt+Shift+D",
    "tab.new": "Mod+T",
    "tab.close": "Mod+W",
    "tab.reopen": "Mod+Shift+T",
    "profile.previous": "Mod+Alt+Left",
    "profile.next": "Mod+Alt+Right",
    "view.bookmarksBar": "Mod+Shift+B",
  },
  { "go.back": STANDARD_ALTERNATES["go.back"], "go.forward": STANDARD_ALTERNATES["go.forward"] },
);
