// The launcher (T972, D99): one panel in the middle of the display, with the installed apps under a
// large search field, or the list of shortcuts in their place (T741). A part of the desktop's one program (desktop/apps/shell, T809). How it is built is in
// kit/docs/proposals/launcher.md.
//
// The panel is always mounted and always drawn. The compositor keeps it off the screen, and shows it
// itself at Command-Space without asking (kit/docs/shell-surfaces.md, "The launcher's panel"). So
// what is drawn here while nobody sees it is what the person sees first: nothing may be put off until
// it opens. Under a compositor that does not keep it there is no panel, as it would be on the screen
// at once.
//
// `edge` and `align` only make the surface its content's size: the compositor puts it in the middle.
// Around the plate is the room for its shadow, which takes no press.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { LauncherPanel } from "./launcherPanel.tsx";
import { ShortcutsPanel } from "./shortcutsPanel.tsx";
import { useLauncherSurface } from "./useLauncherSurface.ts";

//
// Component.
//

export const Launcher: FC = () => {
  const { isKept, isReady, view, close, goTo } = useLauncherSurface();

  return isKept ? (
    <ShellSurface name="launcher" level="aboveAll" edge="top" align="center" keyboard={isReady ? "whileShown" : "never"} pointer="regions">
      {view === "shortcuts" && goTo ? (
        <ShortcutsPanel testID="shortcuts" onClose={close} onSwitch={() => goTo("apps")} />
      ) : (
        <LauncherPanel testID="launcher" onClose={close} onSwitch={goTo && (() => goTo("shortcuts"))} />
      )}
    </ShellSurface>
  ) : null;
};
