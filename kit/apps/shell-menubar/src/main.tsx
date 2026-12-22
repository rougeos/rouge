// The menu bar, an early version (T430): a black band along the top edge of the screen, above the
// windows, with its space kept free of them, never taking the keyboard. A piece of the shell,
// started by the compositor from a file in shell.d (kit/docs/shell-surfaces.md); its look is the
// Desktop prototype's black bar (apps/prototypes/desktop/desktop.tsx, T133), which the owner tried
// in the canvas. What it shows is in topBar.tsx.
//
// Its thickness is declared (T390), so that its space is reserved from the surface's first
// commit, before anything is drawn: the session's first windows are placed under it.
import { render, ShellSurface } from "@rouge-kit/react";
import { BAR_HEIGHT, TopBar } from "./topBar.tsx";

render(
  <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={BAR_HEIGHT} keyboard="never">
    <TopBar />
  </ShellSurface>,
);
