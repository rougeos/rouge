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
  /** Previews only: with the palette open. */
  readonly isPaletteInitiallyOpen?: boolean;
}

//
// Component.
//

export const Browser: FC<BrowserProps> = props => {
  const { pages, profiles, isOnLeft, isPaletteInitiallyOpen } = props;
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <BrowserWindow pages={pages} profiles={profiles} isOnLeft={isOnLeft} isPaletteInitiallyOpen={isPaletteInitiallyOpen} />
    </CommandWindow>
  );
};
