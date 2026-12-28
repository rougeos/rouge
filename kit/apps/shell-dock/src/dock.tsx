// The dock (T780): along the bottom of the screen, always there, a part of the desktop's one program
// (apps/shell). Its look is the one settled with the owner on 2026-12-28 in the prototypes
// (apps/prototypes/dock); what it does is in kit/docs/proposals/app-states.md too.
//
// Its surface is as wide as the screen and taller than the dock, for the name over an icon; presses
// count on the dock alone. Windows are kept off its height and 8 points on each side of it.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { DockBar } from "./dockBar.tsx";
import { reservedHeight, surfaceHeight } from "./dockGeometry.ts";
import { useDockSettings } from "./useDockSettings.ts";

//
// Component.
//

export const Dock: FC = () => {
  const { size } = useDockSettings();

  return size ? (
    <ShellSurface
      name="dock"
      level="aboveWindows"
      edge="bottom"
      isSpaceReserved
      thickness={surfaceHeight(size)}
      reservedThickness={reservedHeight(size)}
      keyboard="never"
      pointer="regions"
    >
      <DockBar size={size} testID="dock" />
    </ShellSurface>
  ) : null;
};
