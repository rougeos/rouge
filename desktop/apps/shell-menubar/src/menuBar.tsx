// The menu bar, an early version (T430): a black band along the top edge of the screen, above the
// windows, with its space kept free of them, never taking the keyboard. A part of the desktop's one
// program (desktop/apps/shell, T809), which mounts it; its look is the
// Desktop prototype's black bar (apps/prototypes/desktop/desktop.tsx, T133), which the owner tried
// in the canvas. What it shows is in topBar.tsx.
//
// Its thickness is declared (T390), so that its space is reserved from the surface's first
// commit, before anything is drawn: the session's first windows are placed under it.
//
// The surface is taller than the bar (T555): under the bar's 28 points it has the room for what
// grows out of its middle (barCenter.tsx), which windows are not kept out of. It takes the
// pointer by regions: only the bar takes it (topBar.tsx), and a press or the pointer anywhere
// under the bar reaches the window there, the overlay's pill included. Where nothing is drawn,
// the surface is clear.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { SwitcherSaid } from "@rouge-kit/shell-switcher/said";
import { BarCenter } from "./barCenter.tsx";
import { PLAIN_BAR } from "./barShape.ts";
import { RecordingDot } from "./recordingDot.tsx";
import { SessionCover } from "./sessionCover.tsx";
import { SessionQuestionDialog } from "./sessionQuestionDialog.tsx";
import { BAR_SURFACE_HEIGHT } from "./overlay.ts";
import { BAR_HEIGHT, TopBar } from "./topBar.tsx";
import { useSessionEnd } from "./useSessionEnd.ts";

//
// Component.
//

export const MenuBar: FC = () => {
  const { question, begun } = useSessionEnd();

  return (
    <>
      <ShellSurface
        name="menu-bar"
        level="aboveWindows"
        edge="top"
        isSpaceReserved
        thickness={BAR_SURFACE_HEIGHT}
        reservedThickness={BAR_HEIGHT}
        keyboard="never"
        pointer="regions"
      >
        <TopBar shape={PLAIN_BAR} />
        <BarCenter shape={PLAIN_BAR} />
        <SwitcherSaid />
      </ShellSurface>
      <RecordingDot />
      {question || begun ? (
        <ShellSurface name="session" level="aboveAll" keyboard="whileShown">
          <SessionQuestionDialog />
          <SessionCover />
        </ShellSurface>
      ) : undefined}
    </>
  );
};
