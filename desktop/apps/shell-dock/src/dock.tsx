// The dock (T780): along the bottom of the screen, a part of the desktop's one program
// (desktop/apps/shell). Its look is the one settled with the owner on 2026-12-28 in the prototypes
// (apps/prototypes/dock); what it does is in kit/docs/proposals/app-states.md too.
//
// Its surface is as wide as the screen and taller than the dock at its largest, for the name over an icon; presses
// count on the dock alone, and under each item down to the screen's edge (dockItem.tsx). Windows are
// kept off it: a maximized one ends a point over the bar's own top edge, also where the icons are drawn
// smaller than chosen for the dock is full. That room changes with the dock; only while the chosen size is
// changed, as by a slider in Settings, it follows once the size has been still, so that windows do not
// change size at each step.
//
// One that hides keeps no room, and that is all that is done here: the compositor takes a dock that keeps
// none off the screen, and brings it for the pointer at the edge (desktop/compositor/src/hiding.rs).
import { useEffect, useState, type FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { DockBar } from "./dockBar.tsx";
import { reservedHeight, surfaceHeight } from "./dockGeometry.ts";
import { useDockSettings } from "./useDockSettings.ts";

//
// Constants.
//

/** How long the size is unchanged before the windows' area follows it. */
const STILL_MS = 400;

//
// Component.
//

export const Dock: FC = () => {
  const { size, isHiding, onHide } = useDockSettings();
  const [tile, setTile] = useState<number>();
  // The chosen size and the drawn one that the room is kept for.
  const [room, setRoom] = useState({ size, tile });

  useEffect(() => {
    if (size === room.size) {
      setRoom({ size, tile });
      return;
    }
    const timer = setTimeout(() => setRoom({ size, tile }), STILL_MS);
    return () => clearTimeout(timer);
  }, [size, tile]);

  return size ? (
    <ShellSurface
      name="dock"
      level="aboveWindows"
      edge="bottom"
      isSpaceReserved={!isHiding}
      thickness={surfaceHeight()}
      reservedThickness={reservedHeight(room.tile ?? room.size ?? size)}
      keyboard="never"
      pointer="regions"
    >
      <DockBar size={size} isHiding={isHiding} testID="dock" onHide={onHide} onTile={setTile} />
    </ShellSurface>
  ) : null;
};
