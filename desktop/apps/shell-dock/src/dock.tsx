// The dock (T780): along the bottom of the screen, a part of the desktop's one program
// (desktop/apps/shell). Its look is the one settled with the owner on 2026-12-28 in the prototypes
// (apps/prototypes/dock); what it does is in kit/docs/proposals/app-states.md too.
//
// Its surface is as wide as the screen and taller than the dock, for the name over an icon; presses
// count on the dock alone, and under each item down to the screen's edge (dockItem.tsx). Windows are
// kept off it: a maximized one ends a point over the bar's own top edge.
//
// One that hides keeps no room, and that is all that is done here: the compositor takes a dock that keeps
// none off the screen, and brings it for the pointer at the edge (desktop/compositor/src/hiding.rs).
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { DockBar } from "./dockBar.tsx";
import { reservedHeight, surfaceHeight } from "./dockGeometry.ts";
import { useDockSettings } from "./useDockSettings.ts";

//
// Component.
//

export const Dock: FC = () => {
  const { size, isHiding, onHide } = useDockSettings();

  return size ? (
    <ShellSurface
      name="dock"
      level="aboveWindows"
      edge="bottom"
      isSpaceReserved={!isHiding}
      thickness={surfaceHeight(size)}
      reservedThickness={reservedHeight(size)}
      keyboard="never"
      pointer="regions"
    >
      <DockBar size={size} isHiding={isHiding} testID="dock" onHide={onHide} />
    </ShellSurface>
  ) : null;
};
