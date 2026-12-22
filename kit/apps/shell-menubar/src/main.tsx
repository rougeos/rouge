// The menu bar, an early version (T430): a black band along the top edge of the screen, above the
// windows, with its space kept free of them, never taking the keyboard. A piece of the shell,
// started by the compositor from a file in shell.d (kit/docs/shell-surfaces.md); its look is the
// Desktop prototype's black bar (apps/prototypes/desktop/desktop.tsx, T133), which the owner tried
// in the canvas. What it shows is in topBar.tsx.
//
// The bar's height is one constant, BAR_HEIGHT. Once a reserving surface declares its thickness
// (T390), it is given here as `thickness={BAR_HEIGHT}`, so that the space is reserved from the
// surface's first commit; until then the reservation follows the bar's laid-out height.
import { render, ShellSurface } from "@rouge-kit/react";
import { TopBar } from "./topBar.tsx";

render(
  <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved keyboard="never">
    <TopBar />
  </ShellSurface>,
);
