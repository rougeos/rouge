// Cosmos, second design (T2058): two layouts over sample pages. The layout is chosen outside the
// window, as it will be at setup and in Settings.
import type { FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { BrowserWindow } from "./browserWindow.tsx";
import { KEYMAP } from "./commands.ts";
import type { Page, Profile } from "./types.ts";

//
// Props.
//

interface BrowserProps {
  readonly pages: readonly Page[];
  readonly profiles: readonly Profile[];
  /** The tabs are down the side, and not across the top. */
  readonly isOnLeft: boolean;
  /** The window has the whole screen. Only drawn with the tabs on the left. */
  readonly isFullScreen?: boolean;
  /** Previews only: with the palette open. */
  readonly isPaletteInitiallyOpen?: boolean;
  /** Previews only: with the bookmarks' menu open, and this folder in it. */
  readonly previewFolder?: string;
  /** Previews only, with the tabs on the left: the sidebar hidden, or hidden and over the page now. */
  readonly previewSidebar?: "hidden" | "peeking";
  /** Previews only: tabs that load, and how far. They stay so. */
  readonly previewLoads?: Readonly<Record<string, number>>;
}

//
// Component.
//

export const Browser: FC<BrowserProps> = props => {
  const { pages, profiles, isOnLeft, isFullScreen = false, isPaletteInitiallyOpen, previewFolder, previewSidebar, previewLoads } = props;
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <BrowserWindow
        pages={pages}
        profiles={profiles}
        isOnLeft={isOnLeft}
        isFullScreen={isFullScreen}
        isPaletteInitiallyOpen={isPaletteInitiallyOpen}
        previewFolder={previewFolder}
        previewSidebar={previewSidebar}
        previewLoads={previewLoads}
      />
    </CommandWindow>
  );
};
