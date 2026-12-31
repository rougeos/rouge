// The row of apps while one is chosen with Command-Tab (T2208, D264): a part of the desktop's one
// program (desktop/apps/shell). The compositor has the key, the order and the choice (desktop/compositor,
// switcher.rs and switcher_row.rs); this draws them.
//
// The surface is there only while the feed tells of a choice. The compositor keeps it off the
// screen until it has its picture and the key has been held a moment (kit/docs/shell-surfaces.md,
// "The row of apps").
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { SwitcherPanel } from "./switcherPanel.tsx";
import { useIconsAhead } from "./useIconsAhead.ts";
import { useSwitcher } from "./useSwitcher.ts";

//
// Constants.
//

/** Two rows, their names and the room for the shadow: the surface's height, whatever it holds. */
const HEIGHT = 340;

//
// Component.
//

export const Switcher: FC = () => {
  const { choice } = useSwitcher();
  useIconsAhead();

  return choice ? (
    <ShellSurface name="switcher" level="aboveAll" edge="top" thickness={HEIGHT} keyboard="never" pointer="regions">
      <SwitcherPanel testID="switcher" />
    </ShellSurface>
  ) : null;
};
